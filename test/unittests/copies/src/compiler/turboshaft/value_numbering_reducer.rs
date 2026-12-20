// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/value-numbering-reducer.h

use crate::include::v8_internal::TagRange;
use crate::lib::__bit::bit_ceil::bit_ceil_usize;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::array::__Cr_array_b7f31;
use crate::opaque::{LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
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
    AssemblerOpInterface, EmitProjectionReducer_1d92, GraphEmitter_dc67, ReducerBase,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::fast_hash::{fast_hash_combine_BlockIndex_usize, fast_hash_combine_i32_usize};
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{
    Any, CallTarget, LazyFrameState, OpIndex, OptionalOpIndex, OptionalV, V, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AllocateOp, AnyConvertExternOp, ArgumentsLengthOp, ArgumentsLengthOp_Kind, ArrayAtomicRMWOp,
    ArrayGetOp, ArrayLengthOp, ArraySetOp, ArraySetOp_Kind, AssertNotNullOp, AssumeMapOp, AtomicRMWOp,
    AtomicRMWOp_BinOp, AtomicWord32PairOp, AtomicWord32PairOp_Kind, BigIntBinopOp, BigIntBinopOp_Kind,
    BigIntComparisonOp, BigIntComparisonOp_Kind, BigIntUnaryOp, BigIntUnaryOp_Kind, BitcastWord32PairToFloat64Op,
    CallOp, ChangeOp, ChangeOp_Assumption, ChangeOp_Kind, ChangeOrDeoptOp, ChangeOrDeoptOp_Kind,
    CheckEqualsInternalizedStringOp, CheckHomomorphicOp, CheckMaglevTypeOp, CheckMapsOp, CheckTurboshaftTypeOfOp,
    CheckedClosureOp, CompareMapsOp, ComparisonOp, ComparisonOp_Kind, ConstantOp, ConstantOp_Kind, ConstantOp_Storage,
    ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToUntaggedOp, ConvertJSPrimitiveToUntaggedOp_InputAssumptions,
    ConvertJSPrimitiveToUntaggedOp_UntaggedKind, ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind,
    ConvertOp, ConvertOp_Kind, ConvertUntaggedToJSPrimitiveOp, ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
    ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind, ConvertWordToSmiOrDeoptOp,
    ConvertWordToSmiOrDeoptOp_InputInterpretation, DeadOp, DebugBreakOp, DebugPrintOp, DeoptimizeIfOp,
    DoubleArrayMinMaxOp, DoubleArrayMinMaxOp_Kind, EnsureWritableFastElementsOp, ExternConvertAnyOp,
    FastApiCallParameters, FindOrderedHashEntryOp, FindOrderedHashEntryOp_Kind, Float64SameValueOp, FloatBinopOp,
    FloatBinopOp_Kind, FloatIsOp, FloatUnaryOp, FloatUnaryOp_Kind, FrameConstantOp, FrameConstantOp_Kind, FrameStateOp,
    GenericBinopOp_Kind, GenericUnopOp_Kind, GetContinuationPreservedEmbedderDataOp, GlobalGetOp, GlobalSetOp,
    IsNullOp, IsRootConstantOp, JSStackCheckOp, JSStackCheckOp_Kind, LoadDataViewElementOp, LoadExternalPointerOp,
    LoadFieldByIndexOp, LoadMessageOp, LoadOp, LoadOp_Kind, LoadRootRegisterOp, LoadStackArgumentOp,
    LoadStackPointerOp, LoadTrustedPointerOp, LoadTypedElementOp, MajorGCForCompilerTestingOp, MakeTupleOp,
    MaybeGrowFastElementsOp, MemoryBarrierOp, MemoryCopyOp, MemoryFillOp, NewArgumentsElementsOp, NewArrayOp,
    NewArrayOp_Kind, NewConsStringOp, NullOp, NumericKind, ObjectIsNumericValueOp, ObjectIsOp,
    ObjectIsOp_InputAssumptions, ObjectIsOp_Kind, OpEffects, Operation, OperationT, OsrValueOp, OverflowCheckedBinopOp,
    OverflowCheckedBinopOp_Kind, OverflowCheckedUnaryOp, OverflowCheckedUnaryOp_Kind, ParameterOp, PauseOp, PhiOp,
    PrepareForLoopOp, ProcessWasmArgumentOp, ProjectionOp, RetainOp, RootConstantOp, RttCanonOp, RuntimeAbortOp,
    SameValueOp, SameValueOp_Mode, SelectOp, SelectOp_Implementation, SetContinuationPreservedEmbedderDataOp,
    SetStackPointerOp, ShiftOp, ShiftOp_Kind, Simd128BinopOp, Simd128BinopOp_Kind, Simd128ConstantOp,
    Simd128ExtractLaneOp, Simd128ExtractLaneOp_Kind, Simd128LaneMemoryOp, Simd128LaneMemoryOp_LaneKind,
    Simd128LaneMemoryOp_Mode, Simd128LoadPairDeinterleaveOp, Simd128LoadPairDeinterleaveOp_Kind,
    Simd128LoadTransformOp, Simd128LoadTransformOp_TransformKind, Simd128MoveLaneOp, Simd128ReduceOp,
    Simd128ReduceOp_Kind, Simd128ReplaceLaneOp, Simd128ReplaceLaneOp_Kind, Simd128ShiftOp, Simd128ShiftOp_Kind,
    Simd128ShuffleOp, Simd128ShuffleOp_Kind, Simd128SplatOp, Simd128SplatOp_Kind, Simd128TernaryOp,
    Simd128TernaryOp_Kind, Simd128TestOp, Simd128TestOp_Kind, Simd128UnaryOp, Simd128UnaryOp_Kind, Simd256BinopOp,
    Simd256BinopOp_Kind, Simd256ConstantOp, Simd256Extract128LaneOp, Simd256LoadTransformOp,
    Simd256LoadTransformOp_TransformKind, Simd256ShiftOp, Simd256ShiftOp_Kind, Simd256ShufdOp, Simd256ShufpsOp,
    Simd256SplatOp, Simd256SplatOp_Kind, Simd256TernaryOp, Simd256TernaryOp_Kind, Simd256UnaryOp, Simd256UnaryOp_Kind,
    Simd256UnpackOp, Simd256UnpackOp_Kind, SimdPack128To256Op, StackPointerGreaterThanOp, StackSlotOp, StaticAssertOp,
    StoreDataViewElementOp, StoreMessageOp, StoreOp, StoreTypedElementOp, StringAsWtf16Op, StringAtOp, StringAtOp_Kind,
    StringComparisonOp, StringComparisonOp_Kind, StringConcatOp, StringFromCodePointAtOp, StringIndexOfOp,
    StringLengthOp, StringOrOddballStrictEqualOp, StringSliceOp, StringSubstringOp, StringToCaseIntlOp_Kind,
    StructAtomicRMWOp, StructGetOp, StructSetOp, StructSetOp_Kind, SwitchOp_Case, TSCallDescriptor, TaggedBitcastOp,
    TaggedBitcastOp_Kind, TransitionAndStoreArrayElementOp, TransitionAndStoreArrayElementOp_Kind,
    TransitionElementsKindOp, TransitionElementsKindOrCheckMapOp, TrapIfOp, TruncateJSPrimitiveToUntaggedOp,
    TruncateJSPrimitiveToUntaggedOp_InputAssumptions, TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
    TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TryChangeOp_Kind, TypedArrayLengthOp, WasmAllocateArrayOp,
    WasmAllocateStructOp, WasmFXArgBufferOp, WasmIncCoverageCounterOp, WasmRefFuncOp, WasmStackCheckOp,
    WasmTypeAnnotationOp, WasmTypeCastOp, WasmTypeCheckOp, WeakCollectionGetOp, Word32PairBinopOp,
    Word32PairBinopOp_Kind, Word64Add3Op, Word64AddSub128BinopOp, Word64AddSub128BinopOp_Kind, Word64MulWideOp,
    Word64MulWideOp_Kind, WordBinopDeoptOnOverflowOp, WordBinopDeoptOnOverflowOp_Kind, WordBinopOp, WordBinopOp_Kind,
    WordUnaryOp, WordUnaryOp_Kind, hashing_strategy, opcode_,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::GrowingBlockSidetable;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    DisableValueNumbering, ScopeCounter, ValueNumberingReducer_c194, ValueNumberingReducer_c194_Entry,
};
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
use crate::src::objects::objects::{Object, Object_Conversion};
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_module::WasmGlobal;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_GraphVisitor_f4d1;

impl DisableValueNumbering {
    #[inline]
    pub unsafe fn new_1d3c(reducer: *mut DuplicationOptimizationReducer<EmitProjectionReducer_1d92>) -> Self {
        Self { scopes_: std::ptr::null_mut::<ScopeCounter>() }
    }
}

impl ValueNumberingReducer_c194 {
    #[inline]
    pub unsafe fn turboshaft_ctor_bfd71(this: *mut Self) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc67>>::turboshaft_ctor_1570_af5d8(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_dc67>>,
        );
        (*this).dominator_path_ =
            ZoneVector::<*mut Block>::new(Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_f4d1,
            >(this)));
        (*this).table_ = Zone::internal_NewVector_usize_133_040bd::<AssemblerOpInterface<ReducerBase<GraphEmitter_dc67>>>(
            Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            bit_ceil_usize(
                ((Graph::op_id_capacity(Assembler_GraphVisitor_f4d1::input_graph(Self::Asm::<
                    Assembler_GraphVisitor_f4d1,
                >(this)))
                    / 2) as usize)
                    .max(128),
            ),
        );
        (*this).mask_ = (*this).table_.size().wrapping_sub(1);
        (*this).entry_count_ = 0;
        (*this).depths_heads_ = ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::new(
            Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
        );
        (*this).disabled_scope_ = ScopeCounter::new();
        (*this).current_epoch_ = 0;
        (*this).current_block_ = std::ptr::null_mut::<Block>();
        (*this).block_end_epochs_ =
            GrowingBlockSidetable::<i32>::new(Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm::<
                Assembler_GraphVisitor_f4d1,
            >(this)));
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceAbortCSADcheck_OpIndex_OpIndex_181_29755(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceAbortCSADcheck_OpIndex_OpIndex_1243_d1655(
            this as *mut GraphEmitter_dc67,
            args,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_555a7(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_AbortCSADcheckOp_OpIndex_318_22333(this, result)
    }

    #[inline]
    pub unsafe fn ReduceAllocate_OpIndex_779e(
        this: *mut Self,
        args: OpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::ReduceAllocate_OpIndex_d744(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_OpIndex_185_5a871(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_AllocateOp_OpIndex_318_fcf9b(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceAnyConvertExtern_OpIndex_SharedFlag_bool_OpIndex_SharedFlag_bool_181_cd3f3(
        this: *mut Self,
        args: OpIndex,
        args_2: StrongAlias<SharedFlagTag, bool>,
        args_3: bool,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceAnyConvertExtern_OpIndex_SharedFlag_bool_OpIndex_SharedFlag_bool_1243_93256(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_OpIndex_185_5bd81(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_AnyConvertExternOp_OpIndex_318_3af07(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceArgumentsLength_Kind_i32_Kind_i32_181_72fdc(
        this: *mut Self,
        args: ArgumentsLengthOp_Kind,
        args_2: i32,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceArgumentsLength_Kind_i32_Kind_i32_1243_2c30c(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_136bd(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ArgumentsLengthOp_OpIndex_318_6f002(this, result)
    }

    #[inline]
    pub unsafe fn ReduceArrayAtomicRMW_OpIndex_OpIndex_69bb(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOp_BinOp,
        args_6: ValueType,
        args_7: StrongAlias<SharedFlagTag, bool>,
        args_8: AtomicMemoryOrder,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceArrayAtomicRMW_OpIndex_OpIndex_68a0(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::turboshaft_UpdateEpoch_ArrayAtomicRMWOp_OpIndex_185_e3852(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ArrayAtomicRMWOp_OpIndex_318_55743(this, result)
    }

    #[inline]
    pub unsafe fn ReduceArrayGet_OpIndex_OpIndex_937d(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
        args_4: bool,
        args_5: __Cr_optional_15d95<u8>,
        args_6: StrongAlias<SharedFlagTag, bool>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceArrayGet_OpIndex_OpIndex_ef00(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::turboshaft_UpdateEpoch_ArrayGetOp_OpIndex_185_b2e29(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ArrayGetOp_OpIndex_318_4d132(this, result)
    }

    #[inline]
    pub unsafe fn ReduceArrayLength_OpIndex_b652(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: StrongAlias<SharedFlagTag, bool>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceArrayLength_OpIndex_c3f5(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::turboshaft_UpdateEpoch_ArrayLengthOp_OpIndex_185_74bda(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ArrayLengthOp_OpIndex_318_ed351(this, result)
    }

    #[inline]
    pub unsafe fn ReduceArraySet_OpIndex_OpIndex_b9f4(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ValueType,
        args_5: StrongAlias<SharedFlagTag, bool>,
        args_6: __Cr_optional_15d95<u8>,
        args_7: WriteBarrierKind,
        args_8: ArraySetOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceArraySet_OpIndex_OpIndex_9c30(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::turboshaft_UpdateEpoch_ArraySetOp_OpIndex_185_102c2(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ArraySetOp_OpIndex_318_30d0d(this, result)
    }

    #[inline]
    pub unsafe fn ReduceAssertNotNull_OpIndex_0430(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceAssertNotNull_OpIndex_1185(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_8dc23(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_AssertNotNullOp_OpIndex_318_38e80(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceAssumeMap_OpIndex_ZoneCompactSet_MapRef_OpIndex_ZoneCompactSet_MapRef_181_9f177(
        this: *mut Self,
        args: OpIndex,
        args_2: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceAssumeMap_OpIndex_ZoneCompactSet_MapRef_OpIndex_ZoneCompactSet_MapRef_1243_0a855(this as *mut GraphEmitter_dc67, args, args_2);
        Self::turboshaft_UpdateEpoch_OpIndex_185_e8f79(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_AssumeMapOp_OpIndex_318_a4544(this, result)
    }

    #[inline]
    pub unsafe fn ReduceAtomicRMW_OpIndex_OpIndex_b291(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOp_BinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceAtomicRMW_OpIndex_OpIndex_3a2f(
            this as *mut GraphEmitter_dc67,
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
        Self::turboshaft_UpdateEpoch_AtomicRMWOp_OpIndex_185_34a4e(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_AtomicRMWOp_OpIndex_318_d5df1(this, result)
    }

    #[inline]
    pub unsafe fn ReduceAtomicWord32Pair_OpIndex_66c9(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: OptionalOpIndex,
        args_5: OptionalOpIndex,
        args_6: OptionalOpIndex,
        args_7: AtomicWord32PairOp_Kind,
        args_8: i32,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceAtomicWord32Pair_OpIndex_3e9a(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::turboshaft_UpdateEpoch_AtomicWord32PairOp_OpIndex_185_01801(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_AtomicWord32PairOp_OpIndex_318_d2480(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceBigIntBinop_OpIndex_OpIndex_OpIndex_Kind_OpIndex_OpIndex_OpIndex_Kind_181_20076(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceBigIntBinop_OpIndex_OpIndex_OpIndex_Kind_OpIndex_OpIndex_OpIndex_Kind_1243_bff14(this as *mut GraphEmitter_dc67, args, args_2, args_3, args_4);
        Self::turboshaft_UpdateEpoch_OpIndex_185_f7719(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_BigIntBinopOp_OpIndex_318_a04a0(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceBigIntComparison_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_181_7c70c(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: BigIntComparisonOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceBigIntComparison_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_1243_e387a(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
                args_3,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_035e1(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_BigIntComparisonOp_OpIndex_318_b253e(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceBigIntUnary_OpIndex_Kind_OpIndex_Kind_181_0fa37(
        this: *mut Self,
        args: OpIndex,
        args_2: BigIntUnaryOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceBigIntUnary_OpIndex_Kind_OpIndex_Kind_1243_ec65f(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_66297(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_BigIntUnaryOp_OpIndex_318_7e973(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceBitcastWord32PairToFloat64_OpIndex_OpIndex_OpIndex_OpIndex_181_9015c(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceBitcastWord32PairToFloat64_OpIndex_OpIndex_OpIndex_OpIndex_1243_23251(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_9b5c3(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_BitcastWord32PairToFloat64Op_OpIndex_318_4be6c(this, result)
    }

    #[inline]
    pub unsafe fn ReduceBranch_V_Word32_3700(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            ReducerBase::<GraphEmitter_dc67>::turboshaft_ReduceBranch_V_Word32_Block_ptr_Block_ptr_BranchHint_ab667(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                args,
                args_2,
                args_3,
                args_4,
            )
            .base;
        Self::turboshaft_UpdateEpoch_OpIndex_185_d4ee7(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceCall_V_CallTarget_42c9(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: base_Vector_02473<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = ReducerBase::<GraphEmitter_dc67>::turboshaft_ReduceCall_V_CallTarget_OptionalV_LazyFrameState_Vector_co_c3745(this as *mut ReducerBase<GraphEmitter_dc67>, args, args_2, args_3.to_Vector_const_OpIndex_OpIndex(), args_4, args_5).base;
        Self::turboshaft_UpdateEpoch_CallOp_OpIndex_185_97f10(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceCatchBlockBegin_181_149b1(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = ReducerBase::<GraphEmitter_dc67>::turboshaft_ReduceCatchBlockBegin_46ab4(
            this as *mut ReducerBase<GraphEmitter_dc67>,
        )
        .base;
        Self::turboshaft_UpdateEpoch_OpIndex_185_658ad(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceChange_OpIndex_Kind_acb1(
        this: *mut Self,
        args: OpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceChange_OpIndex_Kind_b90a(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_cd9fb(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ChangeOp_OpIndex_318_13cd2(this, result)
    }

    #[inline]
    pub unsafe fn ReduceChangeOrDeopt_OpIndex_OpIndex_fe80(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOp_Kind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceChangeOrDeopt_OpIndex_OpIndex_5665(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_a0103(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ChangeOrDeoptOp_OpIndex_318_838bf(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceCheckEqualsInternalizedString_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_181_deda6(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceCheckEqualsInternalizedString_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_1243_8c51d(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_OpIndex_185_edd65(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_CheckEqualsInternalizedStringOp_OpIndex_318_15a59(this, result)
    }

    #[inline]
    pub unsafe fn ReduceCheckHomomorphic_OpIndex_OpIndex_f2a4(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceCheckHomomorphic_OpIndex_OpIndex_99dd(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_963c1(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_CheckHomomorphicOp_OpIndex_318_bc76b(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceCheckMaglevType_OpIndex_NodeType_OpIndex_NodeType_181_0d99e(
        this: *mut Self,
        args: OpIndex,
        args_2: NodeType,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceCheckMaglevType_OpIndex_NodeType_OpIndex_NodeType_1243_39320(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_2b911(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_CheckMaglevTypeOp_OpIndex_318_6bd17(this, result)
    }

    #[inline]
    pub unsafe fn ReduceCheckMaps_OpIndex_OpIndex_148b(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: Flags<u8, u8>,
        args_6: FeedbackSource,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceCheckMaps_OpIndex_OpIndex_5d3b(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_407cb(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_CheckMapsOp_OpIndex_318_893c2(this, result)
    }

    #[inline]
    pub unsafe fn ReduceCheckTurboshaftTypeOf_OpIndex_5e5a(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceCheckTurboshaftTypeOf_OpIndex_89ce(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_2c5b3(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_CheckTurboshaftTypeOfOp_OpIndex_318_49ec7(this, result)
    }

    #[inline]
    pub unsafe fn ReduceCheckedClosure_OpIndex_OpIndex_3619(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Handle<FeedbackCell>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceCheckedClosure_OpIndex_OpIndex_049b(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_e437f(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_CheckedClosureOp_OpIndex_318_b6d5f(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceComment_const_i8_ptr_i8_ptr_181_4941e(this: *mut Self, args: *const i8) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceComment_const_i8_ptr_i8_ptr_1243_316b6(
            this as *mut GraphEmitter_dc67,
            args,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_ab1eb(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceCompareMaps_OpIndex_b6aa(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::ReduceCompareMaps_OpIndex_c9b7(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_OpIndex_185_ba97f(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_CompareMapsOp_OpIndex_318_8388e(this, result)
    }

    #[inline]
    pub unsafe fn ReduceComparison_OpIndex_OpIndex_ad35(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOp_Kind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceComparison_OpIndex_OpIndex_7b84(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_72b57(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ComparisonOp_OpIndex_318_3336a(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_181_197c8(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ConstantOp_Storage,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_1243_d9ddc(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_e6285(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ConstantOp_OpIndex_318_61c59(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConvert_OpIndex_Kind_Kind_OpIndex_Kind_Kind_181_1d679(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertOp_Kind,
        args_3: ConvertOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceConvert_OpIndex_Kind_Kind_OpIndex_Kind_Kind_1243_ebd12(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_9fc9b(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ConvertOp_OpIndex_318_c46b7(this, result)
    }

    #[inline]
    pub unsafe fn ReduceConvertJSPrimitiveToObject_OpIndex_OpIndex_d558(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceConvertJSPrimitiveToObject_OpIndex_OpIndex_dea6(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_8d9db(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ConvertJSPrimitiveToObjectOp_OpIndex_318_ade57(this, result)
    }

    #[inline]
    pub unsafe fn ReduceConvertJSPrimitiveToUntagged_OpIndex_7cab(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOp_UntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceConvertJSPrimitiveToUntagged_OpIndex_09f7(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_a5e69(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ConvertJSPrimitiveToUntaggedOp_OpIndex_318_3571a(this, result)
    }

    #[inline]
    pub unsafe fn ReduceConvertJSPrimitiveToUntaggedOrDeopt_OpIndex_OpIndex_2e16(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceConvertJSPrimitiveToUntaggedOrDeopt_OpIndex_OpIndex_1d6f(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_fc20d(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_873a(this, result)
    }

    #[inline]
    pub unsafe fn ReduceConvertUntaggedToJSPrimitive_OpIndex_a6c9(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceConvertUntaggedToJSPrimitive_OpIndex_cff6(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_bee31(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ConvertUntaggedToJSPrimitiveOp_OpIndex_318_a265e(this, result)
    }

    #[inline]
    pub unsafe fn ReduceConvertWordToSmiOrDeopt_OpIndex_OpIndex_a057(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOp_InputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceConvertWordToSmiOrDeopt_OpIndex_OpIndex_7363(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_a3f31(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ConvertWordToSmiOrDeoptOp_OpIndex_318_2dec1(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceDead_181_124a1(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceDead_1243_64df1(this as *mut GraphEmitter_dc67);
        Self::turboshaft_UpdateEpoch_OpIndex_185_7edd3(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_DeadOp_OpIndex_318_57b76(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceDebugBreak_181_21d35(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceDebugBreak_1243_36528(this as *mut GraphEmitter_dc67);
        Self::turboshaft_UpdateEpoch_OpIndex_185_f3e57(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_DebugBreakOp_OpIndex_318_8b24b(this, result)
    }

    #[inline]
    pub unsafe fn ReduceDebugPrint_OpIndex_a2e4(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::ReduceDebugPrint_OpIndex_63a1(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_OpIndex_185_415d1(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_DebugPrintOp_OpIndex_318_cf991(this, result)
    }

    #[inline]
    pub unsafe fn ReduceDeoptimize_OpIndex_b2e0(
        this: *mut Self,
        args: OpIndex,
        args_2: *const DeoptimizeParameters,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceDeoptimize_OpIndex_395a(this as *mut GraphEmitter_dc67, args, args_2);
        Self::turboshaft_UpdateEpoch_OpIndex_185_ce8fb(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceDeoptimizeIf_OpIndex_OpIndex_53ee(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceDeoptimizeIf_OpIndex_OpIndex_113f(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_2f7cb(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_DeoptimizeIfOp_OpIndex_318_42f74(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceDoubleArrayMinMax_OpIndex_Kind_OpIndex_Kind_181_12f6f(
        this: *mut Self,
        args: OpIndex,
        args_2: DoubleArrayMinMaxOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceDoubleArrayMinMax_OpIndex_Kind_OpIndex_Kind_1243_6de28(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_55281(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_DoubleArrayMinMaxOp_OpIndex_318_3c980(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceEnsureWritableFastElements_OpIndex_OpIndex_OpIndex_OpIndex_181_03d85(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceEnsureWritableFastElements_OpIndex_OpIndex_OpIndex_OpIndex_1243_cda34(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_691e1(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_EnsureWritableFastElementsOp_OpIndex_318_1c5cf(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceExternConvertAny_OpIndex_bool_OpIndex_bool_181_3aa38(
        this: *mut Self,
        args: OpIndex,
        args_2: bool,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceExternConvertAny_OpIndex_bool_OpIndex_bool_1243_a7c19(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_cd889(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ExternConvertAnyOp_OpIndex_318_4f6ba(this, result)
    }

    #[inline]
    pub unsafe fn ReduceFastApiCall_V_LazyFrameState_cb01(
        this: *mut Self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: base_Vector_02473<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: base_Vector_d161b<RegisterRepresentation>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = ReducerBase::<GraphEmitter_dc67>::turboshaft_ReduceFastApiCall_V_LazyFrameState_V_Object_V_Context_Vector_cons_59d59(this as *mut ReducerBase<GraphEmitter_dc67>, args, V::<Object>::new_OpIndex(args_2), args_3, args_4.to_Vector_const_OpIndex_OpIndex(), args_5, args_6);
        Self::turboshaft_UpdateEpoch_OpIndex_185_ac329(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceFindOrderedHashEntry_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_181_4f947(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceFindOrderedHashEntry_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_1243_e7077(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_FindOrderedHashEntryOp_OpIndex_185_2822e(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_FindOrderedHashEntryOp_OpIndex_318_053d8(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceFloat64SameValue_OpIndex_OpIndex_OpIndex_OpIndex_181_7dc79(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceFloat64SameValue_OpIndex_OpIndex_OpIndex_OpIndex_1243_a7153(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_c8d67(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Float64SameValueOp_OpIndex_318_c7dc7(this, result)
    }

    #[inline]
    pub unsafe fn ReduceFloatBinop_OpIndex_OpIndex_517c(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceFloatBinop_OpIndex_OpIndex_6930(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_763d3(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_FloatBinopOp_OpIndex_318_a345a(this, result)
    }

    #[inline]
    pub unsafe fn ReduceFloatIs_OpIndex_cff3(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::ReduceFloatIs_OpIndex_7abc(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_OpIndex_185_8afe7(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_FloatIsOp_OpIndex_318_43eb6(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceFloatUnary_OpIndex_Kind_FloatRepresentation_OpIndex_Kind_FloatRepresentation_181_60118(
        this: *mut Self,
        args: OpIndex,
        args_2: FloatUnaryOp_Kind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceFloatUnary_OpIndex_Kind_FloatRepresentation_OpIndex_Kind_FloatRepresentation_1243_f7c93(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_OpIndex_185_3ccb5(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_FloatUnaryOp_OpIndex_318_568b2(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceFrameConstant_Kind_Kind_181_d9a1c(
        this: *mut Self,
        args: FrameConstantOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceFrameConstant_Kind_Kind_1243_22b2c(
            this as *mut GraphEmitter_dc67,
            args,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_296a9(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_FrameConstantOp_OpIndex_318_00045(this, result)
    }

    #[inline]
    pub unsafe fn ReduceFrameState_02b3(
        this: *mut Self,
        args: base_Vector_d161b<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceFrameState_cb96(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_OpIndex_185_3417d(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_FrameStateOp_OpIndex_318_49bb1(this, result)
    }

    #[inline]
    pub unsafe fn ReduceFrameState_Vector_OpIndex_547d(
        this: *mut Self,
        args: base_Vector_02473<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceFrameState_Vector_OpIndex_b6ad(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_3417d(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_FrameStateOp_OpIndex_318_49bb1(this, result)
    }

    #[inline]
    pub unsafe fn ReduceGenericBinop_OpIndex_OpIndex_53e1(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOp_Kind,
        args_6: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = ReducerBase::<GraphEmitter_dc67>::ReduceGenericBinop_OpIndex_OpIndex_ad1c(
            this as *mut ReducerBase<GraphEmitter_dc67>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        )
        .base;
        Self::turboshaft_UpdateEpoch_OpIndex_185_c3db5(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceGenericUnop_OpIndex_OpIndex_3004(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOp_Kind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = ReducerBase::<GraphEmitter_dc67>::ReduceGenericUnop_OpIndex_OpIndex_a1f9(
            this as *mut ReducerBase<GraphEmitter_dc67>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .base;
        Self::turboshaft_UpdateEpoch_OpIndex_185_44815(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceGetContinuationPreservedEmbedderData_181_89a47(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceGetContinuationPreservedEmbedderData_1243_21270(
            this as *mut GraphEmitter_dc67,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_655ab(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_2881(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceGlobalGet_OpIndex_const_WasmGlobal_ptr_OpIndex_WasmGlobal_ptr_181_2a75d(
        this: *mut Self,
        args: OpIndex,
        args_2: *const WasmGlobal,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceGlobalGet_OpIndex_const_WasmGlobal_ptr_OpIndex_WasmGlobal_ptr_1243_3d268(this as *mut GraphEmitter_dc67, args, args_2);
        Self::turboshaft_UpdateEpoch_OpIndex_185_3bd25(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_GlobalGetOp_OpIndex_318_a7464(this, result)
    }

    #[inline]
    pub unsafe fn ReduceGlobalSet_OpIndex_OpIndex_1c0b(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const WasmGlobal,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceGlobalSet_OpIndex_OpIndex_98d5(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_8d401(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_GlobalSetOp_OpIndex_318_e4d42(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_181_50806(
        this: *mut Self,
        args: *mut Block,
        args_2: bool,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = ReducerBase::<GraphEmitter_dc67>::turboshaft_ReduceGoto_Block_ptr_bool_96679(
            this as *mut ReducerBase<GraphEmitter_dc67>,
            args,
            args_2,
        )
        .base;
        Self::turboshaft_UpdateEpoch_OpIndex_185_664d3(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceIsNull_OpIndex_ValueType_OpIndex_ValueType_181_a8290(
        this: *mut Self,
        args: OpIndex,
        args_2: ValueType,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceIsNull_OpIndex_ValueType_OpIndex_ValueType_1243_eb074(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_9a55b(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_IsNullOp_OpIndex_318_fa7a1(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceIsRootConstant_OpIndex_RootIndex_OpIndex_RootIndex_181_f0344(
        this: *mut Self,
        args: OpIndex,
        args_2: RootIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceIsRootConstant_OpIndex_RootIndex_OpIndex_RootIndex_1243_70bd9(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_abac3(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_IsRootConstantOp_OpIndex_318_7fc81(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceJSStackCheck_OpIndex_OptionalOpIndex_Kind_OpIndex_OptionalOpIndex_Kind_181_b52f2(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceJSStackCheck_OpIndex_OptionalOpIndex_Kind_OpIndex_OptionalOpIndex_Kind_1243_c30be(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_JSStackCheckOp_OpIndex_185_590ea(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_JSStackCheckOp_OpIndex_318_23116(this, result)
    }

    #[inline]
    pub unsafe fn ReduceLoad_OpIndex_4f98(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOp_Kind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceLoad_OpIndex_4ca2(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        Self::turboshaft_UpdateEpoch_LoadOp_OpIndex_185_644eb(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_LoadOp_OpIndex_318_3f165(this, result)
    }

    #[inline]
    pub unsafe fn ReduceLoadDataViewElement_OpIndex_OpIndex_56ce(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceLoadDataViewElement_OpIndex_OpIndex_813e(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_e8b13(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_LoadDataViewElementOp_OpIndex_318_9b52d(this, result)
    }

    #[inline]
    pub unsafe fn ReduceLoadDictionaryField_OpIndex_OpIndex_106e(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = ReducerBase::<GraphEmitter_dc67>::ReduceLoadDictionaryField_OpIndex_OpIndex_050f(
            this as *mut ReducerBase<GraphEmitter_dc67>,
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
        Self::turboshaft_UpdateEpoch_OpIndex_185_ab355(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoadExternalPointer_OpIndex_ExternalPointerTagRange_OpIndex_ExternalPointerTagRange_181_ffc4e(
        this: *mut Self,
        args: OpIndex,
        args_2: TagRange,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceLoadExternalPointer_OpIndex_ExternalPointerTagRange_OpIndex_ExternalPointerTagRange_1243_ad243(this as *mut GraphEmitter_dc67, args, args_2);
        Self::turboshaft_UpdateEpoch_OpIndex_185_b301b(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_LoadExternalPointerOp_OpIndex_318_758dc(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoadFieldByIndex_OpIndex_OpIndex_OpIndex_OpIndex_181_1742b(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceLoadFieldByIndex_OpIndex_OpIndex_OpIndex_OpIndex_1243_c3756(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_c3b6d(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_LoadFieldByIndexOp_OpIndex_318_93035(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoadMessage_OpIndex_OpIndex_181_4ced3(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceLoadMessage_OpIndex_OpIndex_1243_0e39f(
            this as *mut GraphEmitter_dc67,
            args,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_8b6c7(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_LoadMessageOp_OpIndex_318_81c4a(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoadRootRegister_181_80a4d(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceLoadRootRegister_1243_dee45(this as *mut GraphEmitter_dc67);
        Self::turboshaft_UpdateEpoch_OpIndex_185_c1be5(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_LoadRootRegisterOp_OpIndex_318_1d3ce(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoadStackArgument_OpIndex_OpIndex_OpIndex_OpIndex_181_2deab(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceLoadStackArgument_OpIndex_OpIndex_OpIndex_OpIndex_1243_2aadd(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_f24f7(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_LoadStackArgumentOp_OpIndex_318_12434(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoadStackPointer_181_17124(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceLoadStackPointer_1243_4a203(this as *mut GraphEmitter_dc67);
        Self::turboshaft_UpdateEpoch_OpIndex_185_928e9(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_LoadStackPointerOp_OpIndex_318_98873(this, result)
    }

    #[inline]
    pub unsafe fn ReduceLoadTrustedPointer_OpIndex_OpIndex_2536(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOp_Kind,
        args_4: TagRange,
        args_5: i32,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceLoadTrustedPointer_OpIndex_OpIndex_4674(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::turboshaft_UpdateEpoch_LoadTrustedPointerOp_OpIndex_185_aa18d(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_LoadTrustedPointerOp_OpIndex_318_961b8(this, result)
    }

    #[inline]
    pub unsafe fn ReduceLoadTypedElement_OpIndex_OpIndex_95f5(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceLoadTypedElement_OpIndex_OpIndex_13d6(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_ff2d9(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_LoadTypedElementOp_OpIndex_318_2b332(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceMajorGCForCompilerTesting_181_76885(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceMajorGCForCompilerTesting_1243_13179(this as *mut GraphEmitter_dc67);
        Self::turboshaft_UpdateEpoch_OpIndex_185_967d1(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_MajorGCForCompilerTestingOp_OpIndex_318_253bd(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceMakeTuple_Vector_const_V_Any_Vector_const_V_Any_181_b91df(
        this: *mut Self,
        args: base_Vector_d161b<V<Any>>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceMakeTuple_Vector_const_V_Any_Vector_const_V_Any_1243_352f1(
            this as *mut GraphEmitter_dc67,
            args,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_5889f(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_MakeTupleOp_OpIndex_318_aee57(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceMakeTuple_Vector_OpIndex_Vector_OpIndex_181_55852(
        this: *mut Self,
        args: base_Vector_02473<OpIndex>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceMakeTuple_Vector_OpIndex_Vector_OpIndex_1243_9f03d(
            this as *mut GraphEmitter_dc67,
            args,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_5889f(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_MakeTupleOp_OpIndex_318_aee57(this, result)
    }

    #[inline]
    pub unsafe fn ReduceMaybeGrowFastElements_OpIndex_OpIndex_de5a(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceMaybeGrowFastElements_OpIndex_OpIndex_8e90(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_2eceb(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_MaybeGrowFastElementsOp_OpIndex_318_5c33f(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceMemoryBarrier_AtomicMemoryOrder_AtomicMemoryOrder_181_a4fee(
        this: *mut Self,
        args: AtomicMemoryOrder,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceMemoryBarrier_AtomicMemoryOrder_AtomicMemoryOrder_1243_1f0f9(
            this as *mut GraphEmitter_dc67,
            args,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_2eeb3(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_MemoryBarrierOp_OpIndex_318_ad308(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceMemoryCopy_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_181_8641e(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceMemoryCopy_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_1243_b20f1(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
                args_3,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_cac43(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_MemoryCopyOp_OpIndex_318_9af66(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceMemoryFill_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_181_2fd4b(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceMemoryFill_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_1243_ca9c8(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
                args_3,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_5ab0b(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_MemoryFillOp_OpIndex_318_8c4fc(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceNewArgumentsElements_OpIndex_CreateArgumentsType_i32_OpIndex_CreateArgumentsType_i32_181_db4f2(
        this: *mut Self,
        args: OpIndex,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceNewArgumentsElements_OpIndex_CreateArgumentsType_i32_OpIndex_CreateArgumentsType_i32_1243_3b2a5(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_OpIndex_185_62d17(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_NewArgumentsElementsOp_OpIndex_318_59d83(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceNewArray_OpIndex_Kind_AllocationType_OpIndex_Kind_AllocationType_181_4e57b(
        this: *mut Self,
        args: OpIndex,
        args_2: NewArrayOp_Kind,
        args_3: AllocationType,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceNewArray_OpIndex_Kind_AllocationType_OpIndex_Kind_AllocationType_1243_d1b6e(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_OpIndex_185_b9b39(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_NewArrayOp_OpIndex_318_7879b(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceNewConsString_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_181_3250b(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceNewConsString_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_1243_6b7b8(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_OpIndex_185_53ec9(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_NewConsStringOp_OpIndex_318_e38bf(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceNull_ValueType_ValueType_181_5001e(this: *mut Self, args: ValueType) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceNull_ValueType_ValueType_1243_2606f(
            this as *mut GraphEmitter_dc67,
            args,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_d0c57(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_NullOp_OpIndex_318_71f16(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceObjectIs_OpIndex_Kind_InputAssumptions_OpIndex_Kind_InputAssumptions_181_395f2(
        this: *mut Self,
        args: OpIndex,
        args_2: ObjectIsOp_Kind,
        args_3: ObjectIsOp_InputAssumptions,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceObjectIs_OpIndex_Kind_InputAssumptions_OpIndex_Kind_InputAssumptions_1243_cfc6f(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_OpIndex_185_3aa9d(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ObjectIsOp_OpIndex_318_f2f79(this, result)
    }

    #[inline]
    pub unsafe fn ReduceObjectIsNumericValue_OpIndex_6ab2(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceObjectIsNumericValue_OpIndex_206b(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_6b909(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ObjectIsNumericValueOp_OpIndex_318_3a7cd(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceOsrValue_i32_i32_181_74ffa(this: *mut Self, args: i32) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceOsrValue_i32_i32_1243_be5d7(this as *mut GraphEmitter_dc67, args);
        Self::turboshaft_UpdateEpoch_OpIndex_185_596e7(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_OsrValueOp_OpIndex_318_06b10(this, result)
    }

    #[inline]
    pub unsafe fn ReduceOverflowCheckedBinop_OpIndex_OpIndex_85bc(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceOverflowCheckedBinop_OpIndex_OpIndex_9ec6(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_45b3b(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_OverflowCheckedBinopOp_OpIndex_318_49908(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceOverflowCheckedUnary_OpIndex_Kind_WordRepresentation_OpIndex_Kind_WordRepresentation_181_a5862(
        this: *mut Self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceOverflowCheckedUnary_OpIndex_Kind_WordRepresentation_OpIndex_Kind_WordRepresentation_1243_761f0(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_OpIndex_185_9d833(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_OverflowCheckedUnaryOp_OpIndex_318_4f80d(this, result)
    }

    #[inline]
    pub unsafe fn ReduceParameter_i32_c9b8(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceParameter_i32_5f6b(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_OpIndex_185_0255b(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ParameterOp_OpIndex_318_78077(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePause_181_bcd6d(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReducePause_1243_279ad(this as *mut GraphEmitter_dc67);
        Self::turboshaft_UpdateEpoch_OpIndex_185_00fad(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_PauseOp_OpIndex_318_76f89(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePendingLoopPhi_OpIndex_RegisterRepresentation_OpIndex_RegisterRepresentation_181_1017d(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            ReducerBase::<GraphEmitter_dc67>::turboshaft_ReducePendingLoopPhi_OpIndex_RegisterRepresentation_73eeb(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                args,
                args_2,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_89fab(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReducePhi_2189(
        this: *mut Self,
        args: base_Vector_d161b<OpIndex>,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            ReducerBase::<GraphEmitter_dc67>::turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_8d035(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                args,
                args_2,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_6dc09(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_PhiOp_OpIndex_318_04ece(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePrepareForLoop_OpIndex_FeedbackSource_OpIndex_FeedbackSource_181_510a1(
        this: *mut Self,
        args: OpIndex,
        args_2: FeedbackSource,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReducePrepareForLoop_OpIndex_FeedbackSource_OpIndex_FeedbackSource_1243_76a89(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_fe2d9(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_PrepareForLoopOp_OpIndex_318_e64d4(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceProcessWasmArgument_OpIndex_OpIndex_OpIndex_OpIndex_181_1f69e(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceProcessWasmArgument_OpIndex_OpIndex_OpIndex_OpIndex_1243_52d5e(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_6588d(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ProcessWasmArgumentOp_OpIndex_318_06b60(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceProjection_V_Any_u16_RegisterRepresentation_V_Any_u16_RegisterRepresentation_181_69d19(
        this: *mut Self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceProjection_V_Any_u16_RegisterRepresentation_V_Any_u16_RegisterRepresentation_1243_ca21f(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_OpIndex_185_598eb(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ProjectionOp_OpIndex_318_2fde3(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceRetain_OpIndex_OpIndex_181_e5497(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceRetain_OpIndex_OpIndex_1243_2923d(this as *mut GraphEmitter_dc67, args);
        Self::turboshaft_UpdateEpoch_OpIndex_185_aae8d(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_RetainOp_OpIndex_318_e6d84(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceReturn_OpIndex_Vector_OpIndex_OpIndex_Vector_OpIndex_181_55c04(
        this: *mut Self,
        args: OpIndex,
        args_2: base_Vector_02473<OpIndex>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceReturn_OpIndex_Vector_OpIndex_OpIndex_Vector_OpIndex_1243_77e67(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_6234f(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceRootConstant_RootIndex_RootIndex_181_41dde(
        this: *mut Self,
        args: RootIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceRootConstant_RootIndex_RootIndex_1243_4983c(
            this as *mut GraphEmitter_dc67,
            args,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_d9169(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_RootConstantOp_OpIndex_318_af4e6(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceRttCanon_OpIndex_ModuleTypeIndex_OpIndex_ModuleTypeIndex_181_8178d(
        this: *mut Self,
        args: OpIndex,
        args_2: ModuleTypeIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceRttCanon_OpIndex_ModuleTypeIndex_OpIndex_ModuleTypeIndex_1243_a766f(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_ed127(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_RttCanonOp_OpIndex_318_aeb38(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_181_dabac(
        this: *mut Self,
        args: V<FixedArray>,
        args_2: ModuleTypeIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_1243_9c7ba(this as *mut GraphEmitter_dc67, args, args_2);
        Self::turboshaft_UpdateEpoch_OpIndex_185_ed127(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_RttCanonOp_OpIndex_318_aeb38(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceRuntimeAbort_AbortReason_AbortReason_181_95679(
        this: *mut Self,
        args: AbortReason,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceRuntimeAbort_AbortReason_AbortReason_1243_2b805(
            this as *mut GraphEmitter_dc67,
            args,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_87c6d(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_RuntimeAbortOp_OpIndex_318_5abfa(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSameValue_OpIndex_OpIndex_Mode_OpIndex_OpIndex_Mode_181_247db(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: SameValueOp_Mode,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSameValue_OpIndex_OpIndex_Mode_OpIndex_OpIndex_Mode_1243_508bb(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_7d507(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_SameValueOp_OpIndex_318_f8137(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSelect_OpIndex_OpIndex_039e(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOp_Implementation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceSelect_OpIndex_OpIndex_d72f(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_16b47(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_SelectOp_OpIndex_318_83ae5(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSetContinuationPreservedEmbedderData_OpIndex_OpIndex_181_cb83d(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceSetContinuationPreservedEmbedderData_OpIndex_OpIndex_1243_d0077(
                this as *mut GraphEmitter_dc67,
                args,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_01459(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_32bc(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSetStackPointer_OpIndex_OpIndex_181_ca1aa(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSetStackPointer_OpIndex_OpIndex_1243_5b6db(
            this as *mut GraphEmitter_dc67,
            args,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_dafe1(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_SetStackPointerOp_OpIndex_318_6ade5(this, result)
    }

    #[inline]
    pub unsafe fn ReduceShift_OpIndex_OpIndex_5b24(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceShift_OpIndex_OpIndex_fa29(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_88e0d(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_ShiftOp_OpIndex_318_cb2a2(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd128Binop_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_181_9a07a(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128BinopOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceSimd128Binop_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_1243_1d29d(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
                args_3,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_f4f9d(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd128BinopOp_OpIndex_318_34569(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd128Constant_array_u8_16_array_u8_16_181_63ab7(
        this: *mut Self,
        args: __Cr_array_b7f31<u8, 16>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSimd128Constant_array_u8_16_array_u8_16_1243_43d07(
            this as *mut GraphEmitter_dc67,
            args,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_5d9a5(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd128ConstantOp_OpIndex_318_5ed89(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd128ExtractLane_OpIndex_Kind_u8_OpIndex_Kind_u8_181_d4cc7(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ExtractLaneOp_Kind,
        args_3: u8,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSimd128ExtractLane_OpIndex_Kind_u8_OpIndex_Kind_u8_1243_56daf(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_61ced(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd128ExtractLaneOp_OpIndex_318_3ef7f(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd128LaneMemory_OpIndex_OpIndex_b692(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128LaneMemoryOp_Mode,
        args_5: LoadOp_Kind,
        args_6: Simd128LaneMemoryOp_LaneKind,
        args_7: u8,
        args_8: i32,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceSimd128LaneMemory_OpIndex_OpIndex_2de2(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::turboshaft_UpdateEpoch_Simd128LaneMemoryOp_OpIndex_185_4904a(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd128LaneMemoryOp_OpIndex_318_1fffe(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd128LoadPairDeinterleave_OpIndex_OpIndex_Kind_Kind_OpIndex_OpIndex_Kind_Kind_181_4080c(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOp_Kind,
        args_4: Simd128LoadPairDeinterleaveOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSimd128LoadPairDeinterleave_OpIndex_OpIndex_Kind_Kind_OpIndex_OpIndex_Kind_Kind_1243_4e296(this as *mut GraphEmitter_dc67, args, args_2, args_3, args_4);
        Self::turboshaft_UpdateEpoch_Simd128LoadPairDeinterleaveOp_OpIndex_185_df837(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd128LoadPairDeinterleaveOp_OpIndex_318_21d52(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd128LoadTransform_OpIndex_OpIndex_0f30(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOp_Kind,
        args_4: Simd128LoadTransformOp_TransformKind,
        args_5: i32,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceSimd128LoadTransform_OpIndex_OpIndex_4cee(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::turboshaft_UpdateEpoch_Simd128LoadTransformOp_OpIndex_185_f8018(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd128LoadTransformOp_OpIndex_318_530a3(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd128MoveLane_OpIndex_OpIndex_Kind_u8_u8_OpIndex_OpIndex_Kind_u8_u8_181_7b79f(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOp_Kind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSimd128MoveLane_OpIndex_OpIndex_Kind_u8_u8_OpIndex_OpIndex_Kind_u8_u8_1243_af8af(this as *mut GraphEmitter_dc67, args, args_2, args_3, args_4, args_5);
        Self::turboshaft_UpdateEpoch_OpIndex_185_f693f(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd128MoveLaneOp_OpIndex_318_6163e(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd128Reduce_OpIndex_Kind_OpIndex_Kind_181_8af45(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ReduceOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSimd128Reduce_OpIndex_Kind_OpIndex_Kind_1243_ea5c1(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_819f9(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd128ReduceOp_OpIndex_318_b7126(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd128ReplaceLane_OpIndex_OpIndex_Kind_u8_OpIndex_OpIndex_Kind_u8_181_f0e63(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOp_Kind,
        args_4: u8,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSimd128ReplaceLane_OpIndex_OpIndex_Kind_u8_OpIndex_OpIndex_Kind_u8_1243_5b073(this as *mut GraphEmitter_dc67, args, args_2, args_3, args_4);
        Self::turboshaft_UpdateEpoch_OpIndex_185_acbf3(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd128ReplaceLaneOp_OpIndex_318_0ca17(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd128Shift_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_181_e876d(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceSimd128Shift_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_1243_16544(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
                args_3,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_cee47(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd128ShiftOp_OpIndex_318_d9254(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd128Shuffle_OpIndex_OpIndex_Kind_array_u8_16_OpIndex_OpIndex_Kind_array_u8_16_181_20ca6(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOp_Kind,
        args_4: __Cr_array_b7f31<u8, 16>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSimd128Shuffle_OpIndex_OpIndex_Kind_array_u8_16_OpIndex_OpIndex_Kind_array_u8_16_1243_6df1e(this as *mut GraphEmitter_dc67, args, args_2, args_3, args_4);
        Self::turboshaft_UpdateEpoch_OpIndex_185_217e3(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd128ShuffleOp_OpIndex_318_cc392(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd128Splat_OpIndex_Kind_OpIndex_Kind_181_cf517(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128SplatOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSimd128Splat_OpIndex_Kind_OpIndex_Kind_1243_8b874(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_4885b(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd128SplatOp_OpIndex_318_f3730(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd128Ternary_OpIndex_OpIndex_OpIndex_Kind_OpIndex_OpIndex_OpIndex_Kind_181_01162(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSimd128Ternary_OpIndex_OpIndex_OpIndex_Kind_OpIndex_OpIndex_OpIndex_Kind_1243_90eae(this as *mut GraphEmitter_dc67, args, args_2, args_3, args_4);
        Self::turboshaft_UpdateEpoch_OpIndex_185_5ea13(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd128TernaryOp_OpIndex_318_aa944(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd128Test_OpIndex_Kind_OpIndex_Kind_181_c80c7(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128TestOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSimd128Test_OpIndex_Kind_OpIndex_Kind_1243_a21de(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_b5b0d(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd128TestOp_OpIndex_318_98f13(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd128Unary_OpIndex_Kind_OpIndex_Kind_181_665de(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128UnaryOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSimd128Unary_OpIndex_Kind_OpIndex_Kind_1243_d2728(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_79013(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd128UnaryOp_OpIndex_318_2b882(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd256Binop_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_181_94801(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256BinopOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceSimd256Binop_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_1243_5623c(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
                args_3,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_25797(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd256BinopOp_OpIndex_318_89bb7(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd256Constant_array_u8_32_array_u8_32_181_93363(
        this: *mut Self,
        args: __Cr_array_b7f31<u8, 32>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSimd256Constant_array_u8_32_array_u8_32_1243_328f4(
            this as *mut GraphEmitter_dc67,
            args,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_24107(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd256ConstantOp_OpIndex_318_bc49c(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd256Extract128Lane_OpIndex_u8_OpIndex_u8_181_0ba45(
        this: *mut Self,
        args: OpIndex,
        args_2: u8,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSimd256Extract128Lane_OpIndex_u8_OpIndex_u8_1243_b23dc(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_a1747(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd256Extract128LaneOp_OpIndex_318_a82f9(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd256LoadTransform_OpIndex_OpIndex_9598(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOp_Kind,
        args_4: Simd256LoadTransformOp_TransformKind,
        args_5: i32,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceSimd256LoadTransform_OpIndex_OpIndex_62a7(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::turboshaft_UpdateEpoch_Simd256LoadTransformOp_OpIndex_185_277a2(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd256LoadTransformOp_OpIndex_318_e0cc1(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd256Shift_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_181_6de2f(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256ShiftOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceSimd256Shift_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_1243_6af80(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
                args_3,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_84429(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd256ShiftOp_OpIndex_318_7d5c3(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd256Shufd_OpIndex_u8_OpIndex_u8_181_9c804(
        this: *mut Self,
        args: OpIndex,
        args_2: u8,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSimd256Shufd_OpIndex_u8_OpIndex_u8_1243_ce844(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_4aa65(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd256ShufdOp_OpIndex_318_4e281(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd256Shufps_OpIndex_OpIndex_u8_OpIndex_OpIndex_u8_181_6dde1(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: u8,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSimd256Shufps_OpIndex_OpIndex_u8_OpIndex_OpIndex_u8_1243_a049b(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_f7171(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd256ShufpsOp_OpIndex_318_5c9cf(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd256Splat_OpIndex_Kind_OpIndex_Kind_181_95fb4(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd256SplatOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSimd256Splat_OpIndex_Kind_OpIndex_Kind_1243_f5835(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_b787f(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd256SplatOp_OpIndex_318_ec08f(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd256Ternary_OpIndex_OpIndex_OpIndex_Kind_OpIndex_OpIndex_OpIndex_Kind_181_896a1(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSimd256Ternary_OpIndex_OpIndex_OpIndex_Kind_OpIndex_OpIndex_OpIndex_Kind_1243_fe4ea(this as *mut GraphEmitter_dc67, args, args_2, args_3, args_4);
        Self::turboshaft_UpdateEpoch_OpIndex_185_76f31(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd256TernaryOp_OpIndex_318_f921f(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd256Unary_OpIndex_Kind_OpIndex_Kind_181_edd7c(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd256UnaryOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSimd256Unary_OpIndex_Kind_OpIndex_Kind_1243_b60ae(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_f7d21(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd256UnaryOp_OpIndex_318_599d2(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd256Unpack_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_181_0220b(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256UnpackOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceSimd256Unpack_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_1243_3ba52(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
                args_3,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_49371(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Simd256UnpackOp_OpIndex_318_d77cc(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimdPack128To256_OpIndex_OpIndex_OpIndex_OpIndex_181_cd4d5(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceSimdPack128To256_OpIndex_OpIndex_OpIndex_OpIndex_1243_b7ec1(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_397d9(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_SimdPack128To256Op_OpIndex_318_a3a6a(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStackPointerGreaterThan_OpIndex_StackCheckKind_OpIndex_StackCheckKind_181_88c3c(
        this: *mut Self,
        args: OpIndex,
        args_2: StackCheckKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceStackPointerGreaterThan_OpIndex_StackCheckKind_OpIndex_StackCheckKind_1243_df419(this as *mut GraphEmitter_dc67, args, args_2);
        Self::turboshaft_UpdateEpoch_OpIndex_185_01bc1(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_StackPointerGreaterThanOp_OpIndex_318_e6ba9(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStackSlot_i32_i32_bool_i32_i32_bool_181_31747(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: bool,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceStackSlot_i32_i32_bool_i32_i32_bool_1243_604f0(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_50457(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_StackSlotOp_OpIndex_318_b8c4a(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStaticAssert_OpIndex_const_i8_ptr_OpIndex_i8_ptr_181_d3eb6(
        this: *mut Self,
        args: OpIndex,
        args_2: *const i8,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceStaticAssert_OpIndex_const_i8_ptr_OpIndex_i8_ptr_1243_61b2b(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_ce029(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_StaticAssertOp_OpIndex_318_603dd(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStore_OpIndex_e78a(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOp_Kind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: __Cr_optional_15d95<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceStore_OpIndex_22e4(
            this as *mut GraphEmitter_dc67,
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
        Self::turboshaft_UpdateEpoch_StoreOp_OpIndex_185_85c51(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_StoreOp_OpIndex_318_1868e(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStoreDataViewElement_OpIndex_OpIndex_3389(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceStoreDataViewElement_OpIndex_OpIndex_f752(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_5b1e9(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_StoreDataViewElementOp_OpIndex_318_f5380(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStoreMessage_OpIndex_OpIndex_OpIndex_OpIndex_181_9d7e3(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceStoreMessage_OpIndex_OpIndex_OpIndex_OpIndex_1243_11943(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_3c309(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_StoreMessageOp_OpIndex_318_8b498(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStoreTypedElement_OpIndex_OpIndex_953d(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceStoreTypedElement_OpIndex_OpIndex_4d6d(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_f07b3(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_StoreTypedElementOp_OpIndex_318_55c71(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringAsWtf16_OpIndex_OpIndex_181_8ee64(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceStringAsWtf16_OpIndex_OpIndex_1243_152e0(
            this as *mut GraphEmitter_dc67,
            args,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_3a915(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_StringAsWtf16Op_OpIndex_318_466d6(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringAt_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_181_ce9ef(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringAtOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceStringAt_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_1243_4aa96(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_100e3(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_StringAtOp_OpIndex_318_9afcf(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringComparison_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_181_483aa(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringComparisonOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceStringComparison_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_1243_7c6bf(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
                args_3,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_a9081(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_StringComparisonOp_OpIndex_318_07ec7(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringConcat_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_181_ac094(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceStringConcat_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_1243_d67c6(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
                args_3,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_bf883(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_StringConcatOp_OpIndex_318_f6ff2(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringFromCodePointAt_OpIndex_OpIndex_OpIndex_OpIndex_181_c8db8(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceStringFromCodePointAt_OpIndex_OpIndex_OpIndex_OpIndex_1243_c0322(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_b9a59(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_StringFromCodePointAtOp_OpIndex_318_170f0(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringIndexOf_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_181_80727(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceStringIndexOf_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_1243_526eb(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_OpIndex_185_0013d(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_StringIndexOfOp_OpIndex_318_ae914(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringLength_OpIndex_OpIndex_181_818bb(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceStringLength_OpIndex_OpIndex_1243_4af21(
            this as *mut GraphEmitter_dc67,
            args,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_fbf69(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_StringLengthOp_OpIndex_318_c190a(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStringLocaleCompareIntl_OpIndex_OpIndex_5316(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = ReducerBase::<GraphEmitter_dc67>::ReduceStringLocaleCompareIntl_OpIndex_OpIndex_9403(
            this as *mut ReducerBase<GraphEmitter_dc67>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
        .base;
        Self::turboshaft_UpdateEpoch_OpIndex_185_35bf5(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringOrOddballStrictEqual_OpIndex_OpIndex_OpIndex_OpIndex_181_1bada(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceStringOrOddballStrictEqual_OpIndex_OpIndex_OpIndex_OpIndex_1243_4d8a9(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_c9b6f(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_StringOrOddballStrictEqualOp_OpIndex_318_3dbe5(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringPrepareForGetCodeUnit_OpIndex_OpIndex_181_9c338(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceStringPrepareForGetCodeUnit_OpIndex_OpIndex_1243_66a6b(
            this as *mut GraphEmitter_dc67,
            args,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_26565(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringSlice_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_181_2a881(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceStringSlice_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_1243_2cb3b(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
                args_3,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_e2b35(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_StringSliceOp_OpIndex_318_aff92(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringSubstring_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_181_46f22(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceStringSubstring_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_1243_557e8(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_OpIndex_185_f02d1(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_StringSubstringOp_OpIndex_318_1beaf(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStringToCaseIntl_OpIndex_OpIndex_287b(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOp_Kind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = ReducerBase::<GraphEmitter_dc67>::ReduceStringToCaseIntl_OpIndex_OpIndex_3019(
            this as *mut ReducerBase<GraphEmitter_dc67>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .base;
        Self::turboshaft_UpdateEpoch_OpIndex_185_63605(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceStructAtomicRMW_OpIndex_OpIndex_1134(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: AtomicRMWOp_BinOp,
        args_5: *const StructType,
        args_6: ModuleTypeIndex,
        args_7: i32,
        args_8: CheckForNull,
        args_9: AtomicMemoryOrder,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceStructAtomicRMW_OpIndex_OpIndex_5b22(
            this as *mut GraphEmitter_dc67,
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
        Self::turboshaft_UpdateEpoch_StructAtomicRMWOp_OpIndex_185_939fb(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_StructAtomicRMWOp_OpIndex_318_974bb(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStructGet_OpIndex_7024(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: *const StructType,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: __Cr_optional_15d95<u8>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceStructGet_OpIndex_f3c3(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::turboshaft_UpdateEpoch_StructGetOp_OpIndex_185_060f3(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_StructGetOp_OpIndex_318_077ca(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStructSet_OpIndex_OpIndex_a1ff(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: __Cr_optional_15d95<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceStructSet_OpIndex_OpIndex_278c(
            this as *mut GraphEmitter_dc67,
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
        Self::turboshaft_UpdateEpoch_StructSetOp_OpIndex_185_683cd(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_StructSetOp_OpIndex_318_05b5b(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSwitch_V_Word32_e703(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: base_Vector_02473<SwitchOp_Case>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            ReducerBase::<GraphEmitter_dc67>::turboshaft_ReduceSwitch_V_Word32_Vector_Case_Block_ptr_BranchHint_6bd89(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                args,
                args_2,
                args_3,
                args_4,
            )
            .base;
        Self::turboshaft_UpdateEpoch_OpIndex_185_fb5f5(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceTaggedBitcast_OpIndex_0e66(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceTaggedBitcast_OpIndex_f0d6(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::turboshaft_UpdateEpoch_TaggedBitcastOp_OpIndex_185_abf91(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_TaggedBitcastOp_OpIndex_318_be849(this, result)
    }

    #[inline]
    pub unsafe fn ReduceTailCall_OpIndex_39aa(
        this: *mut Self,
        args: OpIndex,
        args_2: base_Vector_02473<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::ReduceTailCall_OpIndex_ffa1(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_OpIndex_185_a74a9(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceToNumberOrNumeric_OpIndex_OpIndex_9a77(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Object_Conversion,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = ReducerBase::<GraphEmitter_dc67>::ReduceToNumberOrNumeric_OpIndex_OpIndex_c955(
            this as *mut ReducerBase<GraphEmitter_dc67>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .base;
        Self::turboshaft_UpdateEpoch_OpIndex_185_5b727(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceTransitionAndStoreArrayElement_OpIndex_OpIndex_cb3d(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOp_Kind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceTransitionAndStoreArrayElement_OpIndex_OpIndex_4517(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_25513(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_TransitionAndStoreArrayElementOp_OpIndex_318_91406(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTransitionElementsKind_OpIndex_ElementsTransition_OpIndex_ElementsTransition_181_ea948(
        this: *mut Self,
        args: OpIndex,
        args_2: ElementsTransition,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceTransitionElementsKind_OpIndex_ElementsTransition_OpIndex_ElementsTransition_1243_6193e(this as *mut GraphEmitter_dc67, args, args_2);
        Self::turboshaft_UpdateEpoch_OpIndex_185_56321(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_TransitionElementsKindOp_OpIndex_318_9c32e(this, result)
    }

    #[inline]
    pub unsafe fn ReduceTransitionElementsKindOrCheckMap_OpIndex_OpIndex_14b9(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceTransitionElementsKindOrCheckMap_OpIndex_OpIndex_f77c(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_e3f91(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_286d(this, result)
    }

    #[inline]
    pub unsafe fn ReduceTrapIf_OpIndex_592e(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::ReduceTrapIf_OpIndex_9003(this as *mut GraphEmitter_dc67, args, args_2, args_3, args_4);
        Self::turboshaft_UpdateEpoch_OpIndex_185_f0f17(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_TrapIfOp_OpIndex_318_ad666(this, result)
    }

    #[inline]
    pub unsafe fn ReduceTruncateJSPrimitiveToUntagged_OpIndex_f5c9(
        this: *mut Self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceTruncateJSPrimitiveToUntagged_OpIndex_03bb(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_7aee3(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_TruncateJSPrimitiveToUntaggedOp_OpIndex_318_5996d(this, result)
    }

    #[inline]
    pub unsafe fn ReduceTruncateJSPrimitiveToWord32OrDeopt_OpIndex_OpIndex_e01d(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceTruncateJSPrimitiveToWord32OrDeopt_OpIndex_OpIndex_36f5(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_a03b3(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_c1f7(this, result)
    }

    #[inline]
    pub unsafe fn ReduceTryChange_OpIndex_Kind_1d6a(
        this: *mut Self,
        args: OpIndex,
        args_2: TryChangeOp_Kind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceTryChange_OpIndex_Kind_897d(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_e7cff(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_TryChangeOp_OpIndex_318_649b0(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTypedArrayLength_OpIndex_ElementsKind_OpIndex_ElementsKind_181_04430(
        this: *mut Self,
        args: OpIndex,
        args_2: ElementsKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceTypedArrayLength_OpIndex_ElementsKind_OpIndex_ElementsKind_1243_4f5b0(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_b9779(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_TypedArrayLengthOp_OpIndex_318_003f6(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceUnreachable_181_cf686(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceUnreachable_1243_e5642(this as *mut GraphEmitter_dc67);
        Self::turboshaft_UpdateEpoch_OpIndex_185_2495f(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceWasmAllocateArray_OpIndex_OpIndex_49a6(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceWasmAllocateArray_OpIndex_OpIndex_f96b(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_3884d(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_WasmAllocateArrayOp_OpIndex_318_3fb81(this, result)
    }

    #[inline]
    pub unsafe fn ReduceWasmAllocateStruct_OpIndex_5494(
        this: *mut Self,
        args: OpIndex,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceWasmAllocateStruct_OpIndex_4b0e(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_f6d8d(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_WasmAllocateStructOp_OpIndex_318_57eac(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmFXArgBuffer_181_3d7f0(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceWasmFXArgBuffer_1243_bdfc4(this as *mut GraphEmitter_dc67);
        Self::turboshaft_UpdateEpoch_OpIndex_185_174f3(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_WasmFXArgBufferOp_OpIndex_318_faf30(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmIncCoverageCounter_usize_usize_181_83c9b(
        this: *mut Self,
        args: usize,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceWasmIncCoverageCounter_usize_usize_1243_ddf57(
            this as *mut GraphEmitter_dc67,
            args,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_65593(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_WasmIncCoverageCounterOp_OpIndex_318_413a1(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmRefFunc_OpIndex_u32_OpIndex_u32_181_b88cc(
        this: *mut Self,
        args: OpIndex,
        args_2: u32,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceWasmRefFunc_OpIndex_u32_OpIndex_u32_1243_934da(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_a1e41(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_WasmRefFuncOp_OpIndex_318_aad96(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmStackCheck_Kind_Kind_181_e9765(
        this: *mut Self,
        args: JSStackCheckOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceWasmStackCheck_Kind_Kind_1243_2281e(
            this as *mut GraphEmitter_dc67,
            args,
        );
        Self::turboshaft_UpdateEpoch_WasmStackCheckOp_OpIndex_185_1d955(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_WasmStackCheckOp_OpIndex_318_89adc(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmTrap_OptionalOpIndex_TrapId_OptionalOpIndex_TrapId_181_29410(
        this: *mut Self,
        args: OptionalOpIndex,
        args_2: TrapId,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceWasmTrap_OptionalOpIndex_TrapId_OptionalOpIndex_TrapId_1243_dd580(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_32fd7(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmTypeAnnotation_OpIndex_ValueType_OpIndex_ValueType_181_6dc58(
        this: *mut Self,
        args: OpIndex,
        args_2: ValueType,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceWasmTypeAnnotation_OpIndex_ValueType_OpIndex_ValueType_1243_6ea33(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_95a97(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_WasmTypeAnnotationOp_OpIndex_318_4d182(this, result)
    }

    #[inline]
    pub unsafe fn ReduceWasmTypeCast_OpIndex_80c6(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceWasmTypeCast_OpIndex_8ce7(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_e38cd(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_WasmTypeCastOp_OpIndex_318_7649d(this, result)
    }

    #[inline]
    pub unsafe fn ReduceWasmTypeCheck_OpIndex_58f8(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::ReduceWasmTypeCheck_OpIndex_589f(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_OpIndex_185_dbf37(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_WasmTypeCheckOp_OpIndex_318_5525a(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWeakCollectionGet_OpIndex_OpIndex_OpIndex_OpIndex_181_134b7(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceWeakCollectionGet_OpIndex_OpIndex_OpIndex_OpIndex_1243_ec3f6(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_40cd7(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_WeakCollectionGetOp_OpIndex_318_67a48(this, result)
    }

    #[inline]
    pub unsafe fn ReduceWord32PairBinop_OpIndex_OpIndex_a3a2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceWord32PairBinop_OpIndex_OpIndex_c1da(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_8ba01(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Word32PairBinopOp_OpIndex_318_92e9f(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWord64Add3_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_181_abe70(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceWord64Add3_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_1243_b002c(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
                args_3,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_0ed89(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Word64Add3Op_OpIndex_318_15633(this, result)
    }

    #[inline]
    pub unsafe fn ReduceWord64AddSub128Binop_OpIndex_OpIndex_c3fd(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceWord64AddSub128Binop_OpIndex_OpIndex_90ce(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_88137(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Word64AddSub128BinopOp_OpIndex_318_1b1b5(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWord64MulWide_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_181_21fa3(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Word64MulWideOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result =
            GraphEmitter_dc67::turboshaft_ReduceWord64MulWide_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_1243_e65b7(
                this as *mut GraphEmitter_dc67,
                args,
                args_2,
                args_3,
            );
        Self::turboshaft_UpdateEpoch_OpIndex_185_65385(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_Word64MulWideOp_OpIndex_318_6adf7(this, result)
    }

    #[inline]
    pub unsafe fn ReduceWordBinop_OpIndex_OpIndex_8f20(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceWordBinop_OpIndex_OpIndex_64a7(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_862df(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_WordBinopOp_OpIndex_318_a857b(this, result)
    }

    #[inline]
    pub unsafe fn ReduceWordBinopDeoptOnOverflow_OpIndex_OpIndex_b813(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOp_Kind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::ReduceWordBinopDeoptOnOverflow_OpIndex_OpIndex_4ca4(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        Self::turboshaft_UpdateEpoch_OpIndex_185_de2a3(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_WordBinopDeoptOnOverflowOp_OpIndex_318_77e01(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWordUnary_OpIndex_Kind_WordRepresentation_OpIndex_Kind_WordRepresentation_181_712f8(
        this: *mut Self,
        args: OpIndex,
        args_2: WordUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<
            Assembler_GraphVisitor_f4d1,
        >(this)));
        let result = GraphEmitter_dc67::turboshaft_ReduceWordUnary_OpIndex_Kind_WordRepresentation_OpIndex_Kind_WordRepresentation_1243_20845(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::turboshaft_UpdateEpoch_OpIndex_185_ca7a7(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::turboshaft_AddOrFind_WordUnaryOp_OpIndex_318_db7ea(this, result)
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_ArrayAtomicRMWOp_OpIndex_185_e3852(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT::<ArrayAtomicRMWOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<ArrayAtomicRMWOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if ArrayAtomicRMWOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_ArrayGetOp_OpIndex_185_b2e29(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT::<ArrayGetOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<ArrayGetOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if ArrayGetOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_ArrayLengthOp_OpIndex_185_74bda(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT::<ArrayLengthOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<ArrayLengthOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if ArrayLengthOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_ArraySetOp_OpIndex_185_102c2(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT::<ArraySetOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<ArraySetOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if ArraySetOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_AtomicRMWOp_OpIndex_185_34a4e(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT::<AtomicRMWOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<AtomicRMWOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if AtomicRMWOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_AtomicWord32PairOp_OpIndex_185_01801(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT::<AtomicWord32PairOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<AtomicWord32PairOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if AtomicWord32PairOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_CallOp_OpIndex_185_97f10(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT::<CallOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<CallOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if CallOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_FindOrderedHashEntryOp_OpIndex_185_2822e(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT::<FindOrderedHashEntryOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<FindOrderedHashEntryOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if FindOrderedHashEntryOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_JSStackCheckOp_OpIndex_185_590ea(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT::<JSStackCheckOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<JSStackCheckOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if JSStackCheckOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_LoadOp_OpIndex_185_644eb(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT::<LoadOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<LoadOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if LoadOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_LoadTrustedPointerOp_OpIndex_185_aa18d(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT::<LoadTrustedPointerOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<LoadTrustedPointerOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if LoadTrustedPointerOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_Simd128LaneMemoryOp_OpIndex_185_4904a(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT::<Simd128LaneMemoryOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<Simd128LaneMemoryOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if Simd128LaneMemoryOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_Simd128LoadPairDeinterleaveOp_OpIndex_185_df837(
        this: *mut Self,
        idx: OpIndex,
    ) {
        let mut effects = OperationT::<Simd128LoadPairDeinterleaveOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<Simd128LoadPairDeinterleaveOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if Simd128LoadPairDeinterleaveOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_Simd128LoadTransformOp_OpIndex_185_f8018(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT::<Simd128LoadTransformOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<Simd128LoadTransformOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if Simd128LoadTransformOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_Simd256LoadTransformOp_OpIndex_185_277a2(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT::<Simd256LoadTransformOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<Simd256LoadTransformOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if Simd256LoadTransformOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_StoreOp_OpIndex_185_85c51(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT::<StoreOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<StoreOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if StoreOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_StructAtomicRMWOp_OpIndex_185_939fb(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT::<StructAtomicRMWOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<StructAtomicRMWOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if StructAtomicRMWOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_StructGetOp_OpIndex_185_060f3(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT::<StructGetOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<StructGetOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if StructGetOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_StructSetOp_OpIndex_185_683cd(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT::<StructSetOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<StructSetOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if StructSetOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_TaggedBitcastOp_OpIndex_185_abf91(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT::<TaggedBitcastOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<TaggedBitcastOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if TaggedBitcastOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UpdateEpoch_WasmStackCheckOp_OpIndex_185_1d955(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT::<WasmStackCheckOp>::turboshaft_EffectsIfStatic_ba2c3();
        if effects.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<OpEffects>::__Cr_value_f7c19(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op = Operation::Cast_const::<WasmStackCheckOp>(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                idx,
            ));
            if WasmStackCheckOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_AbortCSADcheckOp_OpIndex_318_22333(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<AbortCSADcheckOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const AbortCSADcheckOp;
        if !Self::EffectsAllowGVN_AbortCSADcheckOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_AbortCSADcheckOp_AbortCSADcheckOp_ref_usize_ptr_361_09af1(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_AllocateOp_OpIndex_318_fcf9b(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<AllocateOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const AllocateOp;
        if !Self::EffectsAllowGVN_AllocateOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_AllocateOp_AllocateOp_ref_usize_ptr_361_46670(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_AnyConvertExternOp_OpIndex_318_3af07(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<AnyConvertExternOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const AnyConvertExternOp;
        if !Self::EffectsAllowGVN_AnyConvertExternOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_AnyConvertExternOp_AnyConvertExternOp_ref_usize_ptr_361_80b18(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ArgumentsLengthOp_OpIndex_318_6f002(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ArgumentsLengthOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ArgumentsLengthOp;
        if !Self::EffectsAllowGVN_ArgumentsLengthOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_ArgumentsLengthOp_ArgumentsLengthOp_ref_usize_ptr_361_b454c(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ArrayAtomicRMWOp_OpIndex_318_55743(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ArrayAtomicRMWOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ArrayAtomicRMWOp;
        if !Self::EffectsAllowGVN_ArrayAtomicRMWOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_ArrayAtomicRMWOp_ArrayAtomicRMWOp_ref_usize_ptr_361_9a119(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ArrayGetOp_OpIndex_318_4d132(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ArrayGetOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ArrayGetOp;
        if !Self::EffectsAllowGVN_ArrayGetOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_ArrayGetOp_ArrayGetOp_ref_usize_ptr_361_fd099(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ArrayLengthOp_OpIndex_318_ed351(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ArrayLengthOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ArrayLengthOp;
        if !Self::EffectsAllowGVN_ArrayLengthOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_ArrayLengthOp_ArrayLengthOp_ref_usize_ptr_361_b6707(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ArraySetOp_OpIndex_318_30d0d(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ArraySetOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ArraySetOp;
        if !Self::EffectsAllowGVN_ArraySetOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_ArraySetOp_ArraySetOp_ref_usize_ptr_361_be203(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_AssertNotNullOp_OpIndex_318_38e80(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<AssertNotNullOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const AssertNotNullOp;
        if !Self::EffectsAllowGVN_AssertNotNullOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_AssertNotNullOp_AssertNotNullOp_ref_usize_ptr_361_b920d(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_AssumeMapOp_OpIndex_318_a4544(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<AssumeMapOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const AssumeMapOp;
        if !Self::EffectsAllowGVN_AssumeMapOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_AssumeMapOp_AssumeMapOp_ref_usize_ptr_361_bd003(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_AtomicRMWOp_OpIndex_318_d5df1(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<AtomicRMWOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const AtomicRMWOp;
        if !Self::EffectsAllowGVN_AtomicRMWOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_AtomicRMWOp_AtomicRMWOp_ref_usize_ptr_361_083c7(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_AtomicWord32PairOp_OpIndex_318_d2480(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<AtomicWord32PairOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const AtomicWord32PairOp;
        if !Self::EffectsAllowGVN_AtomicWord32PairOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_AtomicWord32PairOp_AtomicWord32PairOp_ref_usize_ptr_361_754bc(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_BigIntBinopOp_OpIndex_318_a04a0(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<BigIntBinopOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const BigIntBinopOp;
        if !Self::EffectsAllowGVN_BigIntBinopOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_BigIntBinopOp_BigIntBinopOp_ref_usize_ptr_361_618ac(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_BigIntComparisonOp_OpIndex_318_b253e(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<BigIntComparisonOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const BigIntComparisonOp;
        if !Self::EffectsAllowGVN_BigIntComparisonOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_BigIntComparisonOp_BigIntComparisonOp_ref_usize_ptr_361_2ad94(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_BigIntUnaryOp_OpIndex_318_7e973(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<BigIntUnaryOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const BigIntUnaryOp;
        if !Self::EffectsAllowGVN_BigIntUnaryOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_BigIntUnaryOp_BigIntUnaryOp_ref_usize_ptr_361_0dd07(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_BitcastWord32PairToFloat64Op_OpIndex_318_4be6c(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<BitcastWord32PairToFloat64Op>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const BitcastWord32PairToFloat64Op;
        if !Self::EffectsAllowGVN_BitcastWord32PairToFloat64Op_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_BitcastWord32PairToFloat64Op_BitcastWord32PairToFloat64Op_ref_usize_ptr_361_c2d13(
                this,
                op,
                &raw mut hash,
            );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ChangeOp_OpIndex_318_13cd2(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ChangeOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ChangeOp;
        if !Self::EffectsAllowGVN_ChangeOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_ChangeOp_ChangeOp_ref_usize_ptr_361_9d24b(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ChangeOrDeoptOp_OpIndex_318_838bf(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ChangeOrDeoptOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ChangeOrDeoptOp;
        if !Self::EffectsAllowGVN_ChangeOrDeoptOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_ChangeOrDeoptOp_ChangeOrDeoptOp_ref_usize_ptr_361_2ba9d(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_CheckEqualsInternalizedStringOp_OpIndex_318_15a59(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<CheckEqualsInternalizedStringOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const CheckEqualsInternalizedStringOp;
        if !Self::EffectsAllowGVN_CheckEqualsInternalizedStringOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_CheckEqualsInternalizedStringOp_CheckEqualsInternalizedStringOp_ref_usize_ptr_3_5b66a(
                this,
                op,
                &raw mut hash,
            );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_CheckHomomorphicOp_OpIndex_318_bc76b(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<CheckHomomorphicOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const CheckHomomorphicOp;
        if !Self::EffectsAllowGVN_CheckHomomorphicOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_CheckHomomorphicOp_CheckHomomorphicOp_ref_usize_ptr_361_6cbf5(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_CheckMaglevTypeOp_OpIndex_318_6bd17(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<CheckMaglevTypeOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const CheckMaglevTypeOp;
        if !Self::EffectsAllowGVN_CheckMaglevTypeOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_CheckMaglevTypeOp_CheckMaglevTypeOp_ref_usize_ptr_361_bd313(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_CheckMapsOp_OpIndex_318_893c2(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<CheckMapsOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const CheckMapsOp;
        if !Self::EffectsAllowGVN_CheckMapsOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_CheckMapsOp_CheckMapsOp_ref_usize_ptr_361_53d58(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_CheckTurboshaftTypeOfOp_OpIndex_318_49ec7(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<CheckTurboshaftTypeOfOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const CheckTurboshaftTypeOfOp;
        if !Self::EffectsAllowGVN_CheckTurboshaftTypeOfOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_CheckTurboshaftTypeOfOp_CheckTurboshaftTypeOfOp_ref_usize_ptr_361_ea3e6(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_CheckedClosureOp_OpIndex_318_b6d5f(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<CheckedClosureOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const CheckedClosureOp;
        if !Self::EffectsAllowGVN_CheckedClosureOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_CheckedClosureOp_CheckedClosureOp_ref_usize_ptr_361_900ca(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_CompareMapsOp_OpIndex_318_8388e(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<CompareMapsOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const CompareMapsOp;
        if !Self::EffectsAllowGVN_CompareMapsOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_CompareMapsOp_CompareMapsOp_ref_usize_ptr_361_0a854(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ComparisonOp_OpIndex_318_3336a(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ComparisonOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ComparisonOp;
        if !Self::EffectsAllowGVN_ComparisonOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_ComparisonOp_ComparisonOp_ref_usize_ptr_361_add84(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ConstantOp_OpIndex_318_61c59(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ConstantOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ConstantOp;
        if !Self::EffectsAllowGVN_ConstantOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_ConstantOp_ConstantOp_ref_usize_ptr_361_fa976(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ConvertJSPrimitiveToObjectOp_OpIndex_318_ade57(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ConvertJSPrimitiveToObjectOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ConvertJSPrimitiveToObjectOp;
        if !Self::EffectsAllowGVN_ConvertJSPrimitiveToObjectOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_ConvertJSPrimitiveToObjectOp_ConvertJSPrimitiveToObjectOp_ref_usize_ptr_361_4485d(
                this,
                op,
                &raw mut hash,
            );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ConvertJSPrimitiveToUntaggedOp_OpIndex_318_3571a(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ConvertJSPrimitiveToUntaggedOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ConvertJSPrimitiveToUntaggedOp;
        if !Self::EffectsAllowGVN_ConvertJSPrimitiveToUntaggedOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_ConvertJSPrimitiveToUntaggedOp_ConvertJSPrimitiveToUntaggedOp_ref_usize_ptr_36_fbb09(
                this,
                op,
                &raw mut hash,
            );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_873a(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ConvertJSPrimitiveToUntaggedOrDeoptOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ConvertJSPrimitiveToUntaggedOrDeoptOp;
        if !Self::EffectsAllowGVN_ConvertJSPrimitiveToUntaggedOrDeoptOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::Find_b9b1(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ConvertOp_OpIndex_318_c46b7(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ConvertOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ConvertOp;
        if !Self::EffectsAllowGVN_ConvertOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_ConvertOp_ConvertOp_ref_usize_ptr_361_1c5c9(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ConvertUntaggedToJSPrimitiveOp_OpIndex_318_a265e(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ConvertUntaggedToJSPrimitiveOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ConvertUntaggedToJSPrimitiveOp;
        if !Self::EffectsAllowGVN_ConvertUntaggedToJSPrimitiveOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_ConvertUntaggedToJSPrimitiveOp_ConvertUntaggedToJSPrimitiveOp_ref_usize_ptr_36_b1215(
                this,
                op,
                &raw mut hash,
            );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ConvertWordToSmiOrDeoptOp_OpIndex_318_2dec1(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ConvertWordToSmiOrDeoptOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ConvertWordToSmiOrDeoptOp;
        if !Self::EffectsAllowGVN_ConvertWordToSmiOrDeoptOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_ConvertWordToSmiOrDeoptOp_ConvertWordToSmiOrDeoptOp_ref_usize_ptr_361_f0816(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_DeadOp_OpIndex_318_57b76(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<DeadOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const DeadOp;
        if !Self::EffectsAllowGVN_DeadOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_DeadOp_DeadOp_ref_usize_ptr_361_c746e(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_DebugBreakOp_OpIndex_318_8b24b(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<DebugBreakOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const DebugBreakOp;
        if !Self::EffectsAllowGVN_DebugBreakOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_DebugBreakOp_DebugBreakOp_ref_usize_ptr_361_483e6(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_DebugPrintOp_OpIndex_318_cf991(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<DebugPrintOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const DebugPrintOp;
        if !Self::EffectsAllowGVN_DebugPrintOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_DebugPrintOp_DebugPrintOp_ref_usize_ptr_361_894ca(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_DeoptimizeIfOp_OpIndex_318_42f74(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<DeoptimizeIfOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const DeoptimizeIfOp;
        if !Self::EffectsAllowGVN_DeoptimizeIfOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_DeoptimizeIfOp_DeoptimizeIfOp_ref_usize_ptr_361_3b071(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_DoubleArrayMinMaxOp_OpIndex_318_3c980(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<DoubleArrayMinMaxOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const DoubleArrayMinMaxOp;
        if !Self::EffectsAllowGVN_DoubleArrayMinMaxOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_DoubleArrayMinMaxOp_DoubleArrayMinMaxOp_ref_usize_ptr_361_f2942(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_EnsureWritableFastElementsOp_OpIndex_318_1c5cf(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<EnsureWritableFastElementsOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const EnsureWritableFastElementsOp;
        if !Self::EffectsAllowGVN_EnsureWritableFastElementsOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_EnsureWritableFastElementsOp_EnsureWritableFastElementsOp_ref_usize_ptr_361_78d21(
                this,
                op,
                &raw mut hash,
            );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ExternConvertAnyOp_OpIndex_318_4f6ba(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ExternConvertAnyOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ExternConvertAnyOp;
        if !Self::EffectsAllowGVN_ExternConvertAnyOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_ExternConvertAnyOp_ExternConvertAnyOp_ref_usize_ptr_361_b0a93(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_FindOrderedHashEntryOp_OpIndex_318_053d8(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<FindOrderedHashEntryOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const FindOrderedHashEntryOp;
        if !Self::EffectsAllowGVN_FindOrderedHashEntryOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_FindOrderedHashEntryOp_FindOrderedHashEntryOp_ref_usize_ptr_361_06145(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Float64SameValueOp_OpIndex_318_c7dc7(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Float64SameValueOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Float64SameValueOp;
        if !Self::EffectsAllowGVN_Float64SameValueOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_Float64SameValueOp_Float64SameValueOp_ref_usize_ptr_361_1bb55(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_FloatBinopOp_OpIndex_318_a345a(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<FloatBinopOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const FloatBinopOp;
        if !Self::EffectsAllowGVN_FloatBinopOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_FloatBinopOp_FloatBinopOp_ref_usize_ptr_361_5c091(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_FloatIsOp_OpIndex_318_43eb6(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<FloatIsOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const FloatIsOp;
        if !Self::EffectsAllowGVN_FloatIsOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_FloatIsOp_FloatIsOp_ref_usize_ptr_361_90b3a(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_FloatUnaryOp_OpIndex_318_568b2(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<FloatUnaryOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const FloatUnaryOp;
        if !Self::EffectsAllowGVN_FloatUnaryOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_FloatUnaryOp_FloatUnaryOp_ref_usize_ptr_361_08833(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_FrameConstantOp_OpIndex_318_00045(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<FrameConstantOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const FrameConstantOp;
        if !Self::EffectsAllowGVN_FrameConstantOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_FrameConstantOp_FrameConstantOp_ref_usize_ptr_361_e066c(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_FrameStateOp_OpIndex_318_49bb1(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<FrameStateOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const FrameStateOp;
        if !Self::EffectsAllowGVN_FrameStateOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_FrameStateOp_FrameStateOp_ref_usize_ptr_361_98f59(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_2881(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<GetContinuationPreservedEmbedderDataOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const GetContinuationPreservedEmbedderDataOp;
        if !Self::EffectsAllowGVN_GetContinuationPreservedEmbedderDataOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::Find_72b6(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_GlobalGetOp_OpIndex_318_a7464(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<GlobalGetOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const GlobalGetOp;
        if !Self::EffectsAllowGVN_GlobalGetOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_GlobalGetOp_GlobalGetOp_ref_usize_ptr_361_94d4f(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_GlobalSetOp_OpIndex_318_e4d42(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<GlobalSetOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const GlobalSetOp;
        if !Self::EffectsAllowGVN_GlobalSetOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_GlobalSetOp_GlobalSetOp_ref_usize_ptr_361_6d63e(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_IsNullOp_OpIndex_318_fa7a1(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<IsNullOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const IsNullOp;
        if !Self::EffectsAllowGVN_IsNullOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_IsNullOp_IsNullOp_ref_usize_ptr_361_88149(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_IsRootConstantOp_OpIndex_318_7fc81(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<IsRootConstantOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const IsRootConstantOp;
        if !Self::EffectsAllowGVN_IsRootConstantOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_IsRootConstantOp_IsRootConstantOp_ref_usize_ptr_361_d4eb0(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_JSStackCheckOp_OpIndex_318_23116(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<JSStackCheckOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const JSStackCheckOp;
        if !Self::EffectsAllowGVN_JSStackCheckOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_JSStackCheckOp_JSStackCheckOp_ref_usize_ptr_361_8c428(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_LoadDataViewElementOp_OpIndex_318_9b52d(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<LoadDataViewElementOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const LoadDataViewElementOp;
        if !Self::EffectsAllowGVN_LoadDataViewElementOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_LoadDataViewElementOp_LoadDataViewElementOp_ref_usize_ptr_361_a2f10(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_LoadExternalPointerOp_OpIndex_318_758dc(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<LoadExternalPointerOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const LoadExternalPointerOp;
        if !Self::EffectsAllowGVN_LoadExternalPointerOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_LoadExternalPointerOp_LoadExternalPointerOp_ref_usize_ptr_361_9fadf(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_LoadFieldByIndexOp_OpIndex_318_93035(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<LoadFieldByIndexOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const LoadFieldByIndexOp;
        if !Self::EffectsAllowGVN_LoadFieldByIndexOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_LoadFieldByIndexOp_LoadFieldByIndexOp_ref_usize_ptr_361_dabe2(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_LoadMessageOp_OpIndex_318_81c4a(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<LoadMessageOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const LoadMessageOp;
        if !Self::EffectsAllowGVN_LoadMessageOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_LoadMessageOp_LoadMessageOp_ref_usize_ptr_361_d9e3c(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_LoadOp_OpIndex_318_3f165(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<LoadOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const LoadOp;
        if !Self::EffectsAllowGVN_LoadOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_LoadOp_LoadOp_ref_usize_ptr_361_1c141(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_LoadRootRegisterOp_OpIndex_318_1d3ce(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<LoadRootRegisterOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const LoadRootRegisterOp;
        if !Self::EffectsAllowGVN_LoadRootRegisterOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_LoadRootRegisterOp_LoadRootRegisterOp_ref_usize_ptr_361_22c9d(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_LoadStackArgumentOp_OpIndex_318_12434(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<LoadStackArgumentOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const LoadStackArgumentOp;
        if !Self::EffectsAllowGVN_LoadStackArgumentOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_LoadStackArgumentOp_LoadStackArgumentOp_ref_usize_ptr_361_1821e(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_LoadStackPointerOp_OpIndex_318_98873(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<LoadStackPointerOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const LoadStackPointerOp;
        if !Self::EffectsAllowGVN_LoadStackPointerOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_LoadStackPointerOp_LoadStackPointerOp_ref_usize_ptr_361_0da4f(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_LoadTrustedPointerOp_OpIndex_318_961b8(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<LoadTrustedPointerOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const LoadTrustedPointerOp;
        if !Self::EffectsAllowGVN_LoadTrustedPointerOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_LoadTrustedPointerOp_LoadTrustedPointerOp_ref_usize_ptr_361_ca2d4(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_LoadTypedElementOp_OpIndex_318_2b332(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<LoadTypedElementOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const LoadTypedElementOp;
        if !Self::EffectsAllowGVN_LoadTypedElementOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_LoadTypedElementOp_LoadTypedElementOp_ref_usize_ptr_361_82421(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_MajorGCForCompilerTestingOp_OpIndex_318_253bd(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<MajorGCForCompilerTestingOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const MajorGCForCompilerTestingOp;
        if !Self::EffectsAllowGVN_MajorGCForCompilerTestingOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_MajorGCForCompilerTestingOp_MajorGCForCompilerTestingOp_ref_usize_ptr_361_345eb(
                this,
                op,
                &raw mut hash,
            );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_MakeTupleOp_OpIndex_318_aee57(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<MakeTupleOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const MakeTupleOp;
        if !Self::EffectsAllowGVN_MakeTupleOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_MakeTupleOp_MakeTupleOp_ref_usize_ptr_361_c1171(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_MaybeGrowFastElementsOp_OpIndex_318_5c33f(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<MaybeGrowFastElementsOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const MaybeGrowFastElementsOp;
        if !Self::EffectsAllowGVN_MaybeGrowFastElementsOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_MaybeGrowFastElementsOp_MaybeGrowFastElementsOp_ref_usize_ptr_361_eb59b(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_MemoryBarrierOp_OpIndex_318_ad308(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<MemoryBarrierOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const MemoryBarrierOp;
        if !Self::EffectsAllowGVN_MemoryBarrierOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_MemoryBarrierOp_MemoryBarrierOp_ref_usize_ptr_361_df580(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_MemoryCopyOp_OpIndex_318_9af66(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<MemoryCopyOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const MemoryCopyOp;
        if !Self::EffectsAllowGVN_MemoryCopyOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_MemoryCopyOp_MemoryCopyOp_ref_usize_ptr_361_dbb5e(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_MemoryFillOp_OpIndex_318_8c4fc(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<MemoryFillOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const MemoryFillOp;
        if !Self::EffectsAllowGVN_MemoryFillOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_MemoryFillOp_MemoryFillOp_ref_usize_ptr_361_72274(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_NewArgumentsElementsOp_OpIndex_318_59d83(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<NewArgumentsElementsOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const NewArgumentsElementsOp;
        if !Self::EffectsAllowGVN_NewArgumentsElementsOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_NewArgumentsElementsOp_NewArgumentsElementsOp_ref_usize_ptr_361_2dd38(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_NewArrayOp_OpIndex_318_7879b(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<NewArrayOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const NewArrayOp;
        if !Self::EffectsAllowGVN_NewArrayOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_NewArrayOp_NewArrayOp_ref_usize_ptr_361_5167d(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_NewConsStringOp_OpIndex_318_e38bf(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<NewConsStringOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const NewConsStringOp;
        if !Self::EffectsAllowGVN_NewConsStringOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_NewConsStringOp_NewConsStringOp_ref_usize_ptr_361_41541(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_NullOp_OpIndex_318_71f16(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<NullOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const NullOp;
        if !Self::EffectsAllowGVN_NullOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_NullOp_NullOp_ref_usize_ptr_361_d3e73(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ObjectIsNumericValueOp_OpIndex_318_3a7cd(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ObjectIsNumericValueOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ObjectIsNumericValueOp;
        if !Self::EffectsAllowGVN_ObjectIsNumericValueOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_ObjectIsNumericValueOp_ObjectIsNumericValueOp_ref_usize_ptr_361_26741(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ObjectIsOp_OpIndex_318_f2f79(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ObjectIsOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ObjectIsOp;
        if !Self::EffectsAllowGVN_ObjectIsOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_ObjectIsOp_ObjectIsOp_ref_usize_ptr_361_c8917(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_OsrValueOp_OpIndex_318_06b10(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<OsrValueOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const OsrValueOp;
        if !Self::EffectsAllowGVN_OsrValueOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_OsrValueOp_OsrValueOp_ref_usize_ptr_361_e041a(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_OverflowCheckedBinopOp_OpIndex_318_49908(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<OverflowCheckedBinopOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const OverflowCheckedBinopOp;
        if !Self::EffectsAllowGVN_OverflowCheckedBinopOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_OverflowCheckedBinopOp_OverflowCheckedBinopOp_ref_usize_ptr_361_0ca1a(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_OverflowCheckedUnaryOp_OpIndex_318_4f80d(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<OverflowCheckedUnaryOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const OverflowCheckedUnaryOp;
        if !Self::EffectsAllowGVN_OverflowCheckedUnaryOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_OverflowCheckedUnaryOp_OverflowCheckedUnaryOp_ref_usize_ptr_361_bc651(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ParameterOp_OpIndex_318_78077(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ParameterOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ParameterOp;
        if !Self::EffectsAllowGVN_ParameterOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_ParameterOp_ParameterOp_ref_usize_ptr_361_1e004(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_PauseOp_OpIndex_318_76f89(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<PauseOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const PauseOp;
        if !Self::EffectsAllowGVN_PauseOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_PauseOp_PauseOp_ref_usize_ptr_361_1cbe5(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_PhiOp_OpIndex_318_04ece(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<PhiOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const PhiOp;
        if !Self::EffectsAllowGVN_PhiOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_PhiOp_PhiOp_ref_usize_ptr_361_3e404(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_PrepareForLoopOp_OpIndex_318_e64d4(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<PrepareForLoopOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const PrepareForLoopOp;
        if !Self::EffectsAllowGVN_PrepareForLoopOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_PrepareForLoopOp_PrepareForLoopOp_ref_usize_ptr_361_806d5(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ProcessWasmArgumentOp_OpIndex_318_06b60(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ProcessWasmArgumentOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ProcessWasmArgumentOp;
        if !Self::EffectsAllowGVN_ProcessWasmArgumentOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_ProcessWasmArgumentOp_ProcessWasmArgumentOp_ref_usize_ptr_361_73f12(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ProjectionOp_OpIndex_318_2fde3(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ProjectionOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ProjectionOp;
        if !Self::EffectsAllowGVN_ProjectionOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_ProjectionOp_ProjectionOp_ref_usize_ptr_361_2375f(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_RetainOp_OpIndex_318_e6d84(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<RetainOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const RetainOp;
        if !Self::EffectsAllowGVN_RetainOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_RetainOp_RetainOp_ref_usize_ptr_361_8abdb(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_RootConstantOp_OpIndex_318_af4e6(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<RootConstantOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const RootConstantOp;
        if !Self::EffectsAllowGVN_RootConstantOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_RootConstantOp_RootConstantOp_ref_usize_ptr_361_115eb(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_RttCanonOp_OpIndex_318_aeb38(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<RttCanonOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const RttCanonOp;
        if !Self::EffectsAllowGVN_RttCanonOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_RttCanonOp_RttCanonOp_ref_usize_ptr_361_47e63(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_RuntimeAbortOp_OpIndex_318_5abfa(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<RuntimeAbortOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const RuntimeAbortOp;
        if !Self::EffectsAllowGVN_RuntimeAbortOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_RuntimeAbortOp_RuntimeAbortOp_ref_usize_ptr_361_752ac(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_SameValueOp_OpIndex_318_f8137(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<SameValueOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const SameValueOp;
        if !Self::EffectsAllowGVN_SameValueOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_SameValueOp_SameValueOp_ref_usize_ptr_361_5b5c8(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_SelectOp_OpIndex_318_83ae5(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<SelectOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const SelectOp;
        if !Self::EffectsAllowGVN_SelectOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_SelectOp_SelectOp_ref_usize_ptr_361_e7a04(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_32bc(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<SetContinuationPreservedEmbedderDataOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const SetContinuationPreservedEmbedderDataOp;
        if !Self::EffectsAllowGVN_SetContinuationPreservedEmbedderDataOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::Find_87e8(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_SetStackPointerOp_OpIndex_318_6ade5(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<SetStackPointerOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const SetStackPointerOp;
        if !Self::EffectsAllowGVN_SetStackPointerOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_SetStackPointerOp_SetStackPointerOp_ref_usize_ptr_361_016ee(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_ShiftOp_OpIndex_318_cb2a2(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<ShiftOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const ShiftOp;
        if !Self::EffectsAllowGVN_ShiftOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_ShiftOp_ShiftOp_ref_usize_ptr_361_412cd(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd128BinopOp_OpIndex_318_34569(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd128BinopOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd128BinopOp;
        if !Self::EffectsAllowGVN_Simd128BinopOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Simd128BinopOp_Simd128BinopOp_ref_usize_ptr_361_4a256(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd128ConstantOp_OpIndex_318_5ed89(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd128ConstantOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd128ConstantOp;
        if !Self::EffectsAllowGVN_Simd128ConstantOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Simd128ConstantOp_Simd128ConstantOp_ref_usize_ptr_361_f31ed(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd128ExtractLaneOp_OpIndex_318_3ef7f(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd128ExtractLaneOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd128ExtractLaneOp;
        if !Self::EffectsAllowGVN_Simd128ExtractLaneOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_Simd128ExtractLaneOp_Simd128ExtractLaneOp_ref_usize_ptr_361_865c2(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd128LaneMemoryOp_OpIndex_318_1fffe(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd128LaneMemoryOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd128LaneMemoryOp;
        if !Self::EffectsAllowGVN_Simd128LaneMemoryOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_Simd128LaneMemoryOp_Simd128LaneMemoryOp_ref_usize_ptr_361_68d8f(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd128LoadPairDeinterleaveOp_OpIndex_318_21d52(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd128LoadPairDeinterleaveOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd128LoadPairDeinterleaveOp;
        if !Self::EffectsAllowGVN_Simd128LoadPairDeinterleaveOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Simd128LoadPairDeinterleaveOp_Simd128LoadPairDeinterleaveOp_ref_usize_ptr_361_05372(
                this,
                op,
                &raw mut hash,
            );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd128LoadTransformOp_OpIndex_318_530a3(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd128LoadTransformOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd128LoadTransformOp;
        if !Self::EffectsAllowGVN_Simd128LoadTransformOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_Simd128LoadTransformOp_Simd128LoadTransformOp_ref_usize_ptr_361_9df71(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd128MoveLaneOp_OpIndex_318_6163e(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd128MoveLaneOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd128MoveLaneOp;
        if !Self::EffectsAllowGVN_Simd128MoveLaneOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Simd128MoveLaneOp_Simd128MoveLaneOp_ref_usize_ptr_361_a3efb(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd128ReduceOp_OpIndex_318_b7126(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd128ReduceOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd128ReduceOp;
        if !Self::EffectsAllowGVN_Simd128ReduceOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Simd128ReduceOp_Simd128ReduceOp_ref_usize_ptr_361_a4560(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd128ReplaceLaneOp_OpIndex_318_0ca17(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd128ReplaceLaneOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd128ReplaceLaneOp;
        if !Self::EffectsAllowGVN_Simd128ReplaceLaneOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_Simd128ReplaceLaneOp_Simd128ReplaceLaneOp_ref_usize_ptr_361_f3bd1(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd128ShiftOp_OpIndex_318_d9254(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd128ShiftOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd128ShiftOp;
        if !Self::EffectsAllowGVN_Simd128ShiftOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Simd128ShiftOp_Simd128ShiftOp_ref_usize_ptr_361_d27cf(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd128ShuffleOp_OpIndex_318_cc392(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd128ShuffleOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd128ShuffleOp;
        if !Self::EffectsAllowGVN_Simd128ShuffleOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Simd128ShuffleOp_Simd128ShuffleOp_ref_usize_ptr_361_2515e(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd128SplatOp_OpIndex_318_f3730(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd128SplatOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd128SplatOp;
        if !Self::EffectsAllowGVN_Simd128SplatOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Simd128SplatOp_Simd128SplatOp_ref_usize_ptr_361_d7d07(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd128TernaryOp_OpIndex_318_aa944(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd128TernaryOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd128TernaryOp;
        if !Self::EffectsAllowGVN_Simd128TernaryOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Simd128TernaryOp_Simd128TernaryOp_ref_usize_ptr_361_268bd(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd128TestOp_OpIndex_318_98f13(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd128TestOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd128TestOp;
        if !Self::EffectsAllowGVN_Simd128TestOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_Simd128TestOp_Simd128TestOp_ref_usize_ptr_361_c5dbe(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd128UnaryOp_OpIndex_318_2b882(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd128UnaryOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd128UnaryOp;
        if !Self::EffectsAllowGVN_Simd128UnaryOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Simd128UnaryOp_Simd128UnaryOp_ref_usize_ptr_361_1604d(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd256BinopOp_OpIndex_318_89bb7(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd256BinopOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd256BinopOp;
        if !Self::EffectsAllowGVN_Simd256BinopOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Simd256BinopOp_Simd256BinopOp_ref_usize_ptr_361_62c32(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd256ConstantOp_OpIndex_318_bc49c(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd256ConstantOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd256ConstantOp;
        if !Self::EffectsAllowGVN_Simd256ConstantOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Simd256ConstantOp_Simd256ConstantOp_ref_usize_ptr_361_27c62(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd256Extract128LaneOp_OpIndex_318_a82f9(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd256Extract128LaneOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd256Extract128LaneOp;
        if !Self::EffectsAllowGVN_Simd256Extract128LaneOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_Simd256Extract128LaneOp_Simd256Extract128LaneOp_ref_usize_ptr_361_234c1(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd256LoadTransformOp_OpIndex_318_e0cc1(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd256LoadTransformOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd256LoadTransformOp;
        if !Self::EffectsAllowGVN_Simd256LoadTransformOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_Simd256LoadTransformOp_Simd256LoadTransformOp_ref_usize_ptr_361_8f6d4(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd256ShiftOp_OpIndex_318_7d5c3(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd256ShiftOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd256ShiftOp;
        if !Self::EffectsAllowGVN_Simd256ShiftOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Simd256ShiftOp_Simd256ShiftOp_ref_usize_ptr_361_9678f(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd256ShufdOp_OpIndex_318_4e281(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd256ShufdOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd256ShufdOp;
        if !Self::EffectsAllowGVN_Simd256ShufdOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Simd256ShufdOp_Simd256ShufdOp_ref_usize_ptr_361_1f564(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd256ShufpsOp_OpIndex_318_5c9cf(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd256ShufpsOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd256ShufpsOp;
        if !Self::EffectsAllowGVN_Simd256ShufpsOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Simd256ShufpsOp_Simd256ShufpsOp_ref_usize_ptr_361_e79e7(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd256SplatOp_OpIndex_318_ec08f(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd256SplatOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd256SplatOp;
        if !Self::EffectsAllowGVN_Simd256SplatOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Simd256SplatOp_Simd256SplatOp_ref_usize_ptr_361_9a63b(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd256TernaryOp_OpIndex_318_f921f(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd256TernaryOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd256TernaryOp;
        if !Self::EffectsAllowGVN_Simd256TernaryOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Simd256TernaryOp_Simd256TernaryOp_ref_usize_ptr_361_17e94(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd256UnaryOp_OpIndex_318_599d2(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd256UnaryOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd256UnaryOp;
        if !Self::EffectsAllowGVN_Simd256UnaryOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Simd256UnaryOp_Simd256UnaryOp_ref_usize_ptr_361_68709(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Simd256UnpackOp_OpIndex_318_d77cc(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Simd256UnpackOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Simd256UnpackOp;
        if !Self::EffectsAllowGVN_Simd256UnpackOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Simd256UnpackOp_Simd256UnpackOp_ref_usize_ptr_361_ca686(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_SimdPack128To256Op_OpIndex_318_a3a6a(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<SimdPack128To256Op>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const SimdPack128To256Op;
        if !Self::EffectsAllowGVN_SimdPack128To256Op_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_SimdPack128To256Op_SimdPack128To256Op_ref_usize_ptr_361_1c11c(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_StackPointerGreaterThanOp_OpIndex_318_e6ba9(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<StackPointerGreaterThanOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const StackPointerGreaterThanOp;
        if !Self::EffectsAllowGVN_StackPointerGreaterThanOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_StackPointerGreaterThanOp_StackPointerGreaterThanOp_ref_usize_ptr_361_3bfa1(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_StackSlotOp_OpIndex_318_b8c4a(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<StackSlotOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const StackSlotOp;
        if !Self::EffectsAllowGVN_StackSlotOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_StackSlotOp_StackSlotOp_ref_usize_ptr_361_a3f09(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_StaticAssertOp_OpIndex_318_603dd(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<StaticAssertOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const StaticAssertOp;
        if !Self::EffectsAllowGVN_StaticAssertOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_StaticAssertOp_StaticAssertOp_ref_usize_ptr_361_9045f(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_StoreDataViewElementOp_OpIndex_318_f5380(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<StoreDataViewElementOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const StoreDataViewElementOp;
        if !Self::EffectsAllowGVN_StoreDataViewElementOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_StoreDataViewElementOp_StoreDataViewElementOp_ref_usize_ptr_361_d596d(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_StoreMessageOp_OpIndex_318_8b498(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<StoreMessageOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const StoreMessageOp;
        if !Self::EffectsAllowGVN_StoreMessageOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_StoreMessageOp_StoreMessageOp_ref_usize_ptr_361_d31f2(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_StoreOp_OpIndex_318_1868e(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<StoreOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const StoreOp;
        if !Self::EffectsAllowGVN_StoreOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_StoreOp_StoreOp_ref_usize_ptr_361_13648(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_StoreTypedElementOp_OpIndex_318_55c71(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<StoreTypedElementOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const StoreTypedElementOp;
        if !Self::EffectsAllowGVN_StoreTypedElementOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_StoreTypedElementOp_StoreTypedElementOp_ref_usize_ptr_361_412f7(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_StringAsWtf16Op_OpIndex_318_466d6(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<StringAsWtf16Op>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const StringAsWtf16Op;
        if !Self::EffectsAllowGVN_StringAsWtf16Op_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_StringAsWtf16Op_StringAsWtf16Op_ref_usize_ptr_361_532f5(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_StringAtOp_OpIndex_318_9afcf(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<StringAtOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const StringAtOp;
        if !Self::EffectsAllowGVN_StringAtOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_StringAtOp_StringAtOp_ref_usize_ptr_361_53b4d(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_StringComparisonOp_OpIndex_318_07ec7(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<StringComparisonOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const StringComparisonOp;
        if !Self::EffectsAllowGVN_StringComparisonOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_StringComparisonOp_StringComparisonOp_ref_usize_ptr_361_39e2f(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_StringConcatOp_OpIndex_318_f6ff2(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<StringConcatOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const StringConcatOp;
        if !Self::EffectsAllowGVN_StringConcatOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_StringConcatOp_StringConcatOp_ref_usize_ptr_361_9c8df(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_StringFromCodePointAtOp_OpIndex_318_170f0(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<StringFromCodePointAtOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const StringFromCodePointAtOp;
        if !Self::EffectsAllowGVN_StringFromCodePointAtOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_StringFromCodePointAtOp_StringFromCodePointAtOp_ref_usize_ptr_361_5ff36(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_StringIndexOfOp_OpIndex_318_ae914(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<StringIndexOfOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const StringIndexOfOp;
        if !Self::EffectsAllowGVN_StringIndexOfOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_StringIndexOfOp_StringIndexOfOp_ref_usize_ptr_361_a6364(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_StringLengthOp_OpIndex_318_c190a(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<StringLengthOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const StringLengthOp;
        if !Self::EffectsAllowGVN_StringLengthOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_StringLengthOp_StringLengthOp_ref_usize_ptr_361_e07bb(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_StringOrOddballStrictEqualOp_OpIndex_318_3dbe5(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<StringOrOddballStrictEqualOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const StringOrOddballStrictEqualOp;
        if !Self::EffectsAllowGVN_StringOrOddballStrictEqualOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_StringOrOddballStrictEqualOp_StringOrOddballStrictEqualOp_ref_usize_ptr_361_89a66(
                this,
                op,
                &raw mut hash,
            );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_StringSliceOp_OpIndex_318_aff92(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<StringSliceOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const StringSliceOp;
        if !Self::EffectsAllowGVN_StringSliceOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_StringSliceOp_StringSliceOp_ref_usize_ptr_361_e87f3(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_StringSubstringOp_OpIndex_318_1beaf(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<StringSubstringOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const StringSubstringOp;
        if !Self::EffectsAllowGVN_StringSubstringOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_StringSubstringOp_StringSubstringOp_ref_usize_ptr_361_9ff26(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_StructAtomicRMWOp_OpIndex_318_974bb(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<StructAtomicRMWOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const StructAtomicRMWOp;
        if !Self::EffectsAllowGVN_StructAtomicRMWOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_StructAtomicRMWOp_StructAtomicRMWOp_ref_usize_ptr_361_83634(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_StructGetOp_OpIndex_318_077ca(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<StructGetOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const StructGetOp;
        if !Self::EffectsAllowGVN_StructGetOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_StructGetOp_StructGetOp_ref_usize_ptr_361_75862(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_StructSetOp_OpIndex_318_05b5b(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<StructSetOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const StructSetOp;
        if !Self::EffectsAllowGVN_StructSetOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_StructSetOp_StructSetOp_ref_usize_ptr_361_8b631(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_TaggedBitcastOp_OpIndex_318_be849(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<TaggedBitcastOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const TaggedBitcastOp;
        if !Self::EffectsAllowGVN_TaggedBitcastOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_TaggedBitcastOp_TaggedBitcastOp_ref_usize_ptr_361_cac70(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_TransitionAndStoreArrayElementOp_OpIndex_318_91406(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<TransitionAndStoreArrayElementOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const TransitionAndStoreArrayElementOp;
        if !Self::EffectsAllowGVN_TransitionAndStoreArrayElementOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_TransitionAndStoreArrayElementOp_TransitionAndStoreArrayElementOp_ref_usize_ptr__6f2ff(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_TransitionElementsKindOp_OpIndex_318_9c32e(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<TransitionElementsKindOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const TransitionElementsKindOp;
        if !Self::EffectsAllowGVN_TransitionElementsKindOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_TransitionElementsKindOp_TransitionElementsKindOp_ref_usize_ptr_361_d9183(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_286d(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<TransitionElementsKindOrCheckMapOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const TransitionElementsKindOrCheckMapOp;
        if !Self::EffectsAllowGVN_TransitionElementsKindOrCheckMapOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::Find_4a27(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_TrapIfOp_OpIndex_318_ad666(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<TrapIfOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const TrapIfOp;
        if !Self::EffectsAllowGVN_TrapIfOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_TrapIfOp_TrapIfOp_ref_usize_ptr_361_3a508(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_TruncateJSPrimitiveToUntaggedOp_OpIndex_318_5996d(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<TruncateJSPrimitiveToUntaggedOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const TruncateJSPrimitiveToUntaggedOp;
        if !Self::EffectsAllowGVN_TruncateJSPrimitiveToUntaggedOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_TruncateJSPrimitiveToUntaggedOp_TruncateJSPrimitiveToUntaggedOp_ref_usize_ptr_3_61cc6(
                this,
                op,
                &raw mut hash,
            );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_c1f7(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<TruncateJSPrimitiveToWord32OrDeoptOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const TruncateJSPrimitiveToWord32OrDeoptOp;
        if !Self::EffectsAllowGVN_TruncateJSPrimitiveToWord32OrDeoptOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::Find_df09(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_TryChangeOp_OpIndex_318_649b0(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<TryChangeOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const TryChangeOp;
        if !Self::EffectsAllowGVN_TryChangeOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_TryChangeOp_TryChangeOp_ref_usize_ptr_361_aff01(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_TypedArrayLengthOp_OpIndex_318_003f6(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<TypedArrayLengthOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const TypedArrayLengthOp;
        if !Self::EffectsAllowGVN_TypedArrayLengthOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_TypedArrayLengthOp_TypedArrayLengthOp_ref_usize_ptr_361_07b9e(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_WasmAllocateArrayOp_OpIndex_318_3fb81(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<WasmAllocateArrayOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const WasmAllocateArrayOp;
        if !Self::EffectsAllowGVN_WasmAllocateArrayOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_WasmAllocateArrayOp_WasmAllocateArrayOp_ref_usize_ptr_361_fd3af(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_WasmAllocateStructOp_OpIndex_318_57eac(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<WasmAllocateStructOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const WasmAllocateStructOp;
        if !Self::EffectsAllowGVN_WasmAllocateStructOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_WasmAllocateStructOp_WasmAllocateStructOp_ref_usize_ptr_361_2430b(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_WasmFXArgBufferOp_OpIndex_318_faf30(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<WasmFXArgBufferOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const WasmFXArgBufferOp;
        if !Self::EffectsAllowGVN_WasmFXArgBufferOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_WasmFXArgBufferOp_WasmFXArgBufferOp_ref_usize_ptr_361_3fd85(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_WasmIncCoverageCounterOp_OpIndex_318_413a1(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<WasmIncCoverageCounterOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const WasmIncCoverageCounterOp;
        if !Self::EffectsAllowGVN_WasmIncCoverageCounterOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_WasmIncCoverageCounterOp_WasmIncCoverageCounterOp_ref_usize_ptr_361_df225(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_WasmRefFuncOp_OpIndex_318_aad96(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<WasmRefFuncOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const WasmRefFuncOp;
        if !Self::EffectsAllowGVN_WasmRefFuncOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_WasmRefFuncOp_WasmRefFuncOp_ref_usize_ptr_361_52d2f(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_WasmStackCheckOp_OpIndex_318_89adc(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<WasmStackCheckOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const WasmStackCheckOp;
        if !Self::EffectsAllowGVN_WasmStackCheckOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_WasmStackCheckOp_WasmStackCheckOp_ref_usize_ptr_361_7038c(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_WasmTypeAnnotationOp_OpIndex_318_4d182(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<WasmTypeAnnotationOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const WasmTypeAnnotationOp;
        if !Self::EffectsAllowGVN_WasmTypeAnnotationOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_WasmTypeAnnotationOp_WasmTypeAnnotationOp_ref_usize_ptr_361_77642(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_WasmTypeCastOp_OpIndex_318_7649d(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<WasmTypeCastOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const WasmTypeCastOp;
        if !Self::EffectsAllowGVN_WasmTypeCastOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_WasmTypeCastOp_WasmTypeCastOp_ref_usize_ptr_361_eb481(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_WasmTypeCheckOp_OpIndex_318_5525a(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<WasmTypeCheckOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const WasmTypeCheckOp;
        if !Self::EffectsAllowGVN_WasmTypeCheckOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_WasmTypeCheckOp_WasmTypeCheckOp_ref_usize_ptr_361_522d5(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_WeakCollectionGetOp_OpIndex_318_67a48(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<WeakCollectionGetOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const WeakCollectionGetOp;
        if !Self::EffectsAllowGVN_WeakCollectionGetOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_WeakCollectionGetOp_WeakCollectionGetOp_ref_usize_ptr_361_e0399(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Word32PairBinopOp_OpIndex_318_92e9f(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Word32PairBinopOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Word32PairBinopOp;
        if !Self::EffectsAllowGVN_Word32PairBinopOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Word32PairBinopOp_Word32PairBinopOp_ref_usize_ptr_361_52cd6(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Word64Add3Op_OpIndex_318_15633(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Word64Add3Op>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Word64Add3Op;
        if !Self::EffectsAllowGVN_Word64Add3Op_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_Word64Add3Op_Word64Add3Op_ref_usize_ptr_361_4884f(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Word64AddSub128BinopOp_OpIndex_318_1b1b5(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Word64AddSub128BinopOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Word64AddSub128BinopOp;
        if !Self::EffectsAllowGVN_Word64AddSub128BinopOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_Word64AddSub128BinopOp_Word64AddSub128BinopOp_ref_usize_ptr_361_1b6b6(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_Word64MulWideOp_OpIndex_318_6adf7(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<Word64MulWideOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const Word64MulWideOp;
        if !Self::EffectsAllowGVN_Word64MulWideOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry =
            Self::turboshaft_Find_Word64MulWideOp_Word64MulWideOp_ref_usize_ptr_361_3a960(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_WordBinopDeoptOnOverflowOp_OpIndex_318_77e01(
        this: *mut Self,
        op_idx: OpIndex,
    ) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<WordBinopDeoptOnOverflowOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const WordBinopDeoptOnOverflowOp;
        if !Self::EffectsAllowGVN_WordBinopDeoptOnOverflowOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_WordBinopDeoptOnOverflowOp_WordBinopDeoptOnOverflowOp_ref_usize_ptr_361_e42c0(
            this,
            op,
            &raw mut hash,
        );
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_WordBinopOp_OpIndex_318_a857b(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<WordBinopOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const WordBinopOp;
        if !Self::EffectsAllowGVN_WordBinopOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_WordBinopOp_WordBinopOp_ref_usize_ptr_361_213b9(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_AddOrFind_WordUnaryOp_OpIndex_318_db7ea(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op = Operation::Cast::<WordUnaryOp>(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            op_idx,
        )) as *const WordUnaryOp;
        if !Self::EffectsAllowGVN_WordUnaryOp_ref(this, op) {
            return op_idx;
        }
        Self::turboshaft_RehashIfNeeded_b1da3(this);
        let mut hash: usize = 0;
        let entry = Self::turboshaft_Find_WordUnaryOp_WordUnaryOp_ref_usize_ptr_361_9043e(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_5dedf(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(this))),
                    hash,
                    depth_neighboring_entry: *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(
                        &raw mut (*this).depths_heads_,
                    ),
                    epoch: (*this).current_epoch_,
                    _of: std::marker::PhantomData,
                },
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase::<GraphEmitter_dc67>::turboshaft_RemoveLast_OpIndex_eb5d5(
                this as *mut ReducerBase<GraphEmitter_dc67>,
                op_idx,
            );
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_AbortCSADcheckOp_AbortCSADcheckOp_ref_usize_ptr_361_09af1(
        this: *mut Self,
        op: *const AbortCSADcheckOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_AbortCSADcheckOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_AbortCSADcheckOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<AbortCSADcheckOp>::turboshaft_opcode_dd0f8 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<AbortCSADcheckOp>::EqualsForGVN_OperationT_AbortCSADcheckOp_ref(
                        &raw const (*Operation::Cast_const::<AbortCSADcheckOp>(entry_op)).base.base,
                        op as *const OperationT<AbortCSADcheckOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_AllocateOp_AllocateOp_ref_usize_ptr_361_46670(
        this: *mut Self,
        op: *const AllocateOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_AllocateOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_AllocateOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<AllocateOp>::turboshaft_opcode_34417 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<AllocateOp>::EqualsForGVN_OperationT_AllocateOp_ref(
                        &raw const (*Operation::Cast_const::<AllocateOp>(entry_op)).base.base,
                        op as *const OperationT<AllocateOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_AnyConvertExternOp_AnyConvertExternOp_ref_usize_ptr_361_80b18(
        this: *mut Self,
        op: *const AnyConvertExternOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_AnyConvertExternOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_AnyConvertExternOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<AnyConvertExternOp>::turboshaft_opcode_96102 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<AnyConvertExternOp>::EqualsForGVN_OperationT_AnyConvertExternOp_ref(
                        &raw const (*Operation::Cast_const::<AnyConvertExternOp>(entry_op)).base.base,
                        op as *const OperationT<AnyConvertExternOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ArgumentsLengthOp_ArgumentsLengthOp_ref_usize_ptr_361_b454c(
        this: *mut Self,
        op: *const ArgumentsLengthOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ArgumentsLengthOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ArgumentsLengthOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<ArgumentsLengthOp>::turboshaft_opcode_78ee3 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<ArgumentsLengthOp>::EqualsForGVN_OperationT_ArgumentsLengthOp_ref(
                        &raw const (*Operation::Cast_const::<ArgumentsLengthOp>(entry_op)).base.base,
                        op as *const OperationT<ArgumentsLengthOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ArrayAtomicRMWOp_ArrayAtomicRMWOp_ref_usize_ptr_361_9a119(
        this: *mut Self,
        op: *const ArrayAtomicRMWOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ArrayAtomicRMWOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ArrayAtomicRMWOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<ArrayAtomicRMWOp>::turboshaft_opcode_6f847 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<ArrayAtomicRMWOp>::EqualsForGVN_OperationT_ArrayAtomicRMWOp_ref(
                        Operation::Cast_const::<ArrayAtomicRMWOp>(entry_op) as *const OperationT<ArrayAtomicRMWOp>,
                        op as *const OperationT<ArrayAtomicRMWOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ArrayGetOp_ArrayGetOp_ref_usize_ptr_361_fd099(
        this: *mut Self,
        op: *const ArrayGetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ArrayGetOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ArrayGetOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ArrayGetOp>::turboshaft_opcode_83b63 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<ArrayGetOp>::EqualsForGVN_OperationT_ArrayGetOp_ref(
                        &raw const (*Operation::Cast_const::<ArrayGetOp>(entry_op)).base.base,
                        op as *const OperationT<ArrayGetOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ArrayLengthOp_ArrayLengthOp_ref_usize_ptr_361_b6707(
        this: *mut Self,
        op: *const ArrayLengthOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ArrayLengthOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ArrayLengthOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ArrayLengthOp>::turboshaft_opcode_b2b85 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<ArrayLengthOp>::EqualsForGVN_OperationT_ArrayLengthOp_ref(
                        Operation::Cast_const::<ArrayLengthOp>(entry_op) as *const OperationT<ArrayLengthOp>,
                        op as *const OperationT<ArrayLengthOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ArraySetOp_ArraySetOp_ref_usize_ptr_361_be203(
        this: *mut Self,
        op: *const ArraySetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ArraySetOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ArraySetOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ArraySetOp>::turboshaft_opcode_5decc }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<ArraySetOp>::EqualsForGVN_OperationT_ArraySetOp_ref(
                        &raw const (*Operation::Cast_const::<ArraySetOp>(entry_op)).base.base,
                        op as *const OperationT<ArraySetOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_AssertNotNullOp_AssertNotNullOp_ref_usize_ptr_361_b920d(
        this: *mut Self,
        op: *const AssertNotNullOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_AssertNotNullOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_AssertNotNullOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<AssertNotNullOp>::turboshaft_opcode_29378 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<AssertNotNullOp>::EqualsForGVN_OperationT_AssertNotNullOp_ref(
                        Operation::Cast_const::<AssertNotNullOp>(entry_op) as *const OperationT<AssertNotNullOp>,
                        op as *const OperationT<AssertNotNullOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_AssumeMapOp_AssumeMapOp_ref_usize_ptr_361_bd003(
        this: *mut Self,
        op: *const AssumeMapOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_AssumeMapOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_AssumeMapOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<AssumeMapOp>::turboshaft_opcode_43bd1 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<AssumeMapOp>::EqualsForGVN_OperationT_AssumeMapOp_ref(
                        &raw const (*Operation::Cast_const::<AssumeMapOp>(entry_op)).base.base,
                        op as *const OperationT<AssumeMapOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_AtomicRMWOp_AtomicRMWOp_ref_usize_ptr_361_083c7(
        this: *mut Self,
        op: *const AtomicRMWOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_AtomicRMWOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_AtomicRMWOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<AtomicRMWOp>::turboshaft_opcode_41155 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<AtomicRMWOp>::EqualsForGVN_OperationT_AtomicRMWOp_ref(
                        Operation::Cast_const::<AtomicRMWOp>(entry_op) as *const OperationT<AtomicRMWOp>,
                        op as *const OperationT<AtomicRMWOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_AtomicWord32PairOp_AtomicWord32PairOp_ref_usize_ptr_361_754bc(
        this: *mut Self,
        op: *const AtomicWord32PairOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_AtomicWord32PairOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_AtomicWord32PairOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<AtomicWord32PairOp>::turboshaft_opcode_3b5c3 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<AtomicWord32PairOp>::EqualsForGVN_OperationT_AtomicWord32PairOp_ref(
                        Operation::Cast_const::<AtomicWord32PairOp>(entry_op) as *const OperationT<AtomicWord32PairOp>,
                        op as *const OperationT<AtomicWord32PairOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_BigIntBinopOp_BigIntBinopOp_ref_usize_ptr_361_618ac(
        this: *mut Self,
        op: *const BigIntBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_BigIntBinopOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_BigIntBinopOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<BigIntBinopOp>::turboshaft_opcode_7969b }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<BigIntBinopOp>::EqualsForGVN_OperationT_BigIntBinopOp_ref(
                        &raw const (*Operation::Cast_const::<BigIntBinopOp>(entry_op)).base.base,
                        op as *const OperationT<BigIntBinopOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_BigIntComparisonOp_BigIntComparisonOp_ref_usize_ptr_361_2ad94(
        this: *mut Self,
        op: *const BigIntComparisonOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_BigIntComparisonOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_BigIntComparisonOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<BigIntComparisonOp>::turboshaft_opcode_8c69f },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<BigIntComparisonOp>::EqualsForGVN_OperationT_BigIntComparisonOp_ref(
                        &raw const (*Operation::Cast_const::<BigIntComparisonOp>(entry_op)).base.base,
                        op as *const OperationT<BigIntComparisonOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_BigIntUnaryOp_BigIntUnaryOp_ref_usize_ptr_361_0dd07(
        this: *mut Self,
        op: *const BigIntUnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_BigIntUnaryOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_BigIntUnaryOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<BigIntUnaryOp>::turboshaft_opcode_6b0a1 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<BigIntUnaryOp>::EqualsForGVN_OperationT_BigIntUnaryOp_ref(
                        &raw const (*Operation::Cast_const::<BigIntUnaryOp>(entry_op)).base.base,
                        op as *const OperationT<BigIntUnaryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_BitcastWord32PairToFloat64Op_BitcastWord32PairToFloat64Op_ref_usize_ptr_361_c2d13(
        this: *mut Self,
        op: *const BitcastWord32PairToFloat64Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_BitcastWord32PairToFloat64Op_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_BitcastWord32PairToFloat64Op_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<BitcastWord32PairToFloat64Op>::turboshaft_opcode_804f5 }>(entry_op) && (!same_block_only || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<Assembler_GraphVisitor_f4d1>(this))))) && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch) && OperationT::<BitcastWord32PairToFloat64Op>::EqualsForGVN_OperationT_BitcastWord32PairToFloat64Op_ref(&raw const (*Operation::Cast_const::<BitcastWord32PairToFloat64Op>(entry_op)).base.base, op as *const OperationT<BitcastWord32PairToFloat64Op>) {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ChangeOp_ChangeOp_ref_usize_ptr_361_9d24b(
        this: *mut Self,
        op: *const ChangeOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ChangeOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ChangeOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ChangeOp>::turboshaft_opcode_5ad2a }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<ChangeOp>::EqualsForGVN_OperationT_ChangeOp_ref(
                        &raw const (*Operation::Cast_const::<ChangeOp>(entry_op)).base.base,
                        op as *const OperationT<ChangeOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ChangeOrDeoptOp_ChangeOrDeoptOp_ref_usize_ptr_361_2ba9d(
        this: *mut Self,
        op: *const ChangeOrDeoptOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ChangeOrDeoptOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ChangeOrDeoptOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ChangeOrDeoptOp>::turboshaft_opcode_28cb3 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<ChangeOrDeoptOp>::EqualsForGVN_OperationT_ChangeOrDeoptOp_ref(
                        &raw const (*Operation::Cast_const::<ChangeOrDeoptOp>(entry_op)).base.base,
                        op as *const OperationT<ChangeOrDeoptOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_CheckEqualsInternalizedStringOp_CheckEqualsInternalizedStringOp_ref_usize_ptr_3_5b66a(
        this: *mut Self,
        op: *const CheckEqualsInternalizedStringOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_CheckEqualsInternalizedStringOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_CheckEqualsInternalizedStringOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<CheckEqualsInternalizedStringOp>::turboshaft_opcode_b488e }>(entry_op) && (!same_block_only || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<Assembler_GraphVisitor_f4d1>(this))))) && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch) && OperationT::<CheckEqualsInternalizedStringOp>::EqualsForGVN_OperationT_CheckEqualsInternalizedStringOp_ref(&raw const (*Operation::Cast_const::<CheckEqualsInternalizedStringOp>(entry_op)).base.base, op as *const OperationT<CheckEqualsInternalizedStringOp>) {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_CheckHomomorphicOp_CheckHomomorphicOp_ref_usize_ptr_361_6cbf5(
        this: *mut Self,
        op: *const CheckHomomorphicOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_CheckHomomorphicOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_CheckHomomorphicOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<CheckHomomorphicOp>::turboshaft_opcode_1d06b },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<CheckHomomorphicOp>::EqualsForGVN_OperationT_CheckHomomorphicOp_ref(
                        &raw const (*Operation::Cast_const::<CheckHomomorphicOp>(entry_op)).base.base,
                        op as *const OperationT<CheckHomomorphicOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_CheckMaglevTypeOp_CheckMaglevTypeOp_ref_usize_ptr_361_bd313(
        this: *mut Self,
        op: *const CheckMaglevTypeOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_CheckMaglevTypeOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_CheckMaglevTypeOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<CheckMaglevTypeOp>::turboshaft_opcode_683e6 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<CheckMaglevTypeOp>::EqualsForGVN_OperationT_CheckMaglevTypeOp_ref(
                        &raw const (*Operation::Cast_const::<CheckMaglevTypeOp>(entry_op)).base.base,
                        op as *const OperationT<CheckMaglevTypeOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_CheckMapsOp_CheckMapsOp_ref_usize_ptr_361_53d58(
        this: *mut Self,
        op: *const CheckMapsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_CheckMapsOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_CheckMapsOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<CheckMapsOp>::turboshaft_opcode_21f9e }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<CheckMapsOp>::EqualsForGVN_OperationT_CheckMapsOp_ref(
                        Operation::Cast_const::<CheckMapsOp>(entry_op) as *const OperationT<CheckMapsOp>,
                        op as *const OperationT<CheckMapsOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_CheckTurboshaftTypeOfOp_CheckTurboshaftTypeOfOp_ref_usize_ptr_361_ea3e6(
        this: *mut Self,
        op: *const CheckTurboshaftTypeOfOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_CheckTurboshaftTypeOfOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_CheckTurboshaftTypeOfOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<CheckTurboshaftTypeOfOp>::turboshaft_opcode_22ddb },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<CheckTurboshaftTypeOfOp>::EqualsForGVN_OperationT_CheckTurboshaftTypeOfOp_ref(
                        &raw const (*Operation::Cast_const::<CheckTurboshaftTypeOfOp>(entry_op)).base.base,
                        op as *const OperationT<CheckTurboshaftTypeOfOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_CheckedClosureOp_CheckedClosureOp_ref_usize_ptr_361_900ca(
        this: *mut Self,
        op: *const CheckedClosureOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_CheckedClosureOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_CheckedClosureOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<CheckedClosureOp>::turboshaft_opcode_08985 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<CheckedClosureOp>::EqualsForGVN_OperationT_CheckedClosureOp_ref(
                        &raw const (*Operation::Cast_const::<CheckedClosureOp>(entry_op)).base.base,
                        op as *const OperationT<CheckedClosureOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_CompareMapsOp_CompareMapsOp_ref_usize_ptr_361_0a854(
        this: *mut Self,
        op: *const CompareMapsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_CompareMapsOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_CompareMapsOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<CompareMapsOp>::turboshaft_opcode_31e13 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<CompareMapsOp>::EqualsForGVN_OperationT_CompareMapsOp_ref(
                        Operation::Cast_const::<CompareMapsOp>(entry_op) as *const OperationT<CompareMapsOp>,
                        op as *const OperationT<CompareMapsOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ComparisonOp_ComparisonOp_ref_usize_ptr_361_add84(
        this: *mut Self,
        op: *const ComparisonOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ComparisonOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ComparisonOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ComparisonOp>::turboshaft_opcode_3c93f }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<ComparisonOp>::EqualsForGVN_OperationT_ComparisonOp_ref(
                        &raw const (*Operation::Cast_const::<ComparisonOp>(entry_op)).base.base,
                        op as *const OperationT<ComparisonOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ConstantOp_ConstantOp_ref_usize_ptr_361_fa976(
        this: *mut Self,
        op: *const ConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ConstantOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ConstantOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<ConstantOp>::EqualsForGVN_OperationT_ConstantOp_ref(
                        &raw const (*Operation::Cast_const::<ConstantOp>(entry_op)).base.base,
                        op as *const OperationT<ConstantOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ConvertJSPrimitiveToObjectOp_ConvertJSPrimitiveToObjectOp_ref_usize_ptr_361_4485d(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToObjectOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ConvertJSPrimitiveToObjectOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ConvertJSPrimitiveToObjectOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ConvertJSPrimitiveToObjectOp>::turboshaft_opcode_10ddd }>(entry_op) && (!same_block_only || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<Assembler_GraphVisitor_f4d1>(this))))) && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch) && OperationT::<ConvertJSPrimitiveToObjectOp>::EqualsForGVN_OperationT_ConvertJSPrimitiveToObjectOp_ref(&raw const (*Operation::Cast_const::<ConvertJSPrimitiveToObjectOp>(entry_op)).base.base, op as *const OperationT<ConvertJSPrimitiveToObjectOp>) {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ConvertJSPrimitiveToUntaggedOp_ConvertJSPrimitiveToUntaggedOp_ref_usize_ptr_36_fbb09(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToUntaggedOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ConvertJSPrimitiveToUntaggedOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ConvertJSPrimitiveToUntaggedOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ConvertJSPrimitiveToUntaggedOp>::turboshaft_opcode_f85d6 }>(entry_op) && (!same_block_only || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<Assembler_GraphVisitor_f4d1>(this))))) && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch) && OperationT::<ConvertJSPrimitiveToUntaggedOp>::EqualsForGVN_OperationT_ConvertJSPrimitiveToUntaggedOp_ref(&raw const (*Operation::Cast_const::<ConvertJSPrimitiveToUntaggedOp>(entry_op)).base.base, op as *const OperationT<ConvertJSPrimitiveToUntaggedOp>) {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_b9b1(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ConvertJSPrimitiveToUntaggedOrDeoptOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ConvertJSPrimitiveToUntaggedOrDeoptOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<ConvertJSPrimitiveToUntaggedOrDeoptOp>::turboshaft_opcode_fd154 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<ConvertJSPrimitiveToUntaggedOrDeoptOp>::EqualsForGVN(
                        &raw const (*Operation::Cast_const::<ConvertJSPrimitiveToUntaggedOrDeoptOp>(entry_op))
                            .base
                            .base,
                        op as *const OperationT<ConvertJSPrimitiveToUntaggedOrDeoptOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ConvertOp_ConvertOp_ref_usize_ptr_361_1c5c9(
        this: *mut Self,
        op: *const ConvertOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ConvertOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ConvertOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ConvertOp>::turboshaft_opcode_5e72d }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<ConvertOp>::EqualsForGVN_OperationT_ConvertOp_ref(
                        &raw const (*Operation::Cast_const::<ConvertOp>(entry_op)).base.base,
                        op as *const OperationT<ConvertOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ConvertUntaggedToJSPrimitiveOp_ConvertUntaggedToJSPrimitiveOp_ref_usize_ptr_36_b1215(
        this: *mut Self,
        op: *const ConvertUntaggedToJSPrimitiveOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ConvertUntaggedToJSPrimitiveOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ConvertUntaggedToJSPrimitiveOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ConvertUntaggedToJSPrimitiveOp>::turboshaft_opcode_dda99 }>(entry_op) && (!same_block_only || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<Assembler_GraphVisitor_f4d1>(this))))) && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch) && OperationT::<ConvertUntaggedToJSPrimitiveOp>::EqualsForGVN_OperationT_ConvertUntaggedToJSPrimitiveOp_ref(&raw const (*Operation::Cast_const::<ConvertUntaggedToJSPrimitiveOp>(entry_op)).base.base, op as *const OperationT<ConvertUntaggedToJSPrimitiveOp>) {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ConvertWordToSmiOrDeoptOp_ConvertWordToSmiOrDeoptOp_ref_usize_ptr_361_f0816(
        this: *mut Self,
        op: *const ConvertWordToSmiOrDeoptOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ConvertWordToSmiOrDeoptOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ConvertWordToSmiOrDeoptOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<ConvertWordToSmiOrDeoptOp>::turboshaft_opcode_ffcd2 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<ConvertWordToSmiOrDeoptOp>::EqualsForGVN_OperationT_ConvertWordToSmiOrDeoptOp_ref(
                        &raw const (*Operation::Cast_const::<ConvertWordToSmiOrDeoptOp>(entry_op)).base.base,
                        op as *const OperationT<ConvertWordToSmiOrDeoptOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_DeadOp_DeadOp_ref_usize_ptr_361_c746e(
        this: *mut Self,
        op: *const DeadOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_DeadOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<DeadOp>::turboshaft_opcode_72616 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<DeadOp>::EqualsForGVN_OperationT_DeadOp_ref(
                        &raw const (*Operation::Cast_const::<DeadOp>(entry_op)).base.base,
                        op as *const OperationT<DeadOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_DebugBreakOp_DebugBreakOp_ref_usize_ptr_361_483e6(
        this: *mut Self,
        op: *const DebugBreakOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_DebugBreakOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_DebugBreakOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<DebugBreakOp>::turboshaft_opcode_a6b98 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<DebugBreakOp>::EqualsForGVN_OperationT_DebugBreakOp_ref(
                        &raw const (*Operation::Cast_const::<DebugBreakOp>(entry_op)).base.base,
                        op as *const OperationT<DebugBreakOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_DebugPrintOp_DebugPrintOp_ref_usize_ptr_361_894ca(
        this: *mut Self,
        op: *const DebugPrintOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_DebugPrintOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_DebugPrintOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<DebugPrintOp>::turboshaft_opcode_b78b9 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<DebugPrintOp>::EqualsForGVN_OperationT_DebugPrintOp_ref(
                        Operation::Cast_const::<DebugPrintOp>(entry_op) as *const OperationT<DebugPrintOp>,
                        op as *const OperationT<DebugPrintOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_DeoptimizeIfOp_DeoptimizeIfOp_ref_usize_ptr_361_3b071(
        this: *mut Self,
        op: *const DeoptimizeIfOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_DeoptimizeIfOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_DeoptimizeIfOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<DeoptimizeIfOp>::turboshaft_opcode_2ee64 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && DeoptimizeIfOp::EqualsForGVN(Operation::Cast_const::<DeoptimizeIfOp>(entry_op), op)
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_DoubleArrayMinMaxOp_DoubleArrayMinMaxOp_ref_usize_ptr_361_f2942(
        this: *mut Self,
        op: *const DoubleArrayMinMaxOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_DoubleArrayMinMaxOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_DoubleArrayMinMaxOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<DoubleArrayMinMaxOp>::turboshaft_opcode_679dc },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<DoubleArrayMinMaxOp>::EqualsForGVN_OperationT_DoubleArrayMinMaxOp_ref(
                        &raw const (*Operation::Cast_const::<DoubleArrayMinMaxOp>(entry_op)).base.base,
                        op as *const OperationT<DoubleArrayMinMaxOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_EnsureWritableFastElementsOp_EnsureWritableFastElementsOp_ref_usize_ptr_361_78d21(
        this: *mut Self,
        op: *const EnsureWritableFastElementsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_EnsureWritableFastElementsOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_EnsureWritableFastElementsOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<EnsureWritableFastElementsOp>::turboshaft_opcode_0d3ce }>(entry_op) && (!same_block_only || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<Assembler_GraphVisitor_f4d1>(this))))) && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch) && OperationT::<EnsureWritableFastElementsOp>::EqualsForGVN_OperationT_EnsureWritableFastElementsOp_ref(&raw const (*Operation::Cast_const::<EnsureWritableFastElementsOp>(entry_op)).base.base, op as *const OperationT<EnsureWritableFastElementsOp>) {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ExternConvertAnyOp_ExternConvertAnyOp_ref_usize_ptr_361_b0a93(
        this: *mut Self,
        op: *const ExternConvertAnyOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ExternConvertAnyOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ExternConvertAnyOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<ExternConvertAnyOp>::turboshaft_opcode_13ab8 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<ExternConvertAnyOp>::EqualsForGVN_OperationT_ExternConvertAnyOp_ref(
                        &raw const (*Operation::Cast_const::<ExternConvertAnyOp>(entry_op)).base.base,
                        op as *const OperationT<ExternConvertAnyOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_FindOrderedHashEntryOp_FindOrderedHashEntryOp_ref_usize_ptr_361_06145(
        this: *mut Self,
        op: *const FindOrderedHashEntryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_FindOrderedHashEntryOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_FindOrderedHashEntryOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<FindOrderedHashEntryOp>::turboshaft_opcode_f4a8c },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<FindOrderedHashEntryOp>::EqualsForGVN_OperationT_FindOrderedHashEntryOp_ref(
                        &raw const (*Operation::Cast_const::<FindOrderedHashEntryOp>(entry_op)).base.base,
                        op as *const OperationT<FindOrderedHashEntryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Float64SameValueOp_Float64SameValueOp_ref_usize_ptr_361_1bb55(
        this: *mut Self,
        op: *const Float64SameValueOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Float64SameValueOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Float64SameValueOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<Float64SameValueOp>::turboshaft_opcode_47408 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Float64SameValueOp>::EqualsForGVN_OperationT_Float64SameValueOp_ref(
                        &raw const (*Operation::Cast_const::<Float64SameValueOp>(entry_op)).base.base,
                        op as *const OperationT<Float64SameValueOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_FloatBinopOp_FloatBinopOp_ref_usize_ptr_361_5c091(
        this: *mut Self,
        op: *const FloatBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_FloatBinopOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_FloatBinopOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FloatBinopOp>::turboshaft_opcode_573f2 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<FloatBinopOp>::EqualsForGVN_OperationT_FloatBinopOp_ref(
                        &raw const (*Operation::Cast_const::<FloatBinopOp>(entry_op)).base.base,
                        op as *const OperationT<FloatBinopOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_FloatIsOp_FloatIsOp_ref_usize_ptr_361_90b3a(
        this: *mut Self,
        op: *const FloatIsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_FloatIsOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_FloatIsOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FloatIsOp>::turboshaft_opcode_d518b }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<FloatIsOp>::EqualsForGVN_OperationT_FloatIsOp_ref(
                        &raw const (*Operation::Cast_const::<FloatIsOp>(entry_op)).base.base,
                        op as *const OperationT<FloatIsOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_FloatUnaryOp_FloatUnaryOp_ref_usize_ptr_361_08833(
        this: *mut Self,
        op: *const FloatUnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_FloatUnaryOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_FloatUnaryOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FloatUnaryOp>::turboshaft_opcode_fd8f8 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<FloatUnaryOp>::EqualsForGVN_OperationT_FloatUnaryOp_ref(
                        &raw const (*Operation::Cast_const::<FloatUnaryOp>(entry_op)).base.base,
                        op as *const OperationT<FloatUnaryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_FrameConstantOp_FrameConstantOp_ref_usize_ptr_361_e066c(
        this: *mut Self,
        op: *const FrameConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_FrameConstantOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_FrameConstantOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameConstantOp>::turboshaft_opcode_e96f9 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<FrameConstantOp>::EqualsForGVN_OperationT_FrameConstantOp_ref(
                        &raw const (*Operation::Cast_const::<FrameConstantOp>(entry_op)).base.base,
                        op as *const OperationT<FrameConstantOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_FrameStateOp_FrameStateOp_ref_usize_ptr_361_98f59(
        this: *mut Self,
        op: *const FrameStateOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_FrameStateOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_FrameStateOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<FrameStateOp>::EqualsForGVN_OperationT_FrameStateOp_ref(
                        Operation::Cast_const::<FrameStateOp>(entry_op) as *const OperationT<FrameStateOp>,
                        op as *const OperationT<FrameStateOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_72b6(
        this: *mut Self,
        op: *const GetContinuationPreservedEmbedderDataOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_GetContinuationPreservedEmbedderDataOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_GetContinuationPreservedEmbedderDataOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<GetContinuationPreservedEmbedderDataOp>::turboshaft_opcode_47a7f },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<GetContinuationPreservedEmbedderDataOp>::EqualsForGVN_OperationT_b460_ref(
                        &raw const (*Operation::Cast_const::<GetContinuationPreservedEmbedderDataOp>(entry_op))
                            .base
                            .base,
                        op as *const OperationT<GetContinuationPreservedEmbedderDataOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_GlobalGetOp_GlobalGetOp_ref_usize_ptr_361_94d4f(
        this: *mut Self,
        op: *const GlobalGetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_GlobalGetOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_GlobalGetOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<GlobalGetOp>::turboshaft_opcode_25143 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<GlobalGetOp>::EqualsForGVN_OperationT_GlobalGetOp_ref(
                        &raw const (*Operation::Cast_const::<GlobalGetOp>(entry_op)).base.base,
                        op as *const OperationT<GlobalGetOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_GlobalSetOp_GlobalSetOp_ref_usize_ptr_361_6d63e(
        this: *mut Self,
        op: *const GlobalSetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_GlobalSetOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_GlobalSetOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<GlobalSetOp>::turboshaft_opcode_5ba32 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<GlobalSetOp>::EqualsForGVN_OperationT_GlobalSetOp_ref(
                        &raw const (*Operation::Cast_const::<GlobalSetOp>(entry_op)).base.base,
                        op as *const OperationT<GlobalSetOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_IsNullOp_IsNullOp_ref_usize_ptr_361_88149(
        this: *mut Self,
        op: *const IsNullOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_IsNullOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_IsNullOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<IsNullOp>::turboshaft_opcode_01788 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<IsNullOp>::EqualsForGVN_OperationT_IsNullOp_ref(
                        &raw const (*Operation::Cast_const::<IsNullOp>(entry_op)).base.base,
                        op as *const OperationT<IsNullOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_IsRootConstantOp_IsRootConstantOp_ref_usize_ptr_361_d4eb0(
        this: *mut Self,
        op: *const IsRootConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_IsRootConstantOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_IsRootConstantOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<IsRootConstantOp>::turboshaft_opcode_ebd69 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<IsRootConstantOp>::EqualsForGVN_OperationT_IsRootConstantOp_ref(
                        &raw const (*Operation::Cast_const::<IsRootConstantOp>(entry_op)).base.base,
                        op as *const OperationT<IsRootConstantOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_JSStackCheckOp_JSStackCheckOp_ref_usize_ptr_361_8c428(
        this: *mut Self,
        op: *const JSStackCheckOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_JSStackCheckOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_JSStackCheckOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<JSStackCheckOp>::turboshaft_opcode_7a8db }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<JSStackCheckOp>::EqualsForGVN_OperationT_JSStackCheckOp_ref(
                        Operation::Cast_const::<JSStackCheckOp>(entry_op) as *const OperationT<JSStackCheckOp>,
                        op as *const OperationT<JSStackCheckOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_LoadDataViewElementOp_LoadDataViewElementOp_ref_usize_ptr_361_a2f10(
        this: *mut Self,
        op: *const LoadDataViewElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_LoadDataViewElementOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_LoadDataViewElementOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<LoadDataViewElementOp>::turboshaft_opcode_e7c09 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<LoadDataViewElementOp>::EqualsForGVN_OperationT_LoadDataViewElementOp_ref(
                        &raw const (*Operation::Cast_const::<LoadDataViewElementOp>(entry_op)).base.base,
                        op as *const OperationT<LoadDataViewElementOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_LoadExternalPointerOp_LoadExternalPointerOp_ref_usize_ptr_361_9fadf(
        this: *mut Self,
        op: *const LoadExternalPointerOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_LoadExternalPointerOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_LoadExternalPointerOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<LoadExternalPointerOp>::turboshaft_opcode_8ad49 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<LoadExternalPointerOp>::EqualsForGVN_OperationT_LoadExternalPointerOp_ref(
                        &raw const (*Operation::Cast_const::<LoadExternalPointerOp>(entry_op)).base.base,
                        op as *const OperationT<LoadExternalPointerOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_LoadFieldByIndexOp_LoadFieldByIndexOp_ref_usize_ptr_361_dabe2(
        this: *mut Self,
        op: *const LoadFieldByIndexOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_LoadFieldByIndexOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_LoadFieldByIndexOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<LoadFieldByIndexOp>::turboshaft_opcode_df1b9 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<LoadFieldByIndexOp>::EqualsForGVN_OperationT_LoadFieldByIndexOp_ref(
                        &raw const (*Operation::Cast_const::<LoadFieldByIndexOp>(entry_op)).base.base,
                        op as *const OperationT<LoadFieldByIndexOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_LoadMessageOp_LoadMessageOp_ref_usize_ptr_361_d9e3c(
        this: *mut Self,
        op: *const LoadMessageOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_LoadMessageOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_LoadMessageOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<LoadMessageOp>::turboshaft_opcode_5456d }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<LoadMessageOp>::EqualsForGVN_OperationT_LoadMessageOp_ref(
                        &raw const (*Operation::Cast_const::<LoadMessageOp>(entry_op)).base.base,
                        op as *const OperationT<LoadMessageOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_LoadOp_LoadOp_ref_usize_ptr_361_1c141(
        this: *mut Self,
        op: *const LoadOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_LoadOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_LoadOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<LoadOp>::turboshaft_opcode_52898 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<LoadOp>::EqualsForGVN_OperationT_LoadOp_ref(
                        Operation::Cast_const::<LoadOp>(entry_op) as *const OperationT<LoadOp>,
                        op as *const OperationT<LoadOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_LoadRootRegisterOp_LoadRootRegisterOp_ref_usize_ptr_361_22c9d(
        this: *mut Self,
        op: *const LoadRootRegisterOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_LoadRootRegisterOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_LoadRootRegisterOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<LoadRootRegisterOp>::turboshaft_opcode_35b16 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<LoadRootRegisterOp>::EqualsForGVN_OperationT_LoadRootRegisterOp_ref(
                        &raw const (*Operation::Cast_const::<LoadRootRegisterOp>(entry_op)).base.base,
                        op as *const OperationT<LoadRootRegisterOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_LoadStackArgumentOp_LoadStackArgumentOp_ref_usize_ptr_361_1821e(
        this: *mut Self,
        op: *const LoadStackArgumentOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_LoadStackArgumentOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_LoadStackArgumentOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<LoadStackArgumentOp>::turboshaft_opcode_b030f },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<LoadStackArgumentOp>::EqualsForGVN_OperationT_LoadStackArgumentOp_ref(
                        &raw const (*Operation::Cast_const::<LoadStackArgumentOp>(entry_op)).base.base,
                        op as *const OperationT<LoadStackArgumentOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_LoadStackPointerOp_LoadStackPointerOp_ref_usize_ptr_361_0da4f(
        this: *mut Self,
        op: *const LoadStackPointerOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_LoadStackPointerOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_LoadStackPointerOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<LoadStackPointerOp>::turboshaft_opcode_97a0e },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<LoadStackPointerOp>::EqualsForGVN_OperationT_LoadStackPointerOp_ref(
                        &raw const (*Operation::Cast_const::<LoadStackPointerOp>(entry_op)).base.base,
                        op as *const OperationT<LoadStackPointerOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_LoadTrustedPointerOp_LoadTrustedPointerOp_ref_usize_ptr_361_ca2d4(
        this: *mut Self,
        op: *const LoadTrustedPointerOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_LoadTrustedPointerOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_LoadTrustedPointerOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<LoadTrustedPointerOp>::turboshaft_opcode_b729a },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<LoadTrustedPointerOp>::EqualsForGVN_OperationT_LoadTrustedPointerOp_ref(
                        &raw const (*Operation::Cast_const::<LoadTrustedPointerOp>(entry_op)).base.base,
                        op as *const OperationT<LoadTrustedPointerOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_LoadTypedElementOp_LoadTypedElementOp_ref_usize_ptr_361_82421(
        this: *mut Self,
        op: *const LoadTypedElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_LoadTypedElementOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_LoadTypedElementOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<LoadTypedElementOp>::turboshaft_opcode_5f16a },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<LoadTypedElementOp>::EqualsForGVN_OperationT_LoadTypedElementOp_ref(
                        &raw const (*Operation::Cast_const::<LoadTypedElementOp>(entry_op)).base.base,
                        op as *const OperationT<LoadTypedElementOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_MajorGCForCompilerTestingOp_MajorGCForCompilerTestingOp_ref_usize_ptr_361_345eb(
        this: *mut Self,
        op: *const MajorGCForCompilerTestingOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_MajorGCForCompilerTestingOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_MajorGCForCompilerTestingOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<MajorGCForCompilerTestingOp>::turboshaft_opcode_d9497 }>(entry_op) && (!same_block_only || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<Assembler_GraphVisitor_f4d1>(this))))) && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch) && OperationT::<MajorGCForCompilerTestingOp>::EqualsForGVN_OperationT_MajorGCForCompilerTestingOp_ref(&raw const (*Operation::Cast_const::<MajorGCForCompilerTestingOp>(entry_op)).base.base, op as *const OperationT<MajorGCForCompilerTestingOp>) {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_MakeTupleOp_MakeTupleOp_ref_usize_ptr_361_c1171(
        this: *mut Self,
        op: *const MakeTupleOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_MakeTupleOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_MakeTupleOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<MakeTupleOp>::turboshaft_opcode_59994 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<MakeTupleOp>::EqualsForGVN_OperationT_MakeTupleOp_ref(
                        Operation::Cast_const::<MakeTupleOp>(entry_op) as *const OperationT<MakeTupleOp>,
                        op as *const OperationT<MakeTupleOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_MaybeGrowFastElementsOp_MaybeGrowFastElementsOp_ref_usize_ptr_361_eb59b(
        this: *mut Self,
        op: *const MaybeGrowFastElementsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_MaybeGrowFastElementsOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_MaybeGrowFastElementsOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<MaybeGrowFastElementsOp>::turboshaft_opcode_bdf1e },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<MaybeGrowFastElementsOp>::EqualsForGVN_OperationT_MaybeGrowFastElementsOp_ref(
                        &raw const (*Operation::Cast_const::<MaybeGrowFastElementsOp>(entry_op)).base.base,
                        op as *const OperationT<MaybeGrowFastElementsOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_MemoryBarrierOp_MemoryBarrierOp_ref_usize_ptr_361_df580(
        this: *mut Self,
        op: *const MemoryBarrierOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_MemoryBarrierOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_MemoryBarrierOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<MemoryBarrierOp>::turboshaft_opcode_7f9be }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<MemoryBarrierOp>::EqualsForGVN_OperationT_MemoryBarrierOp_ref(
                        &raw const (*Operation::Cast_const::<MemoryBarrierOp>(entry_op)).base.base,
                        op as *const OperationT<MemoryBarrierOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_MemoryCopyOp_MemoryCopyOp_ref_usize_ptr_361_dbb5e(
        this: *mut Self,
        op: *const MemoryCopyOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_MemoryCopyOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_MemoryCopyOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<MemoryCopyOp>::turboshaft_opcode_650ef }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<MemoryCopyOp>::EqualsForGVN_OperationT_MemoryCopyOp_ref(
                        &raw const (*Operation::Cast_const::<MemoryCopyOp>(entry_op)).base.base,
                        op as *const OperationT<MemoryCopyOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_MemoryFillOp_MemoryFillOp_ref_usize_ptr_361_72274(
        this: *mut Self,
        op: *const MemoryFillOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_MemoryFillOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_MemoryFillOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<MemoryFillOp>::turboshaft_opcode_165c6 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<MemoryFillOp>::EqualsForGVN_OperationT_MemoryFillOp_ref(
                        &raw const (*Operation::Cast_const::<MemoryFillOp>(entry_op)).base.base,
                        op as *const OperationT<MemoryFillOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_NewArgumentsElementsOp_NewArgumentsElementsOp_ref_usize_ptr_361_2dd38(
        this: *mut Self,
        op: *const NewArgumentsElementsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_NewArgumentsElementsOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_NewArgumentsElementsOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<NewArgumentsElementsOp>::turboshaft_opcode_875ae },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<NewArgumentsElementsOp>::EqualsForGVN_OperationT_NewArgumentsElementsOp_ref(
                        &raw const (*Operation::Cast_const::<NewArgumentsElementsOp>(entry_op)).base.base,
                        op as *const OperationT<NewArgumentsElementsOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_NewArrayOp_NewArrayOp_ref_usize_ptr_361_5167d(
        this: *mut Self,
        op: *const NewArrayOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_NewArrayOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_NewArrayOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<NewArrayOp>::turboshaft_opcode_dbaca }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<NewArrayOp>::EqualsForGVN_OperationT_NewArrayOp_ref(
                        &raw const (*Operation::Cast_const::<NewArrayOp>(entry_op)).base.base,
                        op as *const OperationT<NewArrayOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_NewConsStringOp_NewConsStringOp_ref_usize_ptr_361_41541(
        this: *mut Self,
        op: *const NewConsStringOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_NewConsStringOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_NewConsStringOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<NewConsStringOp>::turboshaft_opcode_56986 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<NewConsStringOp>::EqualsForGVN_OperationT_NewConsStringOp_ref(
                        &raw const (*Operation::Cast_const::<NewConsStringOp>(entry_op)).base.base,
                        op as *const OperationT<NewConsStringOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_NullOp_NullOp_ref_usize_ptr_361_d3e73(
        this: *mut Self,
        op: *const NullOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_NullOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_NullOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<NullOp>::turboshaft_opcode_6e898 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<NullOp>::EqualsForGVN_OperationT_NullOp_ref(
                        &raw const (*Operation::Cast_const::<NullOp>(entry_op)).base.base,
                        op as *const OperationT<NullOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ObjectIsNumericValueOp_ObjectIsNumericValueOp_ref_usize_ptr_361_26741(
        this: *mut Self,
        op: *const ObjectIsNumericValueOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ObjectIsNumericValueOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ObjectIsNumericValueOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<ObjectIsNumericValueOp>::turboshaft_opcode_0c6e9 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<ObjectIsNumericValueOp>::EqualsForGVN_OperationT_ObjectIsNumericValueOp_ref(
                        &raw const (*Operation::Cast_const::<ObjectIsNumericValueOp>(entry_op)).base.base,
                        op as *const OperationT<ObjectIsNumericValueOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ObjectIsOp_ObjectIsOp_ref_usize_ptr_361_c8917(
        this: *mut Self,
        op: *const ObjectIsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ObjectIsOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ObjectIsOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ObjectIsOp>::turboshaft_opcode_8ecbb }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<ObjectIsOp>::EqualsForGVN_OperationT_ObjectIsOp_ref(
                        &raw const (*Operation::Cast_const::<ObjectIsOp>(entry_op)).base.base,
                        op as *const OperationT<ObjectIsOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_OsrValueOp_OsrValueOp_ref_usize_ptr_361_e041a(
        this: *mut Self,
        op: *const OsrValueOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_OsrValueOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_OsrValueOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<OsrValueOp>::turboshaft_opcode_72ab8 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<OsrValueOp>::EqualsForGVN_OperationT_OsrValueOp_ref(
                        &raw const (*Operation::Cast_const::<OsrValueOp>(entry_op)).base.base,
                        op as *const OperationT<OsrValueOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_OverflowCheckedBinopOp_OverflowCheckedBinopOp_ref_usize_ptr_361_0ca1a(
        this: *mut Self,
        op: *const OverflowCheckedBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_OverflowCheckedBinopOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_OverflowCheckedBinopOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<OverflowCheckedBinopOp>::turboshaft_opcode_9a481 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<OverflowCheckedBinopOp>::EqualsForGVN_OperationT_OverflowCheckedBinopOp_ref(
                        &raw const (*Operation::Cast_const::<OverflowCheckedBinopOp>(entry_op)).base.base,
                        op as *const OperationT<OverflowCheckedBinopOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_OverflowCheckedUnaryOp_OverflowCheckedUnaryOp_ref_usize_ptr_361_bc651(
        this: *mut Self,
        op: *const OverflowCheckedUnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_OverflowCheckedUnaryOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_OverflowCheckedUnaryOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<OverflowCheckedUnaryOp>::turboshaft_opcode_762a8 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<OverflowCheckedUnaryOp>::EqualsForGVN_OperationT_OverflowCheckedUnaryOp_ref(
                        &raw const (*Operation::Cast_const::<OverflowCheckedUnaryOp>(entry_op)).base.base,
                        op as *const OperationT<OverflowCheckedUnaryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ParameterOp_ParameterOp_ref_usize_ptr_361_1e004(
        this: *mut Self,
        op: *const ParameterOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ParameterOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ParameterOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ParameterOp>::turboshaft_opcode_89d2a }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<ParameterOp>::EqualsForGVN_OperationT_ParameterOp_ref(
                        &raw const (*Operation::Cast_const::<ParameterOp>(entry_op)).base.base,
                        op as *const OperationT<ParameterOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_PauseOp_PauseOp_ref_usize_ptr_361_1cbe5(
        this: *mut Self,
        op: *const PauseOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_PauseOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_PauseOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<PauseOp>::turboshaft_opcode_6825f }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<PauseOp>::EqualsForGVN_OperationT_PauseOp_ref(
                        &raw const (*Operation::Cast_const::<PauseOp>(entry_op)).base.base,
                        op as *const OperationT<PauseOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_PhiOp_PhiOp_ref_usize_ptr_361_3e404(
        this: *mut Self,
        op: *const PhiOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck(this, op);
        let same_block_only = true;
        let hash = Self::turboshaft_ComputeHash_1_PhiOp_PhiOp_ref_bool_465_99119(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<PhiOp>::EqualsForGVN_OperationT_PhiOp_ref(
                        Operation::Cast_const::<PhiOp>(entry_op) as *const OperationT<PhiOp>,
                        op as *const OperationT<PhiOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_PrepareForLoopOp_PrepareForLoopOp_ref_usize_ptr_361_806d5(
        this: *mut Self,
        op: *const PrepareForLoopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_PrepareForLoopOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_PrepareForLoopOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<PrepareForLoopOp>::turboshaft_opcode_a5900 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<PrepareForLoopOp>::EqualsForGVN_OperationT_PrepareForLoopOp_ref(
                        &raw const (*Operation::Cast_const::<PrepareForLoopOp>(entry_op)).base.base,
                        op as *const OperationT<PrepareForLoopOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ProcessWasmArgumentOp_ProcessWasmArgumentOp_ref_usize_ptr_361_73f12(
        this: *mut Self,
        op: *const ProcessWasmArgumentOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ProcessWasmArgumentOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ProcessWasmArgumentOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<ProcessWasmArgumentOp>::turboshaft_opcode_d6c26 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<ProcessWasmArgumentOp>::EqualsForGVN_OperationT_ProcessWasmArgumentOp_ref(
                        &raw const (*Operation::Cast_const::<ProcessWasmArgumentOp>(entry_op)).base.base,
                        op as *const OperationT<ProcessWasmArgumentOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ProjectionOp_ProjectionOp_ref_usize_ptr_361_2375f(
        this: *mut Self,
        op: *const ProjectionOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ProjectionOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ProjectionOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ProjectionOp>::turboshaft_opcode_f33da }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<ProjectionOp>::EqualsForGVN_OperationT_ProjectionOp_ref(
                        &raw const (*Operation::Cast_const::<ProjectionOp>(entry_op)).base.base,
                        op as *const OperationT<ProjectionOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_RetainOp_RetainOp_ref_usize_ptr_361_8abdb(
        this: *mut Self,
        op: *const RetainOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_RetainOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_RetainOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<RetainOp>::turboshaft_opcode_06ce1 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<RetainOp>::EqualsForGVN_OperationT_RetainOp_ref(
                        &raw const (*Operation::Cast_const::<RetainOp>(entry_op)).base.base,
                        op as *const OperationT<RetainOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_RootConstantOp_RootConstantOp_ref_usize_ptr_361_115eb(
        this: *mut Self,
        op: *const RootConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_RootConstantOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_RootConstantOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<RootConstantOp>::turboshaft_opcode_21b55 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<RootConstantOp>::EqualsForGVN_OperationT_RootConstantOp_ref(
                        &raw const (*Operation::Cast_const::<RootConstantOp>(entry_op)).base.base,
                        op as *const OperationT<RootConstantOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_RttCanonOp_RttCanonOp_ref_usize_ptr_361_47e63(
        this: *mut Self,
        op: *const RttCanonOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_RttCanonOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_RttCanonOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<RttCanonOp>::turboshaft_opcode_6232a }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<RttCanonOp>::EqualsForGVN_OperationT_RttCanonOp_ref(
                        &raw const (*Operation::Cast_const::<RttCanonOp>(entry_op)).base.base,
                        op as *const OperationT<RttCanonOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_RuntimeAbortOp_RuntimeAbortOp_ref_usize_ptr_361_752ac(
        this: *mut Self,
        op: *const RuntimeAbortOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_RuntimeAbortOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_RuntimeAbortOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<RuntimeAbortOp>::turboshaft_opcode_8c90c }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<RuntimeAbortOp>::EqualsForGVN_OperationT_RuntimeAbortOp_ref(
                        &raw const (*Operation::Cast_const::<RuntimeAbortOp>(entry_op)).base.base,
                        op as *const OperationT<RuntimeAbortOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_SameValueOp_SameValueOp_ref_usize_ptr_361_5b5c8(
        this: *mut Self,
        op: *const SameValueOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_SameValueOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_SameValueOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<SameValueOp>::turboshaft_opcode_33cff }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<SameValueOp>::EqualsForGVN_OperationT_SameValueOp_ref(
                        &raw const (*Operation::Cast_const::<SameValueOp>(entry_op)).base.base,
                        op as *const OperationT<SameValueOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_SelectOp_SelectOp_ref_usize_ptr_361_e7a04(
        this: *mut Self,
        op: *const SelectOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_SelectOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_SelectOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<SelectOp>::turboshaft_opcode_f3805 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<SelectOp>::EqualsForGVN_OperationT_SelectOp_ref(
                        &raw const (*Operation::Cast_const::<SelectOp>(entry_op)).base.base,
                        op as *const OperationT<SelectOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_87e8(
        this: *mut Self,
        op: *const SetContinuationPreservedEmbedderDataOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_SetContinuationPreservedEmbedderDataOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_SetContinuationPreservedEmbedderDataOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<SetContinuationPreservedEmbedderDataOp>::turboshaft_opcode_96b0c },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<SetContinuationPreservedEmbedderDataOp>::EqualsForGVN_OperationT_ce60_ref(
                        &raw const (*Operation::Cast_const::<SetContinuationPreservedEmbedderDataOp>(entry_op))
                            .base
                            .base,
                        op as *const OperationT<SetContinuationPreservedEmbedderDataOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_SetStackPointerOp_SetStackPointerOp_ref_usize_ptr_361_016ee(
        this: *mut Self,
        op: *const SetStackPointerOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_SetStackPointerOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_SetStackPointerOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<SetStackPointerOp>::turboshaft_opcode_fd454 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<SetStackPointerOp>::EqualsForGVN_OperationT_SetStackPointerOp_ref(
                        &raw const (*Operation::Cast_const::<SetStackPointerOp>(entry_op)).base.base,
                        op as *const OperationT<SetStackPointerOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_ShiftOp_ShiftOp_ref_usize_ptr_361_412cd(
        this: *mut Self,
        op: *const ShiftOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ShiftOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_ShiftOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<ShiftOp>::EqualsForGVN_OperationT_ShiftOp_ref(
                        &raw const (*Operation::Cast_const::<ShiftOp>(entry_op)).base.base,
                        op as *const OperationT<ShiftOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd128BinopOp_Simd128BinopOp_ref_usize_ptr_361_4a256(
        this: *mut Self,
        op: *const Simd128BinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128BinopOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd128BinopOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<Simd128BinopOp>::turboshaft_opcode_ec625 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd128BinopOp>::EqualsForGVN_OperationT_Simd128BinopOp_ref(
                        &raw const (*Operation::Cast_const::<Simd128BinopOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128BinopOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd128ConstantOp_Simd128ConstantOp_ref_usize_ptr_361_f31ed(
        this: *mut Self,
        op: *const Simd128ConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128ConstantOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd128ConstantOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<Simd128ConstantOp>::turboshaft_opcode_ebac3 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd128ConstantOp>::EqualsForGVN_OperationT_Simd128ConstantOp_ref(
                        &raw const (*Operation::Cast_const::<Simd128ConstantOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128ConstantOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd128ExtractLaneOp_Simd128ExtractLaneOp_ref_usize_ptr_361_865c2(
        this: *mut Self,
        op: *const Simd128ExtractLaneOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128ExtractLaneOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd128ExtractLaneOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<Simd128ExtractLaneOp>::turboshaft_opcode_f1368 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd128ExtractLaneOp>::EqualsForGVN_OperationT_Simd128ExtractLaneOp_ref(
                        &raw const (*Operation::Cast_const::<Simd128ExtractLaneOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128ExtractLaneOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd128LaneMemoryOp_Simd128LaneMemoryOp_ref_usize_ptr_361_68d8f(
        this: *mut Self,
        op: *const Simd128LaneMemoryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128LaneMemoryOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd128LaneMemoryOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<Simd128LaneMemoryOp>::turboshaft_opcode_b90c7 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd128LaneMemoryOp>::EqualsForGVN_OperationT_Simd128LaneMemoryOp_ref(
                        &raw const (*Operation::Cast_const::<Simd128LaneMemoryOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128LaneMemoryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd128LoadPairDeinterleaveOp_Simd128LoadPairDeinterleaveOp_ref_usize_ptr_361_05372(
        this: *mut Self,
        op: *const Simd128LoadPairDeinterleaveOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128LoadPairDeinterleaveOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd128LoadPairDeinterleaveOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<Simd128LoadPairDeinterleaveOp>::turboshaft_opcode_7db2d }>(entry_op) && (!same_block_only || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<Assembler_GraphVisitor_f4d1>(this))))) && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch) && OperationT::<Simd128LoadPairDeinterleaveOp>::EqualsForGVN_OperationT_Simd128LoadPairDeinterleaveOp_ref(&raw const (*Operation::Cast_const::<Simd128LoadPairDeinterleaveOp>(entry_op)).base.base, op as *const OperationT<Simd128LoadPairDeinterleaveOp>) {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd128LoadTransformOp_Simd128LoadTransformOp_ref_usize_ptr_361_9df71(
        this: *mut Self,
        op: *const Simd128LoadTransformOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128LoadTransformOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd128LoadTransformOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<Simd128LoadTransformOp>::turboshaft_opcode_61530 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd128LoadTransformOp>::EqualsForGVN_OperationT_Simd128LoadTransformOp_ref(
                        &raw const (*Operation::Cast_const::<Simd128LoadTransformOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128LoadTransformOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd128MoveLaneOp_Simd128MoveLaneOp_ref_usize_ptr_361_a3efb(
        this: *mut Self,
        op: *const Simd128MoveLaneOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128MoveLaneOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd128MoveLaneOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<Simd128MoveLaneOp>::turboshaft_opcode_10dc1 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd128MoveLaneOp>::EqualsForGVN_OperationT_Simd128MoveLaneOp_ref(
                        &raw const (*Operation::Cast_const::<Simd128MoveLaneOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128MoveLaneOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd128ReduceOp_Simd128ReduceOp_ref_usize_ptr_361_a4560(
        this: *mut Self,
        op: *const Simd128ReduceOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128ReduceOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd128ReduceOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<Simd128ReduceOp>::turboshaft_opcode_76ff7 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd128ReduceOp>::EqualsForGVN_OperationT_Simd128ReduceOp_ref(
                        &raw const (*Operation::Cast_const::<Simd128ReduceOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128ReduceOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd128ReplaceLaneOp_Simd128ReplaceLaneOp_ref_usize_ptr_361_f3bd1(
        this: *mut Self,
        op: *const Simd128ReplaceLaneOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128ReplaceLaneOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd128ReplaceLaneOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<Simd128ReplaceLaneOp>::turboshaft_opcode_a6495 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd128ReplaceLaneOp>::EqualsForGVN_OperationT_Simd128ReplaceLaneOp_ref(
                        &raw const (*Operation::Cast_const::<Simd128ReplaceLaneOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128ReplaceLaneOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd128ShiftOp_Simd128ShiftOp_ref_usize_ptr_361_d27cf(
        this: *mut Self,
        op: *const Simd128ShiftOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128ShiftOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd128ShiftOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<Simd128ShiftOp>::turboshaft_opcode_0bf5b }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd128ShiftOp>::EqualsForGVN_OperationT_Simd128ShiftOp_ref(
                        &raw const (*Operation::Cast_const::<Simd128ShiftOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128ShiftOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd128ShuffleOp_Simd128ShuffleOp_ref_usize_ptr_361_2515e(
        this: *mut Self,
        op: *const Simd128ShuffleOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128ShuffleOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd128ShuffleOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<Simd128ShuffleOp>::turboshaft_opcode_d97ad },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd128ShuffleOp>::EqualsForGVN_OperationT_Simd128ShuffleOp_ref(
                        &raw const (*Operation::Cast_const::<Simd128ShuffleOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128ShuffleOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd128SplatOp_Simd128SplatOp_ref_usize_ptr_361_d7d07(
        this: *mut Self,
        op: *const Simd128SplatOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128SplatOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd128SplatOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<Simd128SplatOp>::turboshaft_opcode_b521e }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd128SplatOp>::EqualsForGVN_OperationT_Simd128SplatOp_ref(
                        &raw const (*Operation::Cast_const::<Simd128SplatOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128SplatOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd128TernaryOp_Simd128TernaryOp_ref_usize_ptr_361_268bd(
        this: *mut Self,
        op: *const Simd128TernaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128TernaryOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd128TernaryOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<Simd128TernaryOp>::turboshaft_opcode_364c8 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd128TernaryOp>::EqualsForGVN_OperationT_Simd128TernaryOp_ref(
                        &raw const (*Operation::Cast_const::<Simd128TernaryOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128TernaryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd128TestOp_Simd128TestOp_ref_usize_ptr_361_c5dbe(
        this: *mut Self,
        op: *const Simd128TestOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128TestOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd128TestOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<Simd128TestOp>::turboshaft_opcode_accbd }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd128TestOp>::EqualsForGVN_OperationT_Simd128TestOp_ref(
                        &raw const (*Operation::Cast_const::<Simd128TestOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128TestOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd128UnaryOp_Simd128UnaryOp_ref_usize_ptr_361_1604d(
        this: *mut Self,
        op: *const Simd128UnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128UnaryOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd128UnaryOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<Simd128UnaryOp>::turboshaft_opcode_b2503 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd128UnaryOp>::EqualsForGVN_OperationT_Simd128UnaryOp_ref(
                        &raw const (*Operation::Cast_const::<Simd128UnaryOp>(entry_op)).base.base,
                        op as *const OperationT<Simd128UnaryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd256BinopOp_Simd256BinopOp_ref_usize_ptr_361_62c32(
        this: *mut Self,
        op: *const Simd256BinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256BinopOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd256BinopOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<Simd256BinopOp>::turboshaft_opcode_a526e }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd256BinopOp>::EqualsForGVN_OperationT_Simd256BinopOp_ref(
                        &raw const (*Operation::Cast_const::<Simd256BinopOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256BinopOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd256ConstantOp_Simd256ConstantOp_ref_usize_ptr_361_27c62(
        this: *mut Self,
        op: *const Simd256ConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256ConstantOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd256ConstantOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<Simd256ConstantOp>::turboshaft_opcode_643fe },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd256ConstantOp>::EqualsForGVN_OperationT_Simd256ConstantOp_ref(
                        &raw const (*Operation::Cast_const::<Simd256ConstantOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256ConstantOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd256Extract128LaneOp_Simd256Extract128LaneOp_ref_usize_ptr_361_234c1(
        this: *mut Self,
        op: *const Simd256Extract128LaneOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256Extract128LaneOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd256Extract128LaneOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<Simd256Extract128LaneOp>::turboshaft_opcode_29a01 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd256Extract128LaneOp>::EqualsForGVN_OperationT_Simd256Extract128LaneOp_ref(
                        &raw const (*Operation::Cast_const::<Simd256Extract128LaneOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256Extract128LaneOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd256LoadTransformOp_Simd256LoadTransformOp_ref_usize_ptr_361_8f6d4(
        this: *mut Self,
        op: *const Simd256LoadTransformOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256LoadTransformOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd256LoadTransformOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<Simd256LoadTransformOp>::turboshaft_opcode_62435 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd256LoadTransformOp>::EqualsForGVN_OperationT_Simd256LoadTransformOp_ref(
                        &raw const (*Operation::Cast_const::<Simd256LoadTransformOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256LoadTransformOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd256ShiftOp_Simd256ShiftOp_ref_usize_ptr_361_9678f(
        this: *mut Self,
        op: *const Simd256ShiftOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256ShiftOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd256ShiftOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<Simd256ShiftOp>::turboshaft_opcode_f87f0 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd256ShiftOp>::EqualsForGVN_OperationT_Simd256ShiftOp_ref(
                        &raw const (*Operation::Cast_const::<Simd256ShiftOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256ShiftOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd256ShufdOp_Simd256ShufdOp_ref_usize_ptr_361_1f564(
        this: *mut Self,
        op: *const Simd256ShufdOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256ShufdOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd256ShufdOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<Simd256ShufdOp>::turboshaft_opcode_42ef9 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd256ShufdOp>::EqualsForGVN_OperationT_Simd256ShufdOp_ref(
                        &raw const (*Operation::Cast_const::<Simd256ShufdOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256ShufdOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd256ShufpsOp_Simd256ShufpsOp_ref_usize_ptr_361_e79e7(
        this: *mut Self,
        op: *const Simd256ShufpsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256ShufpsOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd256ShufpsOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<Simd256ShufpsOp>::turboshaft_opcode_a59a8 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd256ShufpsOp>::EqualsForGVN_OperationT_Simd256ShufpsOp_ref(
                        &raw const (*Operation::Cast_const::<Simd256ShufpsOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256ShufpsOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd256SplatOp_Simd256SplatOp_ref_usize_ptr_361_9a63b(
        this: *mut Self,
        op: *const Simd256SplatOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256SplatOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd256SplatOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<Simd256SplatOp>::turboshaft_opcode_54a17 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd256SplatOp>::EqualsForGVN_OperationT_Simd256SplatOp_ref(
                        &raw const (*Operation::Cast_const::<Simd256SplatOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256SplatOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd256TernaryOp_Simd256TernaryOp_ref_usize_ptr_361_17e94(
        this: *mut Self,
        op: *const Simd256TernaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256TernaryOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd256TernaryOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<Simd256TernaryOp>::turboshaft_opcode_03dbf },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd256TernaryOp>::EqualsForGVN_OperationT_Simd256TernaryOp_ref(
                        &raw const (*Operation::Cast_const::<Simd256TernaryOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256TernaryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd256UnaryOp_Simd256UnaryOp_ref_usize_ptr_361_68709(
        this: *mut Self,
        op: *const Simd256UnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256UnaryOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd256UnaryOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<Simd256UnaryOp>::turboshaft_opcode_06202 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd256UnaryOp>::EqualsForGVN_OperationT_Simd256UnaryOp_ref(
                        &raw const (*Operation::Cast_const::<Simd256UnaryOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256UnaryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Simd256UnpackOp_Simd256UnpackOp_ref_usize_ptr_361_ca686(
        this: *mut Self,
        op: *const Simd256UnpackOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256UnpackOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Simd256UnpackOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<Simd256UnpackOp>::turboshaft_opcode_7a910 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Simd256UnpackOp>::EqualsForGVN_OperationT_Simd256UnpackOp_ref(
                        &raw const (*Operation::Cast_const::<Simd256UnpackOp>(entry_op)).base.base,
                        op as *const OperationT<Simd256UnpackOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_SimdPack128To256Op_SimdPack128To256Op_ref_usize_ptr_361_1c11c(
        this: *mut Self,
        op: *const SimdPack128To256Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_SimdPack128To256Op_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_SimdPack128To256Op_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<SimdPack128To256Op>::turboshaft_opcode_c0816 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<SimdPack128To256Op>::EqualsForGVN_OperationT_SimdPack128To256Op_ref(
                        &raw const (*Operation::Cast_const::<SimdPack128To256Op>(entry_op)).base.base,
                        op as *const OperationT<SimdPack128To256Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_StackPointerGreaterThanOp_StackPointerGreaterThanOp_ref_usize_ptr_361_3bfa1(
        this: *mut Self,
        op: *const StackPointerGreaterThanOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StackPointerGreaterThanOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_StackPointerGreaterThanOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<StackPointerGreaterThanOp>::turboshaft_opcode_f06c1 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<StackPointerGreaterThanOp>::EqualsForGVN_OperationT_StackPointerGreaterThanOp_ref(
                        &raw const (*Operation::Cast_const::<StackPointerGreaterThanOp>(entry_op)).base.base,
                        op as *const OperationT<StackPointerGreaterThanOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_StackSlotOp_StackSlotOp_ref_usize_ptr_361_a3f09(
        this: *mut Self,
        op: *const StackSlotOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StackSlotOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_StackSlotOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<StackSlotOp>::turboshaft_opcode_471a8 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<StackSlotOp>::EqualsForGVN_OperationT_StackSlotOp_ref(
                        &raw const (*Operation::Cast_const::<StackSlotOp>(entry_op)).base.base,
                        op as *const OperationT<StackSlotOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_StaticAssertOp_StaticAssertOp_ref_usize_ptr_361_9045f(
        this: *mut Self,
        op: *const StaticAssertOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StaticAssertOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_StaticAssertOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<StaticAssertOp>::turboshaft_opcode_6849f }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<StaticAssertOp>::EqualsForGVN_OperationT_StaticAssertOp_ref(
                        &raw const (*Operation::Cast_const::<StaticAssertOp>(entry_op)).base.base,
                        op as *const OperationT<StaticAssertOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_StoreDataViewElementOp_StoreDataViewElementOp_ref_usize_ptr_361_d596d(
        this: *mut Self,
        op: *const StoreDataViewElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StoreDataViewElementOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_StoreDataViewElementOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<StoreDataViewElementOp>::turboshaft_opcode_2118d },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<StoreDataViewElementOp>::EqualsForGVN_OperationT_StoreDataViewElementOp_ref(
                        &raw const (*Operation::Cast_const::<StoreDataViewElementOp>(entry_op)).base.base,
                        op as *const OperationT<StoreDataViewElementOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_StoreMessageOp_StoreMessageOp_ref_usize_ptr_361_d31f2(
        this: *mut Self,
        op: *const StoreMessageOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StoreMessageOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_StoreMessageOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<StoreMessageOp>::turboshaft_opcode_6e67e }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<StoreMessageOp>::EqualsForGVN_OperationT_StoreMessageOp_ref(
                        &raw const (*Operation::Cast_const::<StoreMessageOp>(entry_op)).base.base,
                        op as *const OperationT<StoreMessageOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_StoreOp_StoreOp_ref_usize_ptr_361_13648(
        this: *mut Self,
        op: *const StoreOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StoreOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_StoreOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<StoreOp>::turboshaft_opcode_41cbd }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<StoreOp>::EqualsForGVN_OperationT_StoreOp_ref(
                        Operation::Cast_const::<StoreOp>(entry_op) as *const OperationT<StoreOp>,
                        op as *const OperationT<StoreOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_StoreTypedElementOp_StoreTypedElementOp_ref_usize_ptr_361_412f7(
        this: *mut Self,
        op: *const StoreTypedElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StoreTypedElementOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_StoreTypedElementOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<StoreTypedElementOp>::turboshaft_opcode_943a1 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<StoreTypedElementOp>::EqualsForGVN_OperationT_StoreTypedElementOp_ref(
                        &raw const (*Operation::Cast_const::<StoreTypedElementOp>(entry_op)).base.base,
                        op as *const OperationT<StoreTypedElementOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_StringAsWtf16Op_StringAsWtf16Op_ref_usize_ptr_361_532f5(
        this: *mut Self,
        op: *const StringAsWtf16Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StringAsWtf16Op_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_StringAsWtf16Op_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<StringAsWtf16Op>::turboshaft_opcode_00582 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<StringAsWtf16Op>::EqualsForGVN_OperationT_StringAsWtf16Op_ref(
                        &raw const (*Operation::Cast_const::<StringAsWtf16Op>(entry_op)).base.base,
                        op as *const OperationT<StringAsWtf16Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_StringAtOp_StringAtOp_ref_usize_ptr_361_53b4d(
        this: *mut Self,
        op: *const StringAtOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StringAtOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_StringAtOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<StringAtOp>::turboshaft_opcode_a5230 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<StringAtOp>::EqualsForGVN_OperationT_StringAtOp_ref(
                        &raw const (*Operation::Cast_const::<StringAtOp>(entry_op)).base.base,
                        op as *const OperationT<StringAtOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_StringComparisonOp_StringComparisonOp_ref_usize_ptr_361_39e2f(
        this: *mut Self,
        op: *const StringComparisonOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StringComparisonOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_StringComparisonOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<StringComparisonOp>::turboshaft_opcode_ca3f7 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<StringComparisonOp>::EqualsForGVN_OperationT_StringComparisonOp_ref(
                        &raw const (*Operation::Cast_const::<StringComparisonOp>(entry_op)).base.base,
                        op as *const OperationT<StringComparisonOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_StringConcatOp_StringConcatOp_ref_usize_ptr_361_9c8df(
        this: *mut Self,
        op: *const StringConcatOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StringConcatOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_StringConcatOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<StringConcatOp>::turboshaft_opcode_30504 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<StringConcatOp>::EqualsForGVN_OperationT_StringConcatOp_ref(
                        &raw const (*Operation::Cast_const::<StringConcatOp>(entry_op)).base.base,
                        op as *const OperationT<StringConcatOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_StringFromCodePointAtOp_StringFromCodePointAtOp_ref_usize_ptr_361_5ff36(
        this: *mut Self,
        op: *const StringFromCodePointAtOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StringFromCodePointAtOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_StringFromCodePointAtOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<StringFromCodePointAtOp>::turboshaft_opcode_e6335 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<StringFromCodePointAtOp>::EqualsForGVN_OperationT_StringFromCodePointAtOp_ref(
                        &raw const (*Operation::Cast_const::<StringFromCodePointAtOp>(entry_op)).base.base,
                        op as *const OperationT<StringFromCodePointAtOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_StringIndexOfOp_StringIndexOfOp_ref_usize_ptr_361_a6364(
        this: *mut Self,
        op: *const StringIndexOfOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StringIndexOfOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_StringIndexOfOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<StringIndexOfOp>::turboshaft_opcode_955ad }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<StringIndexOfOp>::EqualsForGVN_OperationT_StringIndexOfOp_ref(
                        &raw const (*Operation::Cast_const::<StringIndexOfOp>(entry_op)).base.base,
                        op as *const OperationT<StringIndexOfOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_StringLengthOp_StringLengthOp_ref_usize_ptr_361_e07bb(
        this: *mut Self,
        op: *const StringLengthOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StringLengthOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_StringLengthOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<StringLengthOp>::turboshaft_opcode_925b8 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<StringLengthOp>::EqualsForGVN_OperationT_StringLengthOp_ref(
                        &raw const (*Operation::Cast_const::<StringLengthOp>(entry_op)).base.base,
                        op as *const OperationT<StringLengthOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_StringOrOddballStrictEqualOp_StringOrOddballStrictEqualOp_ref_usize_ptr_361_89a66(
        this: *mut Self,
        op: *const StringOrOddballStrictEqualOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StringOrOddballStrictEqualOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_StringOrOddballStrictEqualOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<StringOrOddballStrictEqualOp>::turboshaft_opcode_aae13 }>(entry_op) && (!same_block_only || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<Assembler_GraphVisitor_f4d1>(this))))) && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch) && OperationT::<StringOrOddballStrictEqualOp>::EqualsForGVN_OperationT_StringOrOddballStrictEqualOp_ref(&raw const (*Operation::Cast_const::<StringOrOddballStrictEqualOp>(entry_op)).base.base, op as *const OperationT<StringOrOddballStrictEqualOp>) {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_StringSliceOp_StringSliceOp_ref_usize_ptr_361_e87f3(
        this: *mut Self,
        op: *const StringSliceOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StringSliceOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_StringSliceOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<StringSliceOp>::turboshaft_opcode_1addb }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<StringSliceOp>::EqualsForGVN_OperationT_StringSliceOp_ref(
                        &raw const (*Operation::Cast_const::<StringSliceOp>(entry_op)).base.base,
                        op as *const OperationT<StringSliceOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_StringSubstringOp_StringSubstringOp_ref_usize_ptr_361_9ff26(
        this: *mut Self,
        op: *const StringSubstringOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StringSubstringOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_StringSubstringOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<StringSubstringOp>::turboshaft_opcode_fcb53 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<StringSubstringOp>::EqualsForGVN_OperationT_StringSubstringOp_ref(
                        &raw const (*Operation::Cast_const::<StringSubstringOp>(entry_op)).base.base,
                        op as *const OperationT<StringSubstringOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_StructAtomicRMWOp_StructAtomicRMWOp_ref_usize_ptr_361_83634(
        this: *mut Self,
        op: *const StructAtomicRMWOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StructAtomicRMWOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_StructAtomicRMWOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<StructAtomicRMWOp>::turboshaft_opcode_6fbd4 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<StructAtomicRMWOp>::EqualsForGVN_OperationT_StructAtomicRMWOp_ref(
                        Operation::Cast_const::<StructAtomicRMWOp>(entry_op) as *const OperationT<StructAtomicRMWOp>,
                        op as *const OperationT<StructAtomicRMWOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_StructGetOp_StructGetOp_ref_usize_ptr_361_75862(
        this: *mut Self,
        op: *const StructGetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StructGetOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_StructGetOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<StructGetOp>::turboshaft_opcode_9be3e }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<StructGetOp>::EqualsForGVN_OperationT_StructGetOp_ref(
                        Operation::Cast_const::<StructGetOp>(entry_op) as *const OperationT<StructGetOp>,
                        op as *const OperationT<StructGetOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_StructSetOp_StructSetOp_ref_usize_ptr_361_8b631(
        this: *mut Self,
        op: *const StructSetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StructSetOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_StructSetOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<StructSetOp>::turboshaft_opcode_84b99 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<StructSetOp>::EqualsForGVN_OperationT_StructSetOp_ref(
                        Operation::Cast_const::<StructSetOp>(entry_op) as *const OperationT<StructSetOp>,
                        op as *const OperationT<StructSetOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_TaggedBitcastOp_TaggedBitcastOp_ref_usize_ptr_361_cac70(
        this: *mut Self,
        op: *const TaggedBitcastOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_TaggedBitcastOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_TaggedBitcastOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<TaggedBitcastOp>::turboshaft_opcode_08d20 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<TaggedBitcastOp>::EqualsForGVN_OperationT_TaggedBitcastOp_ref(
                        &raw const (*Operation::Cast_const::<TaggedBitcastOp>(entry_op)).base.base,
                        op as *const OperationT<TaggedBitcastOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_TransitionAndStoreArrayElementOp_TransitionAndStoreArrayElementOp_ref_usize_ptr__6f2ff(
        this: *mut Self,
        op: *const TransitionAndStoreArrayElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_TransitionAndStoreArrayElementOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_TransitionAndStoreArrayElementOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<TransitionAndStoreArrayElementOp>::turboshaft_opcode_489f8 }>(entry_op) && (!same_block_only || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<Assembler_GraphVisitor_f4d1>(this))))) && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch) && OperationT::<TransitionAndStoreArrayElementOp>::EqualsForGVN_OperationT_TransitionAndStoreArrayElementOp_ref(&raw const (*Operation::Cast_const::<TransitionAndStoreArrayElementOp>(entry_op)).base.base, op as *const OperationT<TransitionAndStoreArrayElementOp>) {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_TransitionElementsKindOp_TransitionElementsKindOp_ref_usize_ptr_361_d9183(
        this: *mut Self,
        op: *const TransitionElementsKindOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_TransitionElementsKindOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_TransitionElementsKindOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<TransitionElementsKindOp>::turboshaft_opcode_2bec3 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<TransitionElementsKindOp>::EqualsForGVN_OperationT_TransitionElementsKindOp_ref(
                        &raw const (*Operation::Cast_const::<TransitionElementsKindOp>(entry_op)).base.base,
                        op as *const OperationT<TransitionElementsKindOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_4a27(
        this: *mut Self,
        op: *const TransitionElementsKindOrCheckMapOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_TransitionElementsKindOrCheckMapOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_TransitionElementsKindOrCheckMapOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<TransitionElementsKindOrCheckMapOp>::turboshaft_opcode_0c46b },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<TransitionElementsKindOrCheckMapOp>::EqualsForGVN_OperationT_f9dd_ref(
                        &raw const (*Operation::Cast_const::<TransitionElementsKindOrCheckMapOp>(entry_op)).base.base,
                        op as *const OperationT<TransitionElementsKindOrCheckMapOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_TrapIfOp_TrapIfOp_ref_usize_ptr_361_3a508(
        this: *mut Self,
        op: *const TrapIfOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_TrapIfOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_TrapIfOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<TrapIfOp>::turboshaft_opcode_4498f }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<TrapIfOp>::EqualsForGVN_OperationT_TrapIfOp_ref(
                        Operation::Cast_const::<TrapIfOp>(entry_op) as *const OperationT<TrapIfOp>,
                        op as *const OperationT<TrapIfOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_TruncateJSPrimitiveToUntaggedOp_TruncateJSPrimitiveToUntaggedOp_ref_usize_ptr_3_61cc6(
        this: *mut Self,
        op: *const TruncateJSPrimitiveToUntaggedOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_TruncateJSPrimitiveToUntaggedOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_TruncateJSPrimitiveToUntaggedOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<TruncateJSPrimitiveToUntaggedOp>::turboshaft_opcode_513ef }>(entry_op) && (!same_block_only || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<Assembler_GraphVisitor_f4d1>(this))))) && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch) && OperationT::<TruncateJSPrimitiveToUntaggedOp>::EqualsForGVN_OperationT_TruncateJSPrimitiveToUntaggedOp_ref(&raw const (*Operation::Cast_const::<TruncateJSPrimitiveToUntaggedOp>(entry_op)).base.base, op as *const OperationT<TruncateJSPrimitiveToUntaggedOp>) {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_df09(
        this: *mut Self,
        op: *const TruncateJSPrimitiveToWord32OrDeoptOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_TruncateJSPrimitiveToWord32OrDeoptOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_TruncateJSPrimitiveToWord32OrDeoptOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<TruncateJSPrimitiveToWord32OrDeoptOp>::turboshaft_opcode_56974 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<TruncateJSPrimitiveToWord32OrDeoptOp>::EqualsForGVN_OperationT_8435_ref(
                        &raw const (*Operation::Cast_const::<TruncateJSPrimitiveToWord32OrDeoptOp>(entry_op)).base.base,
                        op as *const OperationT<TruncateJSPrimitiveToWord32OrDeoptOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_TryChangeOp_TryChangeOp_ref_usize_ptr_361_aff01(
        this: *mut Self,
        op: *const TryChangeOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_TryChangeOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_TryChangeOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<TryChangeOp>::turboshaft_opcode_5cd88 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<TryChangeOp>::EqualsForGVN_OperationT_TryChangeOp_ref(
                        &raw const (*Operation::Cast_const::<TryChangeOp>(entry_op)).base.base,
                        op as *const OperationT<TryChangeOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_TypedArrayLengthOp_TypedArrayLengthOp_ref_usize_ptr_361_07b9e(
        this: *mut Self,
        op: *const TypedArrayLengthOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_TypedArrayLengthOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_TypedArrayLengthOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<TypedArrayLengthOp>::turboshaft_opcode_144f8 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<TypedArrayLengthOp>::EqualsForGVN_OperationT_TypedArrayLengthOp_ref(
                        &raw const (*Operation::Cast_const::<TypedArrayLengthOp>(entry_op)).base.base,
                        op as *const OperationT<TypedArrayLengthOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_WasmAllocateArrayOp_WasmAllocateArrayOp_ref_usize_ptr_361_fd3af(
        this: *mut Self,
        op: *const WasmAllocateArrayOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WasmAllocateArrayOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_WasmAllocateArrayOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<WasmAllocateArrayOp>::turboshaft_opcode_de465 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<WasmAllocateArrayOp>::EqualsForGVN_OperationT_WasmAllocateArrayOp_ref(
                        &raw const (*Operation::Cast_const::<WasmAllocateArrayOp>(entry_op)).base.base,
                        op as *const OperationT<WasmAllocateArrayOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_WasmAllocateStructOp_WasmAllocateStructOp_ref_usize_ptr_361_2430b(
        this: *mut Self,
        op: *const WasmAllocateStructOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WasmAllocateStructOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_WasmAllocateStructOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<WasmAllocateStructOp>::turboshaft_opcode_40f4f },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<WasmAllocateStructOp>::EqualsForGVN_OperationT_WasmAllocateStructOp_ref(
                        &raw const (*Operation::Cast_const::<WasmAllocateStructOp>(entry_op)).base.base,
                        op as *const OperationT<WasmAllocateStructOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_WasmFXArgBufferOp_WasmFXArgBufferOp_ref_usize_ptr_361_3fd85(
        this: *mut Self,
        op: *const WasmFXArgBufferOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WasmFXArgBufferOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_WasmFXArgBufferOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<WasmFXArgBufferOp>::turboshaft_opcode_a7282 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<WasmFXArgBufferOp>::EqualsForGVN_OperationT_WasmFXArgBufferOp_ref(
                        &raw const (*Operation::Cast_const::<WasmFXArgBufferOp>(entry_op)).base.base,
                        op as *const OperationT<WasmFXArgBufferOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_WasmIncCoverageCounterOp_WasmIncCoverageCounterOp_ref_usize_ptr_361_df225(
        this: *mut Self,
        op: *const WasmIncCoverageCounterOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WasmIncCoverageCounterOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_WasmIncCoverageCounterOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<WasmIncCoverageCounterOp>::turboshaft_opcode_02914 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<WasmIncCoverageCounterOp>::EqualsForGVN_OperationT_WasmIncCoverageCounterOp_ref(
                        &raw const (*Operation::Cast_const::<WasmIncCoverageCounterOp>(entry_op)).base.base,
                        op as *const OperationT<WasmIncCoverageCounterOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_WasmRefFuncOp_WasmRefFuncOp_ref_usize_ptr_361_52d2f(
        this: *mut Self,
        op: *const WasmRefFuncOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WasmRefFuncOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_WasmRefFuncOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<WasmRefFuncOp>::turboshaft_opcode_ebe78 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<WasmRefFuncOp>::EqualsForGVN_OperationT_WasmRefFuncOp_ref(
                        &raw const (*Operation::Cast_const::<WasmRefFuncOp>(entry_op)).base.base,
                        op as *const OperationT<WasmRefFuncOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_WasmStackCheckOp_WasmStackCheckOp_ref_usize_ptr_361_7038c(
        this: *mut Self,
        op: *const WasmStackCheckOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WasmStackCheckOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_WasmStackCheckOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<WasmStackCheckOp>::turboshaft_opcode_0f5fd },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<WasmStackCheckOp>::EqualsForGVN_OperationT_WasmStackCheckOp_ref(
                        &raw const (*Operation::Cast_const::<WasmStackCheckOp>(entry_op)).base.base,
                        op as *const OperationT<WasmStackCheckOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_WasmTypeAnnotationOp_WasmTypeAnnotationOp_ref_usize_ptr_361_77642(
        this: *mut Self,
        op: *const WasmTypeAnnotationOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WasmTypeAnnotationOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_WasmTypeAnnotationOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<WasmTypeAnnotationOp>::turboshaft_opcode_5a80a },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<WasmTypeAnnotationOp>::EqualsForGVN_OperationT_WasmTypeAnnotationOp_ref(
                        &raw const (*Operation::Cast_const::<WasmTypeAnnotationOp>(entry_op)).base.base,
                        op as *const OperationT<WasmTypeAnnotationOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_WasmTypeCastOp_WasmTypeCastOp_ref_usize_ptr_361_eb481(
        this: *mut Self,
        op: *const WasmTypeCastOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WasmTypeCastOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_WasmTypeCastOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<WasmTypeCastOp>::turboshaft_opcode_ffc30 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<WasmTypeCastOp>::EqualsForGVN_OperationT_WasmTypeCastOp_ref(
                        Operation::Cast_const::<WasmTypeCastOp>(entry_op) as *const OperationT<WasmTypeCastOp>,
                        op as *const OperationT<WasmTypeCastOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_WasmTypeCheckOp_WasmTypeCheckOp_ref_usize_ptr_361_522d5(
        this: *mut Self,
        op: *const WasmTypeCheckOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WasmTypeCheckOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_WasmTypeCheckOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<WasmTypeCheckOp>::turboshaft_opcode_d621c }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<WasmTypeCheckOp>::EqualsForGVN_OperationT_WasmTypeCheckOp_ref(
                        Operation::Cast_const::<WasmTypeCheckOp>(entry_op) as *const OperationT<WasmTypeCheckOp>,
                        op as *const OperationT<WasmTypeCheckOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_WeakCollectionGetOp_WeakCollectionGetOp_ref_usize_ptr_361_e0399(
        this: *mut Self,
        op: *const WeakCollectionGetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WeakCollectionGetOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_WeakCollectionGetOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<WeakCollectionGetOp>::turboshaft_opcode_8e689 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<WeakCollectionGetOp>::EqualsForGVN_OperationT_WeakCollectionGetOp_ref(
                        &raw const (*Operation::Cast_const::<WeakCollectionGetOp>(entry_op)).base.base,
                        op as *const OperationT<WeakCollectionGetOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Word32PairBinopOp_Word32PairBinopOp_ref_usize_ptr_361_52cd6(
        this: *mut Self,
        op: *const Word32PairBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Word32PairBinopOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Word32PairBinopOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<Word32PairBinopOp>::turboshaft_opcode_2cd35 },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Word32PairBinopOp>::EqualsForGVN_OperationT_Word32PairBinopOp_ref(
                        &raw const (*Operation::Cast_const::<Word32PairBinopOp>(entry_op)).base.base,
                        op as *const OperationT<Word32PairBinopOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Word64Add3Op_Word64Add3Op_ref_usize_ptr_361_4884f(
        this: *mut Self,
        op: *const Word64Add3Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Word64Add3Op_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Word64Add3Op_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<Word64Add3Op>::turboshaft_opcode_01726 }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Word64Add3Op>::EqualsForGVN_OperationT_Word64Add3Op_ref(
                        &raw const (*Operation::Cast_const::<Word64Add3Op>(entry_op)).base.base,
                        op as *const OperationT<Word64Add3Op>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Word64AddSub128BinopOp_Word64AddSub128BinopOp_ref_usize_ptr_361_1b6b6(
        this: *mut Self,
        op: *const Word64AddSub128BinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Word64AddSub128BinopOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Word64AddSub128BinopOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<Word64AddSub128BinopOp>::turboshaft_opcode_8c3fb },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Word64AddSub128BinopOp>::EqualsForGVN_OperationT_Word64AddSub128BinopOp_ref(
                        &raw const (*Operation::Cast_const::<Word64AddSub128BinopOp>(entry_op)).base.base,
                        op as *const OperationT<Word64AddSub128BinopOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_Word64MulWideOp_Word64MulWideOp_ref_usize_ptr_361_3a960(
        this: *mut Self,
        op: *const Word64MulWideOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Word64MulWideOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_Word64MulWideOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<Word64MulWideOp>::turboshaft_opcode_7d24a }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<Word64MulWideOp>::EqualsForGVN_OperationT_Word64MulWideOp_ref(
                        &raw const (*Operation::Cast_const::<Word64MulWideOp>(entry_op)).base.base,
                        op as *const OperationT<Word64MulWideOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_WordBinopDeoptOnOverflowOp_WordBinopDeoptOnOverflowOp_ref_usize_ptr_361_e42c0(
        this: *mut Self,
        op: *const WordBinopDeoptOnOverflowOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WordBinopDeoptOnOverflowOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_WordBinopDeoptOnOverflowOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<WordBinopDeoptOnOverflowOp>::turboshaft_opcode_787cf },
                >(entry_op)
                    && (!same_block_only
                        || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                            Assembler_GraphVisitor_f4d1,
                        >(
                            this
                        )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<WordBinopDeoptOnOverflowOp>::EqualsForGVN_OperationT_WordBinopDeoptOnOverflowOp_ref(
                        &raw const (*Operation::Cast_const::<WordBinopDeoptOnOverflowOp>(entry_op)).base.base,
                        op as *const OperationT<WordBinopDeoptOnOverflowOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_WordBinopOp_WordBinopOp_ref_usize_ptr_361_213b9(
        this: *mut Self,
        op: *const WordBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WordBinopOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_WordBinopOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<WordBinopOp>::turboshaft_opcode_1c39e }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<WordBinopOp>::EqualsForGVN_OperationT_WordBinopOp_ref(
                        &raw const (*Operation::Cast_const::<WordBinopOp>(entry_op)).base.base,
                        op as *const OperationT<WordBinopOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Find_WordUnaryOp_WordUnaryOp_ref_usize_ptr_361_9043e(
        this: *mut Self,
        op: *const WordUnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WordUnaryOp_ref(this, op);
        let same_block_only = false;
        let hash = Self::ComputeHash_WordUnaryOp_ref(this, op, needs_epoch_check);
        let start_index = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op = Graph::Get(
                    Assembler_GraphVisitor_f4d1::output_graph(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
                    (*entry).value,
                ) as *const Operation;
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<WordUnaryOp>::turboshaft_opcode_cde4f }>(
                    entry_op,
                ) && (!same_block_only
                    || (*entry).block.op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<
                        Assembler_GraphVisitor_f4d1,
                    >(
                        this
                    )))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT::<WordUnaryOp>::EqualsForGVN_OperationT_WordUnaryOp_ref(
                        &raw const (*Operation::Cast_const::<WordUnaryOp>(entry_op)).base.base,
                        op as *const OperationT<WordUnaryOp>,
                    )
                {
                    return entry;
                }
            }
            // Making sure that we don't have an infinite loop.
            i = Self::NextEntryIndex(this, i);
        }
    }

    /// If the table is too full, double its size and re-insert the old entries.
    #[inline]
    pub unsafe fn turboshaft_RehashIfNeeded_b1da3(this: *mut Self) {
        if (*this).table_.size().wrapping_sub((*this).table_.size() / 4) > (*this).entry_count_ {
            return;
        }
        (*this).table_ = Zone::internal_NewVector_usize_133_040bd::<AssemblerOpInterface<ReducerBase<GraphEmitter_dc67>>>(
            Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm::<Assembler_GraphVisitor_f4d1>(this)),
            (*this).table_.size().wrapping_mul(2),
        );
        let new_table = (*this).table_;
        (*this).mask_ = (*this).table_.size().wrapping_sub(1);
        let mask = (*this).mask_;
        let mut depth_idx: usize = 0;
        while depth_idx < ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::size(&raw const (*this).depths_heads_) {
            // It's important to fill the new hash by inserting data in increasing
            // depth order, in order to avoid holes when later calling
            // ClearCurrentDepthEntries. Consider for instance:
            //
            //  ---+------+------+------+----
            //     |  a1  |  a2  |  a3  |
            //  ---+------+------+------+----
            //
            // Where a1, a2 and a3 have the same hash. By construction, we know that
            // depth(a1) <= depth(a2) <= depth(a3). If, when re-hashing, we were to
            // insert them in another order, say:
            //
            //  ---+------+------+------+----
            //     |  a3  |  a1  |  a2  |
            //  ---+------+------+------+----
            //
            // Then, when we'll call ClearCurrentDepthEntries to remove entries from
            // a3's depth, we'll get this:
            //
            //  ---+------+------+------+----
            //     | null |  a1  |  a2  |
            //  ---+------+------+------+----
            //
            // And, when looking if a1 is in the hash, we'd find a "null" where we
            // expect it, and assume that it's not present. If, instead, we always
            // conserve the increasing depth order, then when removing a3, we'd get:
            //
            //  ---+------+------+------+----
            //     |  a1  |  a2  | null |
            //  ---+------+------+------+----
            //
            // Where we can still find a1 and a2.
            let mut entry = *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::op_index(
                &raw mut (*this).depths_heads_,
                depth_idx,
            );
            *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::op_index(&raw mut (*this).depths_heads_, depth_idx) =
                std::ptr::null_mut::<ValueNumberingReducer_c194_Entry>();
            while !entry.is_null() {
                let mut i = (*entry).hash & mask;
                loop {
                    if (*new_table.op_index(i)).hash == 0 {
                        ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_c9ca7(
                            new_table.op_index(i),
                            entry,
                        );
                        let next_entry = (*entry).depth_neighboring_entry;
                        (*new_table.op_index(i)).depth_neighboring_entry = *ZoneVector::<
                            *mut ValueNumberingReducer_c194_Entry,
                        >::op_index(
                            &raw mut (*this).depths_heads_, depth_idx
                        );
                        *ZoneVector::<*mut ValueNumberingReducer_c194_Entry>::op_index(
                            &raw mut (*this).depths_heads_,
                            depth_idx,
                        ) = new_table.op_index(i);
                        entry = next_entry;
                        break;
                    }
                    i = Self::NextEntryIndex(this, i);
                }
            }
            depth_idx = depth_idx.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ComputeHash_1_PhiOp_PhiOp_ref_bool_465_99119(
        this: *mut Self,
        op: *const PhiOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT::<PhiOp>::turboshaft_hash_value_HashingStrategy_const_83044(
            op as *const OperationT<PhiOp>,
            hashing_strategy::kDefault,
        );
        hash = fast_hash_combine_BlockIndex_usize(
            Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm::<Assembler_GraphVisitor_f4d1>(this))),
            hash,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }
}
