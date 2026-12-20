// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/value-numbering-reducer.h

use crate::lib::__bit::bit_ceil::bit_ceil_usize;
use crate::src::base::small_vector::SmallVector_Block_ptr_8;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::base::vector::{
    Vector_Case, Vector_OpIndex, Vector_const_OpIndex, Vector_const_RegisterRepresentation, Vector_const_V_Any,
};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, ConvertReceiverMode, CreateArgumentsType, ExternalArrayType,
};
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind, StackCheckKind};
use crate::src::compiler::heap_refs::{NameRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::simplified_operator::{
    ElementsTransition, ElementsTransitionWithMultipleSources, GrowFastElementsMode,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::fast_hash::{fast_hash_combine_BlockIndex_usize, fast_hash_combine_i32_usize};
use crate::src::compiler::turboshaft::graph::{Block, Graph, RandomAccessStackDominatorNode_Block};
use crate::src::compiler::turboshaft::index::{
    BlockIndex, OpIndex, OptionalOpIndex, OptionalV_LazyFrameState, V_Any, V_CallTarget, V_Context, V_FixedArray,
    V_LazyFrameState, V_Object, V_Word32,
};
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AllocateOp, AnyConvertExternOp, ArgumentsLengthOp, ArgumentsLengthOp_Kind, ArrayAtomicRMWOp,
    ArrayGetOp, ArrayLengthOp, ArraySetOp, ArraySetOp_Kind, AssertNotNullOp, AssumeMapOp, AtomicRMWOp,
    AtomicRMWOp_BinOp, AtomicWord32PairOp, AtomicWord32PairOp_Kind, BigIntBinopOp, BigIntBinopOp_Kind,
    BigIntComparisonOp, BigIntComparisonOp_Kind, BigIntUnaryOp, BigIntUnaryOp_Kind, BitcastWord32PairToFloat64Op,
    BranchOp, CallOp, CatchBlockBeginOp, ChangeOp, ChangeOp_Assumption, ChangeOp_Kind, ChangeOrDeoptOp,
    ChangeOrDeoptOp_Kind, CheckEqualsInternalizedStringOp, CheckHomomorphicOp, CheckMaglevTypeOp, CheckMapsOp,
    CheckTurboshaftTypeOfOp, CheckedClosureOp, CommentOp, CompareMapsOp, ComparisonOp, ComparisonOp_Kind, ConstantOp,
    ConstantOp_Kind, ConstantOp_Storage, ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToUntaggedOp,
    ConvertJSPrimitiveToUntaggedOp_InputAssumptions, ConvertJSPrimitiveToUntaggedOp_UntaggedKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind, ConvertOp, ConvertOp_Kind, ConvertUntaggedToJSPrimitiveOp,
    ConvertUntaggedToJSPrimitiveOp_InputInterpretation, ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
    ConvertWordToSmiOrDeoptOp, ConvertWordToSmiOrDeoptOp_InputInterpretation, DeadOp, DebugBreakOp, DebugPrintOp,
    DeoptimizeIfOp, DeoptimizeOp, DoubleArrayMinMaxOp, DoubleArrayMinMaxOp_Kind, EnsureWritableFastElementsOp,
    ExternConvertAnyOp, FastApiCallOp, FastApiCallParameters, FindOrderedHashEntryOp, FindOrderedHashEntryOp_Kind,
    Float64SameValueOp, FloatBinopOp, FloatBinopOp_Kind, FloatIsOp, FloatUnaryOp, FloatUnaryOp_Kind, FrameConstantOp,
    FrameConstantOp_Kind, FrameStateOp, GenericBinopOp, GenericBinopOp_Kind, GenericUnopOp, GenericUnopOp_Kind,
    GetContinuationPreservedEmbedderDataOp, GlobalGetOp, GlobalSetOp, GotoOp, IsNullOp, IsRootConstantOp,
    JSStackCheckOp, JSStackCheckOp_Kind, LoadDataViewElementOp, LoadDictionaryFieldOp, LoadExternalPointerOp,
    LoadFieldByIndexOp, LoadMessageOp, LoadOp, LoadOp_Kind, LoadRootRegisterOp, LoadStackArgumentOp,
    LoadStackPointerOp, LoadTrustedPointerOp, LoadTypedElementOp, MajorGCForCompilerTestingOp, MakeTupleOp,
    MaybeGrowFastElementsOp, MemoryBarrierOp, MemoryCopyOp, MemoryFillOp, NewArgumentsElementsOp, NewArrayOp,
    NewArrayOp_Kind, NewConsStringOp, NullOp, NumericKind, ObjectIsNumericValueOp, ObjectIsOp,
    ObjectIsOp_InputAssumptions, ObjectIsOp_Kind, OpEffects, Operation, OperationT_83b8, OperationT_8435,
    OperationT_AbortCSADcheckOp, OperationT_AllocateOp, OperationT_AnyConvertExternOp, OperationT_ArgumentsLengthOp,
    OperationT_ArrayAtomicRMWOp, OperationT_ArrayGetOp, OperationT_ArrayLengthOp, OperationT_ArraySetOp,
    OperationT_AssertNotNullOp, OperationT_AssumeMapOp, OperationT_AtomicRMWOp, OperationT_AtomicWord32PairOp,
    OperationT_BigIntBinopOp, OperationT_BigIntComparisonOp, OperationT_BigIntUnaryOp,
    OperationT_BitcastWord32PairToFloat64Op, OperationT_BranchOp, OperationT_CallOp, OperationT_CatchBlockBeginOp,
    OperationT_ChangeOp, OperationT_ChangeOrDeoptOp, OperationT_CheckEqualsInternalizedStringOp,
    OperationT_CheckHomomorphicOp, OperationT_CheckMaglevTypeOp, OperationT_CheckMapsOp,
    OperationT_CheckTurboshaftTypeOfOp, OperationT_CheckedClosureOp, OperationT_CommentOp, OperationT_CompareMapsOp,
    OperationT_ComparisonOp, OperationT_ConstantOp, OperationT_ConvertJSPrimitiveToObjectOp,
    OperationT_ConvertJSPrimitiveToUntaggedOp, OperationT_ConvertOp, OperationT_ConvertUntaggedToJSPrimitiveOp,
    OperationT_ConvertWordToSmiOrDeoptOp, OperationT_DeadOp, OperationT_DebugBreakOp, OperationT_DebugPrintOp,
    OperationT_DeoptimizeIfOp, OperationT_DeoptimizeOp, OperationT_DoubleArrayMinMaxOp,
    OperationT_EnsureWritableFastElementsOp, OperationT_ExternConvertAnyOp, OperationT_FastApiCallOp,
    OperationT_FindOrderedHashEntryOp, OperationT_Float64SameValueOp, OperationT_FloatBinopOp, OperationT_FloatIsOp,
    OperationT_FloatUnaryOp, OperationT_FrameConstantOp, OperationT_FrameStateOp, OperationT_GenericBinopOp,
    OperationT_GenericUnopOp, OperationT_GlobalGetOp, OperationT_GlobalSetOp, OperationT_GotoOp, OperationT_IsNullOp,
    OperationT_IsRootConstantOp, OperationT_JSStackCheckOp, OperationT_LoadDataViewElementOp,
    OperationT_LoadDictionaryFieldOp, OperationT_LoadExternalPointerOp, OperationT_LoadFieldByIndexOp,
    OperationT_LoadMessageOp, OperationT_LoadOp, OperationT_LoadRootRegisterOp, OperationT_LoadStackArgumentOp,
    OperationT_LoadStackPointerOp, OperationT_LoadTrustedPointerOp, OperationT_LoadTypedElementOp,
    OperationT_MajorGCForCompilerTestingOp, OperationT_MakeTupleOp, OperationT_MaybeGrowFastElementsOp,
    OperationT_MemoryBarrierOp, OperationT_MemoryCopyOp, OperationT_MemoryFillOp, OperationT_NewArgumentsElementsOp,
    OperationT_NewArrayOp, OperationT_NewConsStringOp, OperationT_NullOp, OperationT_ObjectIsNumericValueOp,
    OperationT_ObjectIsOp, OperationT_OsrValueOp, OperationT_OverflowCheckedBinopOp, OperationT_OverflowCheckedUnaryOp,
    OperationT_ParameterOp, OperationT_PauseOp, OperationT_PendingLoopPhiOp, OperationT_PhiOp,
    OperationT_PrepareForLoopOp, OperationT_ProcessWasmArgumentOp, OperationT_ProjectionOp, OperationT_RetainOp,
    OperationT_ReturnOp, OperationT_RootConstantOp, OperationT_RttCanonOp, OperationT_RuntimeAbortOp,
    OperationT_SameValueOp, OperationT_SelectOp, OperationT_SetStackPointerOp, OperationT_ShiftOp,
    OperationT_Simd128BinopOp, OperationT_Simd128ConstantOp, OperationT_Simd128ExtractLaneOp,
    OperationT_Simd128LaneMemoryOp, OperationT_Simd128LoadPairDeinterleaveOp, OperationT_Simd128LoadTransformOp,
    OperationT_Simd128MoveLaneOp, OperationT_Simd128ReduceOp, OperationT_Simd128ReplaceLaneOp,
    OperationT_Simd128ShiftOp, OperationT_Simd128ShuffleOp, OperationT_Simd128SplatOp, OperationT_Simd128TernaryOp,
    OperationT_Simd128TestOp, OperationT_Simd128UnaryOp, OperationT_Simd256BinopOp, OperationT_Simd256ConstantOp,
    OperationT_Simd256Extract128LaneOp, OperationT_Simd256LoadTransformOp, OperationT_Simd256ShiftOp,
    OperationT_Simd256ShufdOp, OperationT_Simd256ShufpsOp, OperationT_Simd256SplatOp, OperationT_Simd256TernaryOp,
    OperationT_Simd256UnaryOp, OperationT_Simd256UnpackOp, OperationT_SimdPack128To256Op,
    OperationT_StackPointerGreaterThanOp, OperationT_StackSlotOp, OperationT_StaticAssertOp,
    OperationT_StoreDataViewElementOp, OperationT_StoreMessageOp, OperationT_StoreOp, OperationT_StoreTypedElementOp,
    OperationT_StringAsWtf16Op, OperationT_StringAtOp, OperationT_StringComparisonOp, OperationT_StringConcatOp,
    OperationT_StringFromCodePointAtOp, OperationT_StringIndexOfOp, OperationT_StringLengthOp,
    OperationT_StringLocaleCompareIntlOp, OperationT_StringOrOddballStrictEqualOp,
    OperationT_StringPrepareForGetCodeUnitOp, OperationT_StringSliceOp, OperationT_StringSubstringOp,
    OperationT_StringToCaseIntlOp, OperationT_StructAtomicRMWOp, OperationT_StructGetOp, OperationT_StructSetOp,
    OperationT_SwitchOp, OperationT_TaggedBitcastOp, OperationT_TailCallOp, OperationT_ToNumberOrNumericOp,
    OperationT_TransitionAndStoreArrayElementOp, OperationT_TransitionElementsKindOp, OperationT_TrapIfOp,
    OperationT_TruncateJSPrimitiveToUntaggedOp, OperationT_TryChangeOp, OperationT_TypedArrayLengthOp,
    OperationT_UnreachableOp, OperationT_WasmAllocateArrayOp, OperationT_WasmAllocateStructOp,
    OperationT_WasmFXArgBufferOp, OperationT_WasmIncCoverageCounterOp, OperationT_WasmRefFuncOp,
    OperationT_WasmStackCheckOp, OperationT_WasmTrapOp, OperationT_WasmTypeAnnotationOp, OperationT_WasmTypeCastOp,
    OperationT_WasmTypeCheckOp, OperationT_WeakCollectionGetOp, OperationT_Word32PairBinopOp, OperationT_Word64Add3Op,
    OperationT_Word64AddSub128BinopOp, OperationT_Word64MulWideOp, OperationT_WordBinopDeoptOnOverflowOp,
    OperationT_WordBinopOp, OperationT_WordUnaryOp, OperationT_b460, OperationT_ce60, OperationT_f9dd, OsrValueOp,
    OverflowCheckedBinopOp, OverflowCheckedBinopOp_Kind, OverflowCheckedUnaryOp, OverflowCheckedUnaryOp_Kind,
    ParameterOp, PauseOp, PendingLoopPhiOp, PhiOp, PrepareForLoopOp, ProcessWasmArgumentOp, ProjectionOp, RetainOp,
    ReturnOp, RootConstantOp, RttCanonOp, RuntimeAbortOp, SameValueOp, SameValueOp_Mode, SelectOp,
    SelectOp_Implementation, SetContinuationPreservedEmbedderDataOp, SetStackPointerOp, ShiftOp, ShiftOp_Kind,
    Simd128BinopOp, Simd128BinopOp_Kind, Simd128ConstantOp, Simd128ExtractLaneOp, Simd128ExtractLaneOp_Kind,
    Simd128LaneMemoryOp, Simd128LaneMemoryOp_LaneKind, Simd128LaneMemoryOp_Mode, Simd128LoadPairDeinterleaveOp,
    Simd128LoadPairDeinterleaveOp_Kind, Simd128LoadTransformOp, Simd128LoadTransformOp_TransformKind,
    Simd128MoveLaneOp, Simd128ReduceOp, Simd128ReduceOp_Kind, Simd128ReplaceLaneOp, Simd128ReplaceLaneOp_Kind,
    Simd128ShiftOp, Simd128ShiftOp_Kind, Simd128ShuffleOp, Simd128ShuffleOp_Kind, Simd128SplatOp, Simd128SplatOp_Kind,
    Simd128TernaryOp, Simd128TernaryOp_Kind, Simd128TestOp, Simd128TestOp_Kind, Simd128UnaryOp, Simd128UnaryOp_Kind,
    Simd256BinopOp, Simd256BinopOp_Kind, Simd256ConstantOp, Simd256Extract128LaneOp, Simd256LoadTransformOp,
    Simd256LoadTransformOp_TransformKind, Simd256ShiftOp, Simd256ShiftOp_Kind, Simd256ShufdOp, Simd256ShufpsOp,
    Simd256SplatOp, Simd256SplatOp_Kind, Simd256TernaryOp, Simd256TernaryOp_Kind, Simd256UnaryOp, Simd256UnaryOp_Kind,
    Simd256UnpackOp, Simd256UnpackOp_Kind, SimdPack128To256Op, StackPointerGreaterThanOp, StackSlotOp, StaticAssertOp,
    StoreDataViewElementOp, StoreMessageOp, StoreOp, StoreTypedElementOp, StringAsWtf16Op, StringAtOp, StringAtOp_Kind,
    StringComparisonOp, StringComparisonOp_Kind, StringConcatOp, StringFromCodePointAtOp, StringIndexOfOp,
    StringLengthOp, StringLocaleCompareIntlOp, StringOrOddballStrictEqualOp, StringPrepareForGetCodeUnitOp,
    StringSliceOp, StringSubstringOp, StringToCaseIntlOp, StringToCaseIntlOp_Kind, StructAtomicRMWOp, StructGetOp,
    StructSetOp, StructSetOp_Kind, SwitchOp, TSCallDescriptor, TaggedBitcastOp, TaggedBitcastOp_Kind, TailCallOp,
    ToNumberOrNumericOp, TransitionAndStoreArrayElementOp, TransitionAndStoreArrayElementOp_Kind,
    TransitionElementsKindOp, TransitionElementsKindOrCheckMapOp, TrapIfOp, TruncateJSPrimitiveToUntaggedOp,
    TruncateJSPrimitiveToUntaggedOp_InputAssumptions, TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
    TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TryChangeOp_Kind, TypedArrayLengthOp, UnreachableOp,
    WasmAllocateArrayOp, WasmAllocateStructOp, WasmFXArgBufferOp, WasmIncCoverageCounterOp, WasmRefFuncOp,
    WasmStackCheckOp, WasmTrapOp, WasmTypeAnnotationOp, WasmTypeCastOp, WasmTypeCheckOp, WeakCollectionGetOp,
    Word32PairBinopOp, Word32PairBinopOp_Kind, Word64Add3Op, Word64AddSub128BinopOp, Word64AddSub128BinopOp_Kind,
    Word64MulWideOp, Word64MulWideOp_Kind, WordBinopDeoptOnOverflowOp, WordBinopDeoptOnOverflowOp_Kind, WordBinopOp,
    WordBinopOp_Kind, WordUnaryOp, WordUnaryOp_Kind, hashing_strategy,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::{GrowingBlockSidetable_i32, GrowingSidetable_i32_BlockIndex};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::turboshaft::value_numbering_reducer::{DisableValueNumbering, ScopeCounter};
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::flags::CheckMapsFlags;
use crate::src::copies::include::v8_internal::{ExternalPointerTagRange, TrustedPointerTagRange};
use crate::src::copies::lib::__optional::optional::{optional_AtomicMemoryOrder, optional_OpEffects};
use crate::src::copies::lib::array::{array_u8_16, array_u8_32};
use crate::src::handles::handles::Handle_FeedbackCell;
use crate::src::handles::maybe_handles::MaybeHandle_Map;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object_Conversion;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_module::WasmGlobal;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef;
use crate::src::zone::zone_containers::ZoneVector_Block_ptr;
use crate::test_::unittests::copies::src::base::vector::base_Vector_Entry_95733;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_ae08, Assembler_GraphVisitor_f4d1, GraphEmitter_dc67, ReducerBase_a1fc,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer_aef3;
use crate::test_::unittests::copies::src::zone::zone_containers::internal_ZoneVector_Entry_ptr_8392b;
use std::mem::offset_of;

impl DisableValueNumbering {
    #[inline]
    pub unsafe fn new_1d3c(reducer: *mut DuplicationOptimizationReducer_aef3) -> Self {
        Self { scopes_: std::ptr::null_mut::<ScopeCounter>() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducer_c194 {
    pub base: AssemblerOpInterface_ae08,
    pub dominator_path_: ZoneVector_Block_ptr,
    pub table_: base_Vector_Entry_95733,
    pub mask_: usize,
    pub entry_count_: usize,
    pub depths_heads_: internal_ZoneVector_Entry_ptr_8392b,
    pub disabled_scope_: ScopeCounter,
    pub current_epoch_: i32,
    pub current_block_: *mut Block,
    pub block_end_epochs_: GrowingBlockSidetable_i32,
}

impl ValueNumberingReducer_c194 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AssemblerOpInterface_ae08::dtor(this as *mut AssemblerOpInterface_ae08); }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_f4d1 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_f4d1
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AssemblerOpInterface_ae08::ctor(this as *mut AssemblerOpInterface_ae08);
        (*this).dominator_path_ = ZoneVector_Block_ptr::new(Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm(this)));
        (*this).table_ = Zone::internal_NewVector_Entry_Entry_array_usize_133_60df6(
            Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm(this)),
            bit_ceil_usize(
                ((Graph::op_id_capacity(Assembler_GraphVisitor_f4d1::input_graph(Self::Asm(this))) / 2) as usize)
                    .max(128),
            ),
        );
        (*this).mask_ = (*this).table_.size().wrapping_sub(1);
        (*this).entry_count_ = 0;
        (*this).depths_heads_ =
            internal_ZoneVector_Entry_ptr_8392b::new(Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm(this)));
        (*this).disabled_scope_ = ScopeCounter::new();
        (*this).current_epoch_ = 0;
        (*this).current_block_ = std::ptr::null_mut::<Block>();
        (*this).block_end_epochs_ =
            GrowingBlockSidetable_i32::new(Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn ReduceAbortCSADcheck_OpIndex(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceAbortCSADcheck_OpIndex(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_AbortCSADcheckOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_AbortCSADcheckOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceAllocate_OpIndex_779e(
        this: *mut Self,
        args: OpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceAllocate_OpIndex_d744(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::UpdateEpoch_AllocateOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_AllocateOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceAnyConvertExtern_OpIndex_SharedFlag_bool(
        this: *mut Self,
        args: OpIndex,
        args_2: SharedFlag,
        args_3: bool,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceAnyConvertExtern_OpIndex_SharedFlag_bool(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_AnyConvertExternOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_AnyConvertExternOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceArgumentsLength_Kind_i32(
        this: *mut Self,
        args: ArgumentsLengthOp_Kind,
        args_2: i32,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceArgumentsLength_Kind_i32(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_ArgumentsLengthOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ArgumentsLengthOp(this, result)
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
        args_7: SharedFlag,
        args_8: AtomicMemoryOrder,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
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
        Self::UpdateEpoch_ArrayAtomicRMWOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ArrayAtomicRMWOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceArrayGet_OpIndex_OpIndex_937d(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
        args_4: bool,
        args_5: optional_AtomicMemoryOrder,
        args_6: SharedFlag,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceArrayGet_OpIndex_OpIndex_ef00(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::UpdateEpoch_ArrayGetOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ArrayGetOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceArrayLength_OpIndex_b652(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: SharedFlag,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceArrayLength_OpIndex_c3f5(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_ArrayLengthOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ArrayLengthOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceArraySet_OpIndex_OpIndex_b9f4(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ValueType,
        args_5: SharedFlag,
        args_6: optional_AtomicMemoryOrder,
        args_7: WriteBarrierKind,
        args_8: ArraySetOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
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
        Self::UpdateEpoch_ArraySetOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ArraySetOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceAssertNotNull_OpIndex_0430(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceAssertNotNull_OpIndex_1185(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_AssertNotNullOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_AssertNotNullOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceAssumeMap_OpIndex_ZoneCompactSet_MapRef(
        this: *mut Self,
        args: OpIndex,
        args_2: ZoneCompactSet_MapRef,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceAssumeMap_OpIndex_ZoneCompactSet_MapRef(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::UpdateEpoch_AssumeMapOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_AssumeMapOp(this, result)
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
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
        Self::UpdateEpoch_AtomicRMWOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_AtomicRMWOp(this, result)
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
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
        Self::UpdateEpoch_AtomicWord32PairOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_AtomicWord32PairOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceBigIntBinop_OpIndex_OpIndex_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceBigIntBinop_OpIndex_OpIndex_OpIndex_Kind(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_BigIntBinopOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_BigIntBinopOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceBigIntComparison_OpIndex_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: BigIntComparisonOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceBigIntComparison_OpIndex_OpIndex_Kind(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_BigIntComparisonOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_BigIntComparisonOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceBigIntUnary_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: BigIntUnaryOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceBigIntUnary_OpIndex_Kind(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_BigIntUnaryOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_BigIntUnaryOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceBitcastWord32PairToFloat64_OpIndex_OpIndex(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceBitcastWord32PairToFloat64_OpIndex_OpIndex(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::UpdateEpoch_BitcastWord32PairToFloat64Op(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_BitcastWord32PairToFloat64Op(this, result)
    }

    #[inline]
    pub unsafe fn ReduceBranch_V_Word32_3700(
        this: *mut Self,
        args: V_Word32,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = ReducerBase_a1fc::ReduceBranch(this as *mut ReducerBase_a1fc, args, args_2, args_3, args_4).base;
        Self::UpdateEpoch_BranchOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceCall_V_CallTarget_42c9(
        this: *mut Self,
        args: V_CallTarget,
        args_2: OptionalV_LazyFrameState,
        args_3: Vector_OpIndex,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = ReducerBase_a1fc::ReduceCall(
            this as *mut ReducerBase_a1fc,
            args,
            args_2,
            args_3.to_Vector_const_OpIndex_OpIndex(),
            args_4,
            args_5,
        )
        .base;
        Self::UpdateEpoch_CallOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceCatchBlockBegin(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = ReducerBase_a1fc::ReduceCatchBlockBegin(this as *mut ReducerBase_a1fc).base;
        Self::UpdateEpoch_CatchBlockBeginOp(this, next_index);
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceChange_OpIndex_Kind_b90a(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::UpdateEpoch_ChangeOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ChangeOp(this, result)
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceChangeOrDeopt_OpIndex_OpIndex_5665(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::UpdateEpoch_ChangeOrDeoptOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ChangeOrDeoptOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceCheckEqualsInternalizedString_OpIndex_OpIndex_OpIndex(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceCheckEqualsInternalizedString_OpIndex_OpIndex_OpIndex(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_CheckEqualsInternalizedStringOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_CheckEqualsInternalizedStringOp(this, result)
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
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
        Self::UpdateEpoch_CheckHomomorphicOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_CheckHomomorphicOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceCheckMaglevType_OpIndex_NodeType(this: *mut Self, args: OpIndex, args_2: NodeType) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceCheckMaglevType_OpIndex_NodeType(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_CheckMaglevTypeOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_CheckMaglevTypeOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceCheckMaps_OpIndex_OpIndex_148b(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet_MapRef,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceCheckMaps_OpIndex_OpIndex_5d3b(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::UpdateEpoch_CheckMapsOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_CheckMapsOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceCheckTurboshaftTypeOf_OpIndex_5e5a(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceCheckTurboshaftTypeOf_OpIndex_89ce(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_CheckTurboshaftTypeOfOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_CheckTurboshaftTypeOfOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceCheckedClosure_OpIndex_OpIndex_3619(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Handle_FeedbackCell,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceCheckedClosure_OpIndex_OpIndex_049b(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_CheckedClosureOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_CheckedClosureOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceComment_const_i8_ptr(this: *mut Self, args: *const i8) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceComment_const_i8_ptr(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_CommentOp(this, next_index);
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
        args_3: ZoneCompactSet_MapRef,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceCompareMaps_OpIndex_c9b7(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::UpdateEpoch_CompareMapsOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_CompareMapsOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceComparison_OpIndex_OpIndex_ad35(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOp_Kind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceComparison_OpIndex_OpIndex_7b84(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_ComparisonOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ComparisonOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceConstant_Kind_Storage(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ConstantOp_Storage,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceConstant_Kind_Storage(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_ConstantOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ConstantOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceConvert_OpIndex_Kind_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertOp_Kind,
        args_3: ConvertOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceConvert_OpIndex_Kind_Kind(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::UpdateEpoch_ConvertOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ConvertOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceConvertJSPrimitiveToObject_OpIndex_OpIndex_d558(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceConvertJSPrimitiveToObject_OpIndex_OpIndex_dea6(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_ConvertJSPrimitiveToObjectOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ConvertJSPrimitiveToObjectOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceConvertJSPrimitiveToUntagged_OpIndex_7cab(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOp_UntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceConvertJSPrimitiveToUntagged_OpIndex_09f7(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_ConvertJSPrimitiveToUntaggedOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ConvertJSPrimitiveToUntaggedOp(this, result)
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceConvertJSPrimitiveToUntaggedOrDeopt_OpIndex_OpIndex_1d6f(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::UpdateEpoch_3184(this, next_index);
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceConvertUntaggedToJSPrimitive_OpIndex_cff6(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::UpdateEpoch_ConvertUntaggedToJSPrimitiveOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ConvertUntaggedToJSPrimitiveOp(this, result)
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceConvertWordToSmiOrDeopt_OpIndex_OpIndex_7363(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::UpdateEpoch_ConvertWordToSmiOrDeoptOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ConvertWordToSmiOrDeoptOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceDead(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceDead(this as *mut GraphEmitter_dc67);
        Self::UpdateEpoch_DeadOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_DeadOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceDebugBreak(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceDebugBreak(this as *mut GraphEmitter_dc67);
        Self::UpdateEpoch_DebugBreakOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_DebugBreakOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceDebugPrint_OpIndex_a2e4(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceDebugPrint_OpIndex_63a1(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::UpdateEpoch_DebugPrintOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_DebugPrintOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceDeoptimize_OpIndex_b2e0(
        this: *mut Self,
        args: OpIndex,
        args_2: *const DeoptimizeParameters,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceDeoptimize_OpIndex_395a(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_DeoptimizeOp(this, next_index);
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceDeoptimizeIf_OpIndex_OpIndex_113f(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_DeoptimizeIfOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_DeoptimizeIfOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceDoubleArrayMinMax_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: DoubleArrayMinMaxOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceDoubleArrayMinMax_OpIndex_Kind(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_DoubleArrayMinMaxOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_DoubleArrayMinMaxOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceEnsureWritableFastElements_OpIndex_OpIndex(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceEnsureWritableFastElements_OpIndex_OpIndex(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::UpdateEpoch_EnsureWritableFastElementsOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_EnsureWritableFastElementsOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceExternConvertAny_OpIndex_bool(this: *mut Self, args: OpIndex, args_2: bool) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceExternConvertAny_OpIndex_bool(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_ExternConvertAnyOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ExternConvertAnyOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceFastApiCall_V_LazyFrameState_cb01(
        this: *mut Self,
        args: V_LazyFrameState,
        args_2: OpIndex,
        args_3: V_Context,
        args_4: Vector_OpIndex,
        args_5: *const FastApiCallParameters,
        args_6: Vector_const_RegisterRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = ReducerBase_a1fc::ReduceFastApiCall(
            this as *mut ReducerBase_a1fc,
            args,
            V_Object::new_OpIndex(args_2),
            args_3,
            args_4.to_Vector_const_OpIndex_OpIndex(),
            args_5,
            args_6,
        );
        Self::UpdateEpoch_FastApiCallOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceFindOrderedHashEntry_OpIndex_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceFindOrderedHashEntry_OpIndex_OpIndex_Kind(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_FindOrderedHashEntryOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_FindOrderedHashEntryOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceFloat64SameValue_OpIndex_OpIndex(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceFloat64SameValue_OpIndex_OpIndex(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_Float64SameValueOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Float64SameValueOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceFloatBinop_OpIndex_OpIndex_517c(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceFloatBinop_OpIndex_OpIndex_6930(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_FloatBinopOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_FloatBinopOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceFloatIs_OpIndex_cff3(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceFloatIs_OpIndex_7abc(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::UpdateEpoch_FloatIsOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_FloatIsOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceFloatUnary_OpIndex_Kind_FloatRepresentation(
        this: *mut Self,
        args: OpIndex,
        args_2: FloatUnaryOp_Kind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceFloatUnary_OpIndex_Kind_FloatRepresentation(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_FloatUnaryOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_FloatUnaryOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceFrameConstant_Kind(this: *mut Self, args: FrameConstantOp_Kind) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceFrameConstant_Kind(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_FrameConstantOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_FrameConstantOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceFrameState_02b3(
        this: *mut Self,
        args: Vector_const_OpIndex,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceFrameState_cb96(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::UpdateEpoch_FrameStateOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_FrameStateOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceFrameState_Vector_OpIndex_547d(
        this: *mut Self,
        args: Vector_OpIndex,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceFrameState_Vector_OpIndex_b6ad(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_FrameStateOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_FrameStateOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceGenericBinop_OpIndex_OpIndex_53e1(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOp_Kind,
        args_6: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = ReducerBase_a1fc::ReduceGenericBinop_OpIndex_OpIndex_ad1c(
            this as *mut ReducerBase_a1fc,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        )
        .base;
        Self::UpdateEpoch_GenericBinopOp(this, next_index);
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
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = ReducerBase_a1fc::ReduceGenericUnop_OpIndex_OpIndex_a1f9(
            this as *mut ReducerBase_a1fc,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .base;
        Self::UpdateEpoch_GenericUnopOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceGetContinuationPreservedEmbedderData(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceGetContinuationPreservedEmbedderData(this as *mut GraphEmitter_dc67);
        Self::UpdateEpoch_889e(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_2881(this, result)
    }

    #[inline]
    pub unsafe fn ReduceGlobalGet_OpIndex_const_WasmGlobal_ptr(
        this: *mut Self,
        args: OpIndex,
        args_2: *const WasmGlobal,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceGlobalGet_OpIndex_const_WasmGlobal_ptr(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::UpdateEpoch_GlobalGetOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_GlobalGetOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceGlobalSet_OpIndex_OpIndex_1c0b(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const WasmGlobal,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceGlobalSet_OpIndex_OpIndex_98d5(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_GlobalSetOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_GlobalSetOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceGoto_Block_ptr_bool(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = ReducerBase_a1fc::ReduceGoto(this as *mut ReducerBase_a1fc, args, args_2).base;
        Self::UpdateEpoch_GotoOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceIsNull_OpIndex_ValueType(this: *mut Self, args: OpIndex, args_2: ValueType) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceIsNull_OpIndex_ValueType(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_IsNullOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_IsNullOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceIsRootConstant_OpIndex_RootIndex(this: *mut Self, args: OpIndex, args_2: RootIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceIsRootConstant_OpIndex_RootIndex(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_IsRootConstantOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_IsRootConstantOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceJSStackCheck_OpIndex_OptionalOpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceJSStackCheck_OpIndex_OptionalOpIndex_Kind(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_JSStackCheckOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_JSStackCheckOp(this, result)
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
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
        Self::UpdateEpoch_LoadOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_LoadOp(this, result)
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceLoadDataViewElement_OpIndex_OpIndex_813e(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::UpdateEpoch_LoadDataViewElementOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_LoadDataViewElementOp(this, result)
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
        args_9: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = ReducerBase_a1fc::ReduceLoadDictionaryField_OpIndex_OpIndex_050f(
            this as *mut ReducerBase_a1fc,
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
        Self::UpdateEpoch_LoadDictionaryFieldOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceLoadExternalPointer_OpIndex_ExternalPointerTagRange(
        this: *mut Self,
        args: OpIndex,
        args_2: ExternalPointerTagRange,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceLoadExternalPointer_OpIndex_ExternalPointerTagRange(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::UpdateEpoch_LoadExternalPointerOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_LoadExternalPointerOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceLoadFieldByIndex_OpIndex_OpIndex(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceLoadFieldByIndex_OpIndex_OpIndex(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_LoadFieldByIndexOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_LoadFieldByIndexOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceLoadMessage_OpIndex(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceLoadMessage_OpIndex(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_LoadMessageOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_LoadMessageOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceLoadRootRegister(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceLoadRootRegister(this as *mut GraphEmitter_dc67);
        Self::UpdateEpoch_LoadRootRegisterOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_LoadRootRegisterOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceLoadStackArgument_OpIndex_OpIndex(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceLoadStackArgument_OpIndex_OpIndex(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_LoadStackArgumentOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_LoadStackArgumentOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceLoadStackPointer(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceLoadStackPointer(this as *mut GraphEmitter_dc67);
        Self::UpdateEpoch_LoadStackPointerOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_LoadStackPointerOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceLoadTrustedPointer_OpIndex_OpIndex_2536(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOp_Kind,
        args_4: TrustedPointerTagRange,
        args_5: i32,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceLoadTrustedPointer_OpIndex_OpIndex_4674(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::UpdateEpoch_LoadTrustedPointerOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_LoadTrustedPointerOp(this, result)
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceLoadTypedElement_OpIndex_OpIndex_13d6(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::UpdateEpoch_LoadTypedElementOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_LoadTypedElementOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceMajorGCForCompilerTesting(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceMajorGCForCompilerTesting(this as *mut GraphEmitter_dc67);
        Self::UpdateEpoch_MajorGCForCompilerTestingOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_MajorGCForCompilerTestingOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceMakeTuple_Vector_const_V_Any(this: *mut Self, args: Vector_const_V_Any) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceMakeTuple_Vector_const_V_Any(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_MakeTupleOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_MakeTupleOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceMakeTuple_Vector_OpIndex(this: *mut Self, args: Vector_OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceMakeTuple_Vector_OpIndex(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_MakeTupleOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_MakeTupleOp(this, result)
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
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
        Self::UpdateEpoch_MaybeGrowFastElementsOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_MaybeGrowFastElementsOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceMemoryBarrier_AtomicMemoryOrder(this: *mut Self, args: AtomicMemoryOrder) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceMemoryBarrier_AtomicMemoryOrder(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_MemoryBarrierOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_MemoryBarrierOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceMemoryCopy_OpIndex_OpIndex_OpIndex(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceMemoryCopy_OpIndex_OpIndex_OpIndex(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_MemoryCopyOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_MemoryCopyOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceMemoryFill_OpIndex_OpIndex_OpIndex(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceMemoryFill_OpIndex_OpIndex_OpIndex(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_MemoryFillOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_MemoryFillOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceNewArgumentsElements_OpIndex_CreateArgumentsType_i32(
        this: *mut Self,
        args: OpIndex,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceNewArgumentsElements_OpIndex_CreateArgumentsType_i32(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_NewArgumentsElementsOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_NewArgumentsElementsOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceNewArray_OpIndex_Kind_AllocationType(
        this: *mut Self,
        args: OpIndex,
        args_2: NewArrayOp_Kind,
        args_3: AllocationType,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceNewArray_OpIndex_Kind_AllocationType(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_NewArrayOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_NewArrayOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceNewConsString_OpIndex_OpIndex_OpIndex(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceNewConsString_OpIndex_OpIndex_OpIndex(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_NewConsStringOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_NewConsStringOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceNull_ValueType(this: *mut Self, args: ValueType) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceNull_ValueType(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_NullOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_NullOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceObjectIs_OpIndex_Kind_InputAssumptions(
        this: *mut Self,
        args: OpIndex,
        args_2: ObjectIsOp_Kind,
        args_3: ObjectIsOp_InputAssumptions,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceObjectIs_OpIndex_Kind_InputAssumptions(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_ObjectIsOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ObjectIsOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceObjectIsNumericValue_OpIndex_6ab2(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceObjectIsNumericValue_OpIndex_206b(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_ObjectIsNumericValueOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ObjectIsNumericValueOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceOsrValue_i32(this: *mut Self, args: i32) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceOsrValue_i32(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_OsrValueOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_OsrValueOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceOverflowCheckedBinop_OpIndex_OpIndex_85bc(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceOverflowCheckedBinop_OpIndex_OpIndex_9ec6(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_OverflowCheckedBinopOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_OverflowCheckedBinopOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceOverflowCheckedUnary_OpIndex_Kind_WordRepresentation(
        this: *mut Self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceOverflowCheckedUnary_OpIndex_Kind_WordRepresentation(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_OverflowCheckedUnaryOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_OverflowCheckedUnaryOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceParameter_i32_c9b8(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceParameter_i32_5f6b(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::UpdateEpoch_ParameterOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ParameterOp(this, result)
    }

    #[inline]
    pub unsafe fn ReducePause(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReducePause(this as *mut GraphEmitter_dc67);
        Self::UpdateEpoch_PauseOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_PauseOp(this, result)
    }

    #[inline]
    pub unsafe fn ReducePendingLoopPhi_OpIndex_RegisterRepresentation(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = ReducerBase_a1fc::ReducePendingLoopPhi(this as *mut ReducerBase_a1fc, args, args_2);
        Self::UpdateEpoch_PendingLoopPhiOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReducePhi_2189(
        this: *mut Self,
        args: Vector_const_OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = ReducerBase_a1fc::ReducePhi(this as *mut ReducerBase_a1fc, args, args_2);
        Self::UpdateEpoch_PhiOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_PhiOp(this, result)
    }

    #[inline]
    pub unsafe fn ReducePrepareForLoop_OpIndex_FeedbackSource(
        this: *mut Self,
        args: OpIndex,
        args_2: FeedbackSource,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReducePrepareForLoop_OpIndex_FeedbackSource(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::UpdateEpoch_PrepareForLoopOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_PrepareForLoopOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceProcessWasmArgument_OpIndex_OpIndex(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceProcessWasmArgument_OpIndex_OpIndex(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_ProcessWasmArgumentOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ProcessWasmArgumentOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceProjection_V_Any_u16_RegisterRepresentation(
        this: *mut Self,
        args: V_Any,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceProjection_V_Any_u16_RegisterRepresentation(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_ProjectionOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ProjectionOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceRetain_OpIndex(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceRetain_OpIndex(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_RetainOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_RetainOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceReturn_OpIndex_Vector_OpIndex(
        this: *mut Self,
        args: OpIndex,
        args_2: Vector_OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceReturn_OpIndex_Vector_OpIndex(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_ReturnOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceRootConstant_RootIndex(this: *mut Self, args: RootIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceRootConstant_RootIndex(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_RootConstantOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_RootConstantOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceRttCanon_OpIndex_ModuleTypeIndex(
        this: *mut Self,
        args: OpIndex,
        args_2: ModuleTypeIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceRttCanon_OpIndex_ModuleTypeIndex(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_RttCanonOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_RttCanonOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
        this: *mut Self,
        args: V_FixedArray,
        args_2: ModuleTypeIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::UpdateEpoch_RttCanonOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_RttCanonOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceRuntimeAbort_AbortReason(this: *mut Self, args: AbortReason) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceRuntimeAbort_AbortReason(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_RuntimeAbortOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_RuntimeAbortOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSameValue_OpIndex_OpIndex_Mode(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: SameValueOp_Mode,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSameValue_OpIndex_OpIndex_Mode(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_SameValueOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_SameValueOp(this, result)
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSelect_OpIndex_OpIndex_d72f(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::UpdateEpoch_SelectOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_SelectOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSetContinuationPreservedEmbedderData_OpIndex(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceSetContinuationPreservedEmbedderData_OpIndex(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_ad6a(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_32bc(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSetStackPointer_OpIndex(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSetStackPointer_OpIndex(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_SetStackPointerOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_SetStackPointerOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceShift_OpIndex_OpIndex_5b24(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceShift_OpIndex_OpIndex_fa29(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_ShiftOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_ShiftOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd128Binop_OpIndex_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128BinopOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd128Binop_OpIndex_OpIndex_Kind(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_Simd128BinopOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd128BinopOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd128Constant_array_u8_16(this: *mut Self, args: array_u8_16) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd128Constant_array_u8_16(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_Simd128ConstantOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd128ConstantOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd128ExtractLane_OpIndex_Kind_u8(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ExtractLaneOp_Kind,
        args_3: u8,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd128ExtractLane_OpIndex_Kind_u8(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_Simd128ExtractLaneOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd128ExtractLaneOp(this, result)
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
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
        Self::UpdateEpoch_Simd128LaneMemoryOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd128LaneMemoryOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd128LoadPairDeinterleave_OpIndex_OpIndex_Kind_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOp_Kind,
        args_4: Simd128LoadPairDeinterleaveOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd128LoadPairDeinterleave_OpIndex_OpIndex_Kind_Kind(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_Simd128LoadPairDeinterleaveOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd128LoadPairDeinterleaveOp(this, result)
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd128LoadTransform_OpIndex_OpIndex_4cee(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::UpdateEpoch_Simd128LoadTransformOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd128LoadTransformOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd128MoveLane_OpIndex_OpIndex_Kind_u8_u8(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOp_Kind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd128MoveLane_OpIndex_OpIndex_Kind_u8_u8(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::UpdateEpoch_Simd128MoveLaneOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd128MoveLaneOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd128Reduce_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ReduceOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd128Reduce_OpIndex_Kind(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_Simd128ReduceOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd128ReduceOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd128ReplaceLane_OpIndex_OpIndex_Kind_u8(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOp_Kind,
        args_4: u8,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd128ReplaceLane_OpIndex_OpIndex_Kind_u8(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_Simd128ReplaceLaneOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd128ReplaceLaneOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd128Shift_OpIndex_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd128Shift_OpIndex_OpIndex_Kind(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_Simd128ShiftOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd128ShiftOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd128Shuffle_OpIndex_OpIndex_Kind_array_u8_16(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOp_Kind,
        args_4: array_u8_16,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd128Shuffle_OpIndex_OpIndex_Kind_array_u8_16(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_Simd128ShuffleOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd128ShuffleOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd128Splat_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128SplatOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd128Splat_OpIndex_Kind(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_Simd128SplatOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd128SplatOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd128Ternary_OpIndex_OpIndex_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd128Ternary_OpIndex_OpIndex_OpIndex_Kind(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_Simd128TernaryOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd128TernaryOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd128Test_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128TestOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd128Test_OpIndex_Kind(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_Simd128TestOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd128TestOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd128Unary_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128UnaryOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd128Unary_OpIndex_Kind(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_Simd128UnaryOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd128UnaryOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd256Binop_OpIndex_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256BinopOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd256Binop_OpIndex_OpIndex_Kind(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_Simd256BinopOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd256BinopOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd256Constant_array_u8_32(this: *mut Self, args: array_u8_32) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd256Constant_array_u8_32(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_Simd256ConstantOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd256ConstantOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd256Extract128Lane_OpIndex_u8(this: *mut Self, args: OpIndex, args_2: u8) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceSimd256Extract128Lane_OpIndex_u8(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_Simd256Extract128LaneOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd256Extract128LaneOp(this, result)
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd256LoadTransform_OpIndex_OpIndex_62a7(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::UpdateEpoch_Simd256LoadTransformOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd256LoadTransformOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd256Shift_OpIndex_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256ShiftOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd256Shift_OpIndex_OpIndex_Kind(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_Simd256ShiftOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd256ShiftOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd256Shufd_OpIndex_u8(this: *mut Self, args: OpIndex, args_2: u8) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd256Shufd_OpIndex_u8(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_Simd256ShufdOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd256ShufdOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd256Shufps_OpIndex_OpIndex_u8(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: u8,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd256Shufps_OpIndex_OpIndex_u8(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_Simd256ShufpsOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd256ShufpsOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd256Splat_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd256SplatOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd256Splat_OpIndex_Kind(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_Simd256SplatOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd256SplatOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd256Ternary_OpIndex_OpIndex_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd256Ternary_OpIndex_OpIndex_OpIndex_Kind(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_Simd256TernaryOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd256TernaryOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd256Unary_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd256UnaryOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd256Unary_OpIndex_Kind(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_Simd256UnaryOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd256UnaryOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimd256Unpack_OpIndex_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256UnpackOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceSimd256Unpack_OpIndex_OpIndex_Kind(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_Simd256UnpackOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Simd256UnpackOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSimdPack128To256_OpIndex_OpIndex(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceSimdPack128To256_OpIndex_OpIndex(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_SimdPack128To256Op(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_SimdPack128To256Op(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStackPointerGreaterThan_OpIndex_StackCheckKind(
        this: *mut Self,
        args: OpIndex,
        args_2: StackCheckKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceStackPointerGreaterThan_OpIndex_StackCheckKind(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::UpdateEpoch_StackPointerGreaterThanOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_StackPointerGreaterThanOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStackSlot_i32_i32_bool(this: *mut Self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceStackSlot_i32_i32_bool(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::UpdateEpoch_StackSlotOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_StackSlotOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStaticAssert_OpIndex_const_i8_ptr(
        this: *mut Self,
        args: OpIndex,
        args_2: *const i8,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceStaticAssert_OpIndex_const_i8_ptr(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_StaticAssertOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_StaticAssertOp(this, result)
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
        args_7: optional_AtomicMemoryOrder,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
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
        Self::UpdateEpoch_StoreOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_StoreOp(this, result)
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceStoreDataViewElement_OpIndex_OpIndex_f752(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::UpdateEpoch_StoreDataViewElementOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_StoreDataViewElementOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStoreMessage_OpIndex_OpIndex(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceStoreMessage_OpIndex_OpIndex(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_StoreMessageOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_StoreMessageOp(this, result)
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceStoreTypedElement_OpIndex_OpIndex_4d6d(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::UpdateEpoch_StoreTypedElementOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_StoreTypedElementOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStringAsWtf16_OpIndex(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceStringAsWtf16_OpIndex(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_StringAsWtf16Op(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_StringAsWtf16Op(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStringAt_OpIndex_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringAtOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceStringAt_OpIndex_OpIndex_Kind(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_StringAtOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_StringAtOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStringComparison_OpIndex_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringComparisonOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceStringComparison_OpIndex_OpIndex_Kind(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_StringComparisonOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_StringComparisonOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStringConcat_OpIndex_OpIndex_OpIndex(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceStringConcat_OpIndex_OpIndex_OpIndex(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_StringConcatOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_StringConcatOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStringFromCodePointAt_OpIndex_OpIndex(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceStringFromCodePointAt_OpIndex_OpIndex(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::UpdateEpoch_StringFromCodePointAtOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_StringFromCodePointAtOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStringIndexOf_OpIndex_OpIndex_OpIndex(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceStringIndexOf_OpIndex_OpIndex_OpIndex(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_StringIndexOfOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_StringIndexOfOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStringLength_OpIndex(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceStringLength_OpIndex(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_StringLengthOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_StringLengthOp(this, result)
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
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = ReducerBase_a1fc::ReduceStringLocaleCompareIntl_OpIndex_OpIndex_9403(
            this as *mut ReducerBase_a1fc,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
        .base;
        Self::UpdateEpoch_StringLocaleCompareIntlOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceStringOrOddballStrictEqual_OpIndex_OpIndex(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceStringOrOddballStrictEqual_OpIndex_OpIndex(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::UpdateEpoch_StringOrOddballStrictEqualOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_StringOrOddballStrictEqualOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStringPrepareForGetCodeUnit_OpIndex(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceStringPrepareForGetCodeUnit_OpIndex(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_StringPrepareForGetCodeUnitOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceStringSlice_OpIndex_OpIndex_OpIndex(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceStringSlice_OpIndex_OpIndex_OpIndex(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_StringSliceOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_StringSliceOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStringSubstring_OpIndex_OpIndex_OpIndex(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceStringSubstring_OpIndex_OpIndex_OpIndex(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_StringSubstringOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_StringSubstringOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceStringToCaseIntl_OpIndex_OpIndex_287b(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOp_Kind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = ReducerBase_a1fc::ReduceStringToCaseIntl_OpIndex_OpIndex_3019(
            this as *mut ReducerBase_a1fc,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .base;
        Self::UpdateEpoch_StringToCaseIntlOp(this, next_index);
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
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
        Self::UpdateEpoch_StructAtomicRMWOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_StructAtomicRMWOp(this, result)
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
        args_8: optional_AtomicMemoryOrder,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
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
        Self::UpdateEpoch_StructGetOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_StructGetOp(this, result)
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
        args_8: optional_AtomicMemoryOrder,
        args_9: WriteBarrierKind,
        args_10: StructSetOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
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
        Self::UpdateEpoch_StructSetOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_StructSetOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceSwitch_V_Word32_e703(
        this: *mut Self,
        args: V_Word32,
        args_2: Vector_Case,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = ReducerBase_a1fc::ReduceSwitch(this as *mut ReducerBase_a1fc, args, args_2, args_3, args_4).base;
        Self::UpdateEpoch_SwitchOp(this, next_index);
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceTaggedBitcast_OpIndex_f0d6(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_TaggedBitcastOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_TaggedBitcastOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceTailCall_OpIndex_39aa(
        this: *mut Self,
        args: OpIndex,
        args_2: Vector_OpIndex,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceTailCall_OpIndex_ffa1(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::UpdateEpoch_TailCallOp(this, next_index);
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
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = ReducerBase_a1fc::ReduceToNumberOrNumeric_OpIndex_OpIndex_c955(
            this as *mut ReducerBase_a1fc,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .base;
        Self::UpdateEpoch_ToNumberOrNumericOp(this, next_index);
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
        args_5: MaybeHandle_Map,
        args_6: MaybeHandle_Map,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceTransitionAndStoreArrayElement_OpIndex_OpIndex_4517(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::UpdateEpoch_TransitionAndStoreArrayElementOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_TransitionAndStoreArrayElementOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceTransitionElementsKind_OpIndex_ElementsTransition(
        this: *mut Self,
        args: OpIndex,
        args_2: ElementsTransition,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceTransitionElementsKind_OpIndex_ElementsTransition(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::UpdateEpoch_TransitionElementsKindOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_TransitionElementsKindOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceTransitionElementsKindOrCheckMap_OpIndex_OpIndex_14b9(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceTransitionElementsKindOrCheckMap_OpIndex_OpIndex_f77c(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_5fa0(this, next_index);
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceTrapIf_OpIndex_9003(this as *mut GraphEmitter_dc67, args, args_2, args_3, args_4);
        Self::UpdateEpoch_TrapIfOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_TrapIfOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceTruncateJSPrimitiveToUntagged_OpIndex_f5c9(
        this: *mut Self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceTruncateJSPrimitiveToUntagged_OpIndex_03bb(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_TruncateJSPrimitiveToUntaggedOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_TruncateJSPrimitiveToUntaggedOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceTruncateJSPrimitiveToWord32OrDeopt_OpIndex_OpIndex_e01d(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceTruncateJSPrimitiveToWord32OrDeopt_OpIndex_OpIndex_36f5(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_0ff5(this, next_index);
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceTryChange_OpIndex_Kind_897d(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_TryChangeOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_TryChangeOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceTypedArrayLength_OpIndex_ElementsKind(
        this: *mut Self,
        args: OpIndex,
        args_2: ElementsKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceTypedArrayLength_OpIndex_ElementsKind(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
        );
        Self::UpdateEpoch_TypedArrayLengthOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_TypedArrayLengthOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceUnreachable(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceUnreachable(this as *mut GraphEmitter_dc67);
        Self::UpdateEpoch_UnreachableOp(this, next_index);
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceWasmAllocateArray_OpIndex_OpIndex_f96b(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_WasmAllocateArrayOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_WasmAllocateArrayOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceWasmAllocateStruct_OpIndex_5494(
        this: *mut Self,
        args: OpIndex,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceWasmAllocateStruct_OpIndex_4b0e(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_WasmAllocateStructOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_WasmAllocateStructOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceWasmFXArgBuffer(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceWasmFXArgBuffer(this as *mut GraphEmitter_dc67);
        Self::UpdateEpoch_WasmFXArgBufferOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_WasmFXArgBufferOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceWasmIncCoverageCounter_usize(this: *mut Self, args: usize) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceWasmIncCoverageCounter_usize(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_WasmIncCoverageCounterOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_WasmIncCoverageCounterOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceWasmRefFunc_OpIndex_u32(this: *mut Self, args: OpIndex, args_2: u32) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceWasmRefFunc_OpIndex_u32(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_WasmRefFuncOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_WasmRefFuncOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceWasmStackCheck_Kind(this: *mut Self, args: JSStackCheckOp_Kind) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceWasmStackCheck_Kind(this as *mut GraphEmitter_dc67, args);
        Self::UpdateEpoch_WasmStackCheckOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_WasmStackCheckOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceWasmTrap_OptionalOpIndex_TrapId(
        this: *mut Self,
        args: OptionalOpIndex,
        args_2: TrapId,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceWasmTrap_OptionalOpIndex_TrapId(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_WasmTrapOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceWasmTypeAnnotation_OpIndex_ValueType(
        this: *mut Self,
        args: OpIndex,
        args_2: ValueType,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceWasmTypeAnnotation_OpIndex_ValueType(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_WasmTypeAnnotationOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_WasmTypeAnnotationOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceWasmTypeCast_OpIndex_80c6(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceWasmTypeCast_OpIndex_8ce7(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_WasmTypeCastOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_WasmTypeCastOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceWasmTypeCheck_OpIndex_58f8(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceWasmTypeCheck_OpIndex_589f(this as *mut GraphEmitter_dc67, args, args_2, args_3);
        Self::UpdateEpoch_WasmTypeCheckOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_WasmTypeCheckOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceWeakCollectionGet_OpIndex_OpIndex(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result =
            GraphEmitter_dc67::ReduceWeakCollectionGet_OpIndex_OpIndex(this as *mut GraphEmitter_dc67, args, args_2);
        Self::UpdateEpoch_WeakCollectionGetOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_WeakCollectionGetOp(this, result)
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceWord32PairBinop_OpIndex_OpIndex_c1da(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::UpdateEpoch_Word32PairBinopOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Word32PairBinopOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceWord64Add3_OpIndex_OpIndex_OpIndex(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceWord64Add3_OpIndex_OpIndex_OpIndex(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_Word64Add3Op(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Word64Add3Op(this, result)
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceWord64AddSub128Binop_OpIndex_OpIndex_90ce(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::UpdateEpoch_Word64AddSub128BinopOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Word64AddSub128BinopOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceWord64MulWide_OpIndex_OpIndex_Kind(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Word64MulWideOp_Kind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceWord64MulWide_OpIndex_OpIndex_Kind(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_Word64MulWideOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_Word64MulWideOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceWordBinop_OpIndex_OpIndex_8f20(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceWordBinop_OpIndex_OpIndex_64a7(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::UpdateEpoch_WordBinopOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_WordBinopOp(this, result)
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
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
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
        Self::UpdateEpoch_WordBinopDeoptOnOverflowOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_WordBinopDeoptOnOverflowOp(this, result)
    }

    #[inline]
    pub unsafe fn ReduceWordUnary_OpIndex_Kind_WordRepresentation(
        this: *mut Self,
        args: OpIndex,
        args_2: WordUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)));
        let result = GraphEmitter_dc67::ReduceWordUnary_OpIndex_Kind_WordRepresentation(
            this as *mut GraphEmitter_dc67,
            args,
            args_2,
            args_3,
        );
        Self::UpdateEpoch_WordUnaryOp(this, next_index);
        if ShouldSkipOptimizationStep() {
            return result;
        }
        Self::AddOrFind_WordUnaryOp(this, result)
    }

    #[inline]
    pub unsafe fn UpdateEpoch_AbortCSADcheckOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_AbortCSADcheckOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const AbortCSADcheckOp =
                Operation::Cast_AbortCSADcheckOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_AbortCSADcheckOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_AllocateOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_AllocateOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const AllocateOp =
                Operation::Cast_AllocateOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_AllocateOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_AnyConvertExternOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_AnyConvertExternOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const AnyConvertExternOp =
                Operation::Cast_AnyConvertExternOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_AnyConvertExternOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ArgumentsLengthOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ArgumentsLengthOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ArgumentsLengthOp =
                Operation::Cast_ArgumentsLengthOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_ArgumentsLengthOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ArrayAtomicRMWOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ArrayAtomicRMWOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ArrayAtomicRMWOp =
                Operation::Cast_ArrayAtomicRMWOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if ArrayAtomicRMWOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ArrayGetOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ArrayGetOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ArrayGetOp =
                Operation::Cast_ArrayGetOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if ArrayGetOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ArrayLengthOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ArrayLengthOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ArrayLengthOp =
                Operation::Cast_ArrayLengthOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if ArrayLengthOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ArraySetOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ArraySetOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ArraySetOp =
                Operation::Cast_ArraySetOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if ArraySetOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_AssertNotNullOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_AssertNotNullOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const AssertNotNullOp =
                Operation::Cast_AssertNotNullOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_AssertNotNullOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_AssumeMapOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_AssumeMapOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const AssumeMapOp =
                Operation::Cast_AssumeMapOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_AssumeMapOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_AtomicRMWOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_AtomicRMWOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const AtomicRMWOp =
                Operation::Cast_AtomicRMWOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if AtomicRMWOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_AtomicWord32PairOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_AtomicWord32PairOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const AtomicWord32PairOp =
                Operation::Cast_AtomicWord32PairOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if AtomicWord32PairOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_BigIntBinopOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_BigIntBinopOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const BigIntBinopOp =
                Operation::Cast_BigIntBinopOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_BigIntBinopOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_BigIntComparisonOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_BigIntComparisonOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const BigIntComparisonOp =
                Operation::Cast_BigIntComparisonOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_BigIntComparisonOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_BigIntUnaryOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_BigIntUnaryOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const BigIntUnaryOp =
                Operation::Cast_BigIntUnaryOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_BigIntUnaryOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_BitcastWord32PairToFloat64Op(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_BitcastWord32PairToFloat64Op::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const BitcastWord32PairToFloat64Op = Operation::Cast_BitcastWord32PairToFloat64Op_const(
                Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx),
            );
            if OperationT_BitcastWord32PairToFloat64Op::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_BranchOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_BranchOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const BranchOp =
                Operation::Cast_BranchOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_BranchOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_CallOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_CallOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const CallOp =
                Operation::Cast_CallOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if CallOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_CatchBlockBeginOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_CatchBlockBeginOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const CatchBlockBeginOp =
                Operation::Cast_CatchBlockBeginOp(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_CatchBlockBeginOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ChangeOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ChangeOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ChangeOp =
                Operation::Cast_ChangeOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_ChangeOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ChangeOrDeoptOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ChangeOrDeoptOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ChangeOrDeoptOp =
                Operation::Cast_ChangeOrDeoptOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_ChangeOrDeoptOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_CheckEqualsInternalizedStringOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_CheckEqualsInternalizedStringOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const CheckEqualsInternalizedStringOp = Operation::Cast_CheckEqualsInternalizedStringOp_const(
                Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx),
            );
            if OperationT_CheckEqualsInternalizedStringOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_CheckHomomorphicOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_CheckHomomorphicOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const CheckHomomorphicOp =
                Operation::Cast_CheckHomomorphicOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_CheckHomomorphicOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_CheckMaglevTypeOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_CheckMaglevTypeOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const CheckMaglevTypeOp =
                Operation::Cast_CheckMaglevTypeOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_CheckMaglevTypeOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_CheckMapsOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_CheckMapsOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const CheckMapsOp =
                Operation::Cast_CheckMapsOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_CheckMapsOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_CheckTurboshaftTypeOfOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_CheckTurboshaftTypeOfOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const CheckTurboshaftTypeOfOp =
                Operation::Cast_CheckTurboshaftTypeOfOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_CheckTurboshaftTypeOfOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_CheckedClosureOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_CheckedClosureOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const CheckedClosureOp =
                Operation::Cast_CheckedClosureOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_CheckedClosureOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_CommentOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_CommentOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const CommentOp =
                Operation::Cast_CommentOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_CommentOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_CompareMapsOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_CompareMapsOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const CompareMapsOp =
                Operation::Cast_CompareMapsOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_CompareMapsOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ComparisonOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ComparisonOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ComparisonOp =
                Operation::Cast_ComparisonOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_ComparisonOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ConstantOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ConstantOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ConstantOp =
                Operation::Cast_ConstantOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_ConstantOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ConvertJSPrimitiveToObjectOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ConvertJSPrimitiveToObjectOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ConvertJSPrimitiveToObjectOp = Operation::Cast_ConvertJSPrimitiveToObjectOp_const(
                Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx),
            );
            if OperationT_ConvertJSPrimitiveToObjectOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ConvertJSPrimitiveToUntaggedOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ConvertJSPrimitiveToUntaggedOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ConvertJSPrimitiveToUntaggedOp = Operation::Cast_ConvertJSPrimitiveToUntaggedOp_const(
                Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx),
            );
            if OperationT_ConvertJSPrimitiveToUntaggedOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_3184(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_83b8::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ConvertJSPrimitiveToUntaggedOrDeoptOp =
                Operation::Cast_b24d(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_83b8::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ConvertOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ConvertOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ConvertOp =
                Operation::Cast_ConvertOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_ConvertOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ConvertUntaggedToJSPrimitiveOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ConvertUntaggedToJSPrimitiveOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ConvertUntaggedToJSPrimitiveOp = Operation::Cast_ConvertUntaggedToJSPrimitiveOp_const(
                Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx),
            );
            if OperationT_ConvertUntaggedToJSPrimitiveOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ConvertWordToSmiOrDeoptOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ConvertWordToSmiOrDeoptOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ConvertWordToSmiOrDeoptOp =
                Operation::Cast_ConvertWordToSmiOrDeoptOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_ConvertWordToSmiOrDeoptOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_DeadOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_DeadOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const DeadOp =
                Operation::Cast_DeadOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_DeadOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_DebugBreakOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_DebugBreakOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const DebugBreakOp =
                Operation::Cast_DebugBreakOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_DebugBreakOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_DebugPrintOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_DebugPrintOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const DebugPrintOp =
                Operation::Cast_DebugPrintOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_DebugPrintOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_DeoptimizeIfOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_DeoptimizeIfOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const DeoptimizeIfOp =
                Operation::Cast_DeoptimizeIfOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_DeoptimizeIfOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_DeoptimizeOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_DeoptimizeOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const DeoptimizeOp =
                Operation::Cast_DeoptimizeOp(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_DeoptimizeOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_DoubleArrayMinMaxOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_DoubleArrayMinMaxOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const DoubleArrayMinMaxOp =
                Operation::Cast_DoubleArrayMinMaxOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_DoubleArrayMinMaxOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_EnsureWritableFastElementsOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_EnsureWritableFastElementsOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const EnsureWritableFastElementsOp = Operation::Cast_EnsureWritableFastElementsOp_const(
                Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx),
            );
            if OperationT_EnsureWritableFastElementsOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ExternConvertAnyOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ExternConvertAnyOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ExternConvertAnyOp =
                Operation::Cast_ExternConvertAnyOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_ExternConvertAnyOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_FastApiCallOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_FastApiCallOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const FastApiCallOp =
                Operation::Cast_FastApiCallOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_FastApiCallOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_FindOrderedHashEntryOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_FindOrderedHashEntryOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const FindOrderedHashEntryOp =
                Operation::Cast_FindOrderedHashEntryOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if FindOrderedHashEntryOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Float64SameValueOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Float64SameValueOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Float64SameValueOp =
                Operation::Cast_Float64SameValueOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Float64SameValueOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_FloatBinopOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_FloatBinopOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const FloatBinopOp =
                Operation::Cast_FloatBinopOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_FloatBinopOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_FloatIsOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_FloatIsOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const FloatIsOp =
                Operation::Cast_FloatIsOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_FloatIsOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_FloatUnaryOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_FloatUnaryOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const FloatUnaryOp =
                Operation::Cast_FloatUnaryOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_FloatUnaryOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_FrameConstantOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_FrameConstantOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const FrameConstantOp =
                Operation::Cast_FrameConstantOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_FrameConstantOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_FrameStateOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_FrameStateOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const FrameStateOp =
                Operation::Cast_FrameStateOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_FrameStateOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_GenericBinopOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_GenericBinopOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const GenericBinopOp =
                Operation::Cast_GenericBinopOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_GenericBinopOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_GenericUnopOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_GenericUnopOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const GenericUnopOp =
                Operation::Cast_GenericUnopOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_GenericUnopOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_889e(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_b460::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const GetContinuationPreservedEmbedderDataOp =
                Operation::Cast_078e(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_b460::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_GlobalGetOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_GlobalGetOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const GlobalGetOp =
                Operation::Cast_GlobalGetOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_GlobalGetOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_GlobalSetOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_GlobalSetOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const GlobalSetOp =
                Operation::Cast_GlobalSetOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_GlobalSetOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_GotoOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_GotoOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const GotoOp =
                Operation::Cast_GotoOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_GotoOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_IsNullOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_IsNullOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const IsNullOp =
                Operation::Cast_IsNullOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_IsNullOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_IsRootConstantOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_IsRootConstantOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const IsRootConstantOp =
                Operation::Cast_IsRootConstantOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_IsRootConstantOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_JSStackCheckOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_JSStackCheckOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const JSStackCheckOp =
                Operation::Cast_JSStackCheckOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if JSStackCheckOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_LoadDataViewElementOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_LoadDataViewElementOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const LoadDataViewElementOp =
                Operation::Cast_LoadDataViewElementOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_LoadDataViewElementOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_LoadDictionaryFieldOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_LoadDictionaryFieldOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const LoadDictionaryFieldOp =
                Operation::Cast_LoadDictionaryFieldOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_LoadDictionaryFieldOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_LoadExternalPointerOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_LoadExternalPointerOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const LoadExternalPointerOp =
                Operation::Cast_LoadExternalPointerOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_LoadExternalPointerOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_LoadFieldByIndexOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_LoadFieldByIndexOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const LoadFieldByIndexOp =
                Operation::Cast_LoadFieldByIndexOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_LoadFieldByIndexOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_LoadMessageOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_LoadMessageOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const LoadMessageOp =
                Operation::Cast_LoadMessageOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_LoadMessageOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_LoadOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_LoadOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const LoadOp =
                Operation::Cast_LoadOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if LoadOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_LoadRootRegisterOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_LoadRootRegisterOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const LoadRootRegisterOp =
                Operation::Cast_LoadRootRegisterOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_LoadRootRegisterOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_LoadStackArgumentOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_LoadStackArgumentOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const LoadStackArgumentOp =
                Operation::Cast_LoadStackArgumentOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_LoadStackArgumentOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_LoadStackPointerOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_LoadStackPointerOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const LoadStackPointerOp =
                Operation::Cast_LoadStackPointerOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_LoadStackPointerOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_LoadTrustedPointerOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_LoadTrustedPointerOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const LoadTrustedPointerOp =
                Operation::Cast_LoadTrustedPointerOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if LoadTrustedPointerOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_LoadTypedElementOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_LoadTypedElementOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const LoadTypedElementOp =
                Operation::Cast_LoadTypedElementOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_LoadTypedElementOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_MajorGCForCompilerTestingOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_MajorGCForCompilerTestingOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const MajorGCForCompilerTestingOp = Operation::Cast_MajorGCForCompilerTestingOp_const(
                Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx),
            );
            if OperationT_MajorGCForCompilerTestingOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_MakeTupleOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_MakeTupleOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const MakeTupleOp =
                Operation::Cast_MakeTupleOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_MakeTupleOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_MaybeGrowFastElementsOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_MaybeGrowFastElementsOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const MaybeGrowFastElementsOp =
                Operation::Cast_MaybeGrowFastElementsOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_MaybeGrowFastElementsOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_MemoryBarrierOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_MemoryBarrierOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const MemoryBarrierOp =
                Operation::Cast_MemoryBarrierOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_MemoryBarrierOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_MemoryCopyOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_MemoryCopyOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const MemoryCopyOp =
                Operation::Cast_MemoryCopyOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_MemoryCopyOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_MemoryFillOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_MemoryFillOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const MemoryFillOp =
                Operation::Cast_MemoryFillOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_MemoryFillOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_NewArgumentsElementsOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_NewArgumentsElementsOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const NewArgumentsElementsOp =
                Operation::Cast_NewArgumentsElementsOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_NewArgumentsElementsOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_NewArrayOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_NewArrayOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const NewArrayOp =
                Operation::Cast_NewArrayOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_NewArrayOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_NewConsStringOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_NewConsStringOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const NewConsStringOp =
                Operation::Cast_NewConsStringOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_NewConsStringOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_NullOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_NullOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const NullOp =
                Operation::Cast_NullOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_NullOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ObjectIsNumericValueOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ObjectIsNumericValueOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ObjectIsNumericValueOp =
                Operation::Cast_ObjectIsNumericValueOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_ObjectIsNumericValueOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ObjectIsOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ObjectIsOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ObjectIsOp =
                Operation::Cast_ObjectIsOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_ObjectIsOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_OsrValueOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_OsrValueOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const OsrValueOp =
                Operation::Cast_OsrValueOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_OsrValueOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_OverflowCheckedBinopOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_OverflowCheckedBinopOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const OverflowCheckedBinopOp =
                Operation::Cast_OverflowCheckedBinopOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_OverflowCheckedBinopOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_OverflowCheckedUnaryOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_OverflowCheckedUnaryOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const OverflowCheckedUnaryOp =
                Operation::Cast_OverflowCheckedUnaryOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_OverflowCheckedUnaryOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ParameterOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ParameterOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ParameterOp =
                Operation::Cast_ParameterOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_ParameterOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_PauseOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_PauseOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const PauseOp =
                Operation::Cast_PauseOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_PauseOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_PendingLoopPhiOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_PendingLoopPhiOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const PendingLoopPhiOp =
                Operation::Cast_PendingLoopPhiOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_PendingLoopPhiOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_PhiOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_PhiOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const PhiOp = Operation::Cast_PhiOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_PhiOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_PrepareForLoopOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_PrepareForLoopOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const PrepareForLoopOp =
                Operation::Cast_PrepareForLoopOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_PrepareForLoopOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ProcessWasmArgumentOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ProcessWasmArgumentOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ProcessWasmArgumentOp =
                Operation::Cast_ProcessWasmArgumentOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_ProcessWasmArgumentOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ProjectionOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ProjectionOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ProjectionOp =
                Operation::Cast_ProjectionOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_ProjectionOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_RetainOp(this: *mut Self, idx: OpIndex) {
        // RetainOp has CanWrite property but doesn't actually write.
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ReturnOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ReturnOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ReturnOp =
                Operation::Cast_ReturnOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_ReturnOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_RootConstantOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_RootConstantOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const RootConstantOp =
                Operation::Cast_RootConstantOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_RootConstantOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_RttCanonOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_RttCanonOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const RttCanonOp =
                Operation::Cast_RttCanonOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_RttCanonOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_RuntimeAbortOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_RuntimeAbortOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const RuntimeAbortOp =
                Operation::Cast_RuntimeAbortOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_RuntimeAbortOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_SameValueOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_SameValueOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const SameValueOp =
                Operation::Cast_SameValueOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_SameValueOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_SelectOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_SelectOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const SelectOp =
                Operation::Cast_SelectOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_SelectOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ad6a(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ce60::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const SetContinuationPreservedEmbedderDataOp =
                Operation::Cast_3ee5(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_ce60::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_SetStackPointerOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_SetStackPointerOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const SetStackPointerOp =
                Operation::Cast_SetStackPointerOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_SetStackPointerOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ShiftOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ShiftOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ShiftOp =
                Operation::Cast_ShiftOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_ShiftOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd128BinopOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd128BinopOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd128BinopOp =
                Operation::Cast_Simd128BinopOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd128BinopOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd128ConstantOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd128ConstantOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd128ConstantOp =
                Operation::Cast_Simd128ConstantOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd128ConstantOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd128ExtractLaneOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd128ExtractLaneOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd128ExtractLaneOp =
                Operation::Cast_Simd128ExtractLaneOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd128ExtractLaneOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd128LaneMemoryOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd128LaneMemoryOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd128LaneMemoryOp =
                Operation::Cast_Simd128LaneMemoryOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if Simd128LaneMemoryOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd128LoadPairDeinterleaveOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd128LoadPairDeinterleaveOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd128LoadPairDeinterleaveOp = Operation::Cast_Simd128LoadPairDeinterleaveOp_const(
                Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx),
            );
            if Simd128LoadPairDeinterleaveOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd128LoadTransformOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd128LoadTransformOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd128LoadTransformOp =
                Operation::Cast_Simd128LoadTransformOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if Simd128LoadTransformOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd128MoveLaneOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd128MoveLaneOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd128MoveLaneOp =
                Operation::Cast_Simd128MoveLaneOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd128MoveLaneOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd128ReduceOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd128ReduceOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd128ReduceOp =
                Operation::Cast_Simd128ReduceOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd128ReduceOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd128ReplaceLaneOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd128ReplaceLaneOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd128ReplaceLaneOp =
                Operation::Cast_Simd128ReplaceLaneOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd128ReplaceLaneOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd128ShiftOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd128ShiftOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd128ShiftOp =
                Operation::Cast_Simd128ShiftOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd128ShiftOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd128ShuffleOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd128ShuffleOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd128ShuffleOp =
                Operation::Cast_Simd128ShuffleOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd128ShuffleOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd128SplatOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd128SplatOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd128SplatOp =
                Operation::Cast_Simd128SplatOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd128SplatOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd128TernaryOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd128TernaryOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd128TernaryOp =
                Operation::Cast_Simd128TernaryOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd128TernaryOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd128TestOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd128TestOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd128TestOp =
                Operation::Cast_Simd128TestOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd128TestOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd128UnaryOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd128UnaryOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd128UnaryOp =
                Operation::Cast_Simd128UnaryOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd128UnaryOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd256BinopOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd256BinopOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd256BinopOp =
                Operation::Cast_Simd256BinopOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd256BinopOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd256ConstantOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd256ConstantOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd256ConstantOp =
                Operation::Cast_Simd256ConstantOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd256ConstantOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd256Extract128LaneOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd256Extract128LaneOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd256Extract128LaneOp =
                Operation::Cast_Simd256Extract128LaneOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd256Extract128LaneOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd256LoadTransformOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd256LoadTransformOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd256LoadTransformOp =
                Operation::Cast_Simd256LoadTransformOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if Simd256LoadTransformOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd256ShiftOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd256ShiftOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd256ShiftOp =
                Operation::Cast_Simd256ShiftOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd256ShiftOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd256ShufdOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd256ShufdOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd256ShufdOp =
                Operation::Cast_Simd256ShufdOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd256ShufdOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd256ShufpsOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd256ShufpsOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd256ShufpsOp =
                Operation::Cast_Simd256ShufpsOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd256ShufpsOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd256SplatOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd256SplatOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd256SplatOp =
                Operation::Cast_Simd256SplatOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd256SplatOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd256TernaryOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd256TernaryOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd256TernaryOp =
                Operation::Cast_Simd256TernaryOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd256TernaryOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd256UnaryOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd256UnaryOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd256UnaryOp =
                Operation::Cast_Simd256UnaryOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd256UnaryOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Simd256UnpackOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Simd256UnpackOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Simd256UnpackOp =
                Operation::Cast_Simd256UnpackOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Simd256UnpackOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_SimdPack128To256Op(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_SimdPack128To256Op::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const SimdPack128To256Op =
                Operation::Cast_SimdPack128To256Op_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_SimdPack128To256Op::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StackPointerGreaterThanOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StackPointerGreaterThanOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StackPointerGreaterThanOp =
                Operation::Cast_StackPointerGreaterThanOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_StackPointerGreaterThanOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StackSlotOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StackSlotOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StackSlotOp =
                Operation::Cast_StackSlotOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_StackSlotOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StaticAssertOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StaticAssertOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StaticAssertOp =
                Operation::Cast_StaticAssertOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_StaticAssertOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StoreDataViewElementOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StoreDataViewElementOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StoreDataViewElementOp =
                Operation::Cast_StoreDataViewElementOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_StoreDataViewElementOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StoreMessageOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StoreMessageOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StoreMessageOp =
                Operation::Cast_StoreMessageOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_StoreMessageOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StoreOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StoreOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StoreOp =
                Operation::Cast_StoreOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if StoreOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StoreTypedElementOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StoreTypedElementOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StoreTypedElementOp =
                Operation::Cast_StoreTypedElementOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_StoreTypedElementOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StringAsWtf16Op(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StringAsWtf16Op::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StringAsWtf16Op =
                Operation::Cast_StringAsWtf16Op_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_StringAsWtf16Op::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StringAtOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StringAtOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StringAtOp =
                Operation::Cast_StringAtOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_StringAtOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StringComparisonOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StringComparisonOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StringComparisonOp =
                Operation::Cast_StringComparisonOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_StringComparisonOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StringConcatOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StringConcatOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StringConcatOp =
                Operation::Cast_StringConcatOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_StringConcatOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StringFromCodePointAtOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StringFromCodePointAtOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StringFromCodePointAtOp =
                Operation::Cast_StringFromCodePointAtOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_StringFromCodePointAtOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StringIndexOfOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StringIndexOfOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StringIndexOfOp =
                Operation::Cast_StringIndexOfOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_StringIndexOfOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StringLengthOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StringLengthOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StringLengthOp =
                Operation::Cast_StringLengthOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_StringLengthOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StringLocaleCompareIntlOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StringLocaleCompareIntlOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StringLocaleCompareIntlOp =
                Operation::Cast_StringLocaleCompareIntlOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_StringLocaleCompareIntlOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StringOrOddballStrictEqualOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StringOrOddballStrictEqualOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StringOrOddballStrictEqualOp = Operation::Cast_StringOrOddballStrictEqualOp_const(
                Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx),
            );
            if OperationT_StringOrOddballStrictEqualOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StringPrepareForGetCodeUnitOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StringPrepareForGetCodeUnitOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StringPrepareForGetCodeUnitOp = Operation::Cast_StringPrepareForGetCodeUnitOp_const(
                Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx),
            );
            if OperationT_StringPrepareForGetCodeUnitOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StringSliceOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StringSliceOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StringSliceOp =
                Operation::Cast_StringSliceOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_StringSliceOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StringSubstringOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StringSubstringOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StringSubstringOp =
                Operation::Cast_StringSubstringOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_StringSubstringOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StringToCaseIntlOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StringToCaseIntlOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StringToCaseIntlOp =
                Operation::Cast_StringToCaseIntlOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_StringToCaseIntlOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StructAtomicRMWOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StructAtomicRMWOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StructAtomicRMWOp =
                Operation::Cast_StructAtomicRMWOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if StructAtomicRMWOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StructGetOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StructGetOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StructGetOp =
                Operation::Cast_StructGetOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if StructGetOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_StructSetOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_StructSetOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const StructSetOp =
                Operation::Cast_StructSetOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if StructSetOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_SwitchOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_SwitchOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const SwitchOp =
                Operation::Cast_SwitchOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_SwitchOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_TaggedBitcastOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_TaggedBitcastOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const TaggedBitcastOp =
                Operation::Cast_TaggedBitcastOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if TaggedBitcastOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_TailCallOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_TailCallOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const TailCallOp =
                Operation::Cast_TailCallOp(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_TailCallOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_ToNumberOrNumericOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_ToNumberOrNumericOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const ToNumberOrNumericOp =
                Operation::Cast_ToNumberOrNumericOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_ToNumberOrNumericOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_TransitionAndStoreArrayElementOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_TransitionAndStoreArrayElementOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const TransitionAndStoreArrayElementOp = Operation::Cast_TransitionAndStoreArrayElementOp_const(
                Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx),
            );
            if OperationT_TransitionAndStoreArrayElementOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_TransitionElementsKindOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_TransitionElementsKindOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const TransitionElementsKindOp =
                Operation::Cast_TransitionElementsKindOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_TransitionElementsKindOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_5fa0(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_f9dd::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const TransitionElementsKindOrCheckMapOp =
                Operation::Cast_b2d7(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_f9dd::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_TrapIfOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_TrapIfOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const TrapIfOp =
                Operation::Cast_TrapIfOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_TrapIfOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_TruncateJSPrimitiveToUntaggedOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_TruncateJSPrimitiveToUntaggedOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const TruncateJSPrimitiveToUntaggedOp = Operation::Cast_TruncateJSPrimitiveToUntaggedOp_const(
                Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx),
            );
            if OperationT_TruncateJSPrimitiveToUntaggedOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_0ff5(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_8435::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const TruncateJSPrimitiveToWord32OrDeoptOp =
                Operation::Cast_149d(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_8435::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_TryChangeOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_TryChangeOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const TryChangeOp =
                Operation::Cast_TryChangeOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_TryChangeOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_TypedArrayLengthOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_TypedArrayLengthOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const TypedArrayLengthOp =
                Operation::Cast_TypedArrayLengthOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_TypedArrayLengthOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_UnreachableOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_UnreachableOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const UnreachableOp =
                Operation::Cast_UnreachableOp(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_UnreachableOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_WasmAllocateArrayOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_WasmAllocateArrayOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const WasmAllocateArrayOp =
                Operation::Cast_WasmAllocateArrayOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_WasmAllocateArrayOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_WasmAllocateStructOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_WasmAllocateStructOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const WasmAllocateStructOp =
                Operation::Cast_WasmAllocateStructOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_WasmAllocateStructOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_WasmFXArgBufferOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_WasmFXArgBufferOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const WasmFXArgBufferOp =
                Operation::Cast_WasmFXArgBufferOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_WasmFXArgBufferOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_WasmIncCoverageCounterOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_WasmIncCoverageCounterOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const WasmIncCoverageCounterOp =
                Operation::Cast_WasmIncCoverageCounterOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_WasmIncCoverageCounterOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_WasmRefFuncOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_WasmRefFuncOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const WasmRefFuncOp =
                Operation::Cast_WasmRefFuncOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_WasmRefFuncOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_WasmStackCheckOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_WasmStackCheckOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const WasmStackCheckOp =
                Operation::Cast_WasmStackCheckOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if WasmStackCheckOp::Effects(op).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_WasmTrapOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_WasmTrapOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const WasmTrapOp =
                Operation::Cast_WasmTrapOp(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_WasmTrapOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_WasmTypeAnnotationOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_WasmTypeAnnotationOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const WasmTypeAnnotationOp =
                Operation::Cast_WasmTypeAnnotationOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_WasmTypeAnnotationOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_WasmTypeCastOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_WasmTypeCastOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const WasmTypeCastOp =
                Operation::Cast_WasmTypeCastOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_WasmTypeCastOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_WasmTypeCheckOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_WasmTypeCheckOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const WasmTypeCheckOp =
                Operation::Cast_WasmTypeCheckOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_WasmTypeCheckOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_WeakCollectionGetOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_WeakCollectionGetOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const WeakCollectionGetOp =
                Operation::Cast_WeakCollectionGetOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_WeakCollectionGetOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Word32PairBinopOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Word32PairBinopOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Word32PairBinopOp =
                Operation::Cast_Word32PairBinopOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Word32PairBinopOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Word64Add3Op(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Word64Add3Op::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Word64Add3Op =
                Operation::Cast_Word64Add3Op_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Word64Add3Op::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Word64AddSub128BinopOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Word64AddSub128BinopOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Word64AddSub128BinopOp =
                Operation::Cast_Word64AddSub128BinopOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Word64AddSub128BinopOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_Word64MulWideOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_Word64MulWideOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const Word64MulWideOp =
                Operation::Cast_Word64MulWideOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_Word64MulWideOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_WordBinopDeoptOnOverflowOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_WordBinopDeoptOnOverflowOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const WordBinopDeoptOnOverflowOp = Operation::Cast_WordBinopDeoptOnOverflowOp_const(
                Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx),
            );
            if OperationT_WordBinopDeoptOnOverflowOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_WordBinopOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_WordBinopOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const WordBinopOp =
                Operation::Cast_WordBinopOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_WordBinopOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateEpoch_WordUnaryOp(this: *mut Self, idx: OpIndex) {
        let mut effects = OperationT_WordUnaryOp::EffectsIfStatic();
        if effects.to_bool() {
            if (*optional_OpEffects::value(&raw mut effects)).can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        } else {
            let op: *const WordUnaryOp =
                Operation::Cast_WordUnaryOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), idx));
            if OperationT_WordUnaryOp::Effects().can_write() {
                (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn Bind(this: *mut Self, block: *mut Block) {
        Self::RecordOldEpochAndSetNew(this, block);
        Self::ResetToBlock(this, block);
        ZoneVector_Block_ptr::push_back(&raw mut (*this).dominator_path_, &raw const block);
        internal_ZoneVector_Entry_ptr_8392b::push_back(
            &raw mut (*this).depths_heads_,
            &mut std::ptr::null_mut::<ValueNumberingReducer_c194_Entry>(),
        );
    }

    #[inline]
    pub unsafe fn RecordOldEpochAndSetNew(this: *mut Self, block: *mut Block) {
        // Recording epoch for previous block.
        if !(*this).current_block_.is_null() {
            *GrowingSidetable_i32_BlockIndex::op_index(
                &raw mut (*this).block_end_epochs_.base,
                Block::index((*this).current_block_),
            ) = (*this).current_epoch_;
        }
        let mut max_predecessor_epoch: i32 = 0;
        {
            rt::large!(range_1, SmallVector_Block_ptr_8);
            Block::Predecessors(range_1, block);
            let ___range4 = rt::guard(range_1);
            for pred in rt::values(SmallVector_Block_ptr_8::begin(range_1), SmallVector_Block_ptr_8::end(range_1)) {
                if *GrowingSidetable_i32_BlockIndex::op_index(
                    &raw mut (*this).block_end_epochs_.base,
                    Block::index(pred),
                ) != 0
                {
                    max_predecessor_epoch = max_predecessor_epoch.max(*GrowingSidetable_i32_BlockIndex::op_index(
                        &raw mut (*this).block_end_epochs_.base,
                        Block::index(pred),
                    ));
                }
            }
        }
        (*this).current_epoch_ = max_predecessor_epoch;
        (*this).current_block_ = block;
        if Block::IsLoop(block) {
            // We assume that the backedge might invalidate everything that requires
            // an epoch check. So, we increment the current_epoch, thus guaranteeing
            // that we won't replace any CanRead operation in the loop by an operation
            // from before the loop.
            (*this).current_epoch_ = (*this).current_epoch_.wrapping_add(1);
        }
    }

    // Resets {table_} up to the first dominator of {block} that it contains.
    #[inline]
    pub unsafe fn ResetToBlock(this: *mut Self, block: *mut Block) {
        let mut target =
            RandomAccessStackDominatorNode_Block::GetDominator(block as *const RandomAccessStackDominatorNode_Block);
        while !ZoneVector_Block_ptr::empty(&raw const (*this).dominator_path_)
            && !target.is_null()
            && *ZoneVector_Block_ptr::back(&raw mut (*this).dominator_path_) != target
        {
            if RandomAccessStackDominatorNode_Block::Depth(
                *ZoneVector_Block_ptr::back(&raw mut (*this).dominator_path_)
                    as *const RandomAccessStackDominatorNode_Block,
            ) > RandomAccessStackDominatorNode_Block::Depth(target as *const RandomAccessStackDominatorNode_Block)
            {
                Self::ClearCurrentDepthEntries(this);
            } else if RandomAccessStackDominatorNode_Block::Depth(*ZoneVector_Block_ptr::back(
                &raw mut (*this).dominator_path_,
            )
                as *const RandomAccessStackDominatorNode_Block)
                < RandomAccessStackDominatorNode_Block::Depth(target as *const RandomAccessStackDominatorNode_Block)
            {
                target = RandomAccessStackDominatorNode_Block::GetDominator(
                    target as *const RandomAccessStackDominatorNode_Block,
                );
            } else {
                // {target} and {dominator_path.back} have the same depth but are not
                // equal, so we go one level up for both.
                Self::ClearCurrentDepthEntries(this);
                target = RandomAccessStackDominatorNode_Block::GetDominator(
                    target as *const RandomAccessStackDominatorNode_Block,
                );
            }
        }
    }

    pub const kMaxEpoch: i32 = i32::MAX;
}

// TODO(dmercadier): Once the mapping from Operations to Blocks has been added
// to turboshaft, remove the `block` field from the `Entry` structure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducer_c194_Entry {
    pub value: OpIndex,
    pub block: BlockIndex,
    pub hash: usize,
    pub depth_neighboring_entry: *mut ValueNumberingReducer_c194_Entry,
    pub epoch: i32,
}

impl ValueNumberingReducer_c194_Entry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            value: OpIndex::new(),
            block: BlockIndex::new(),
            hash: 0,
            depth_neighboring_entry: std::ptr::null_mut::<Self>(),
            epoch: ValueNumberingReducer_c194::kMaxEpoch,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_op_assign_Entry_ref_955d4(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).value = (*p1).value;
        (*this).block = (*p1).block;
        (*this).hash = (*p1).hash;
        (*this).depth_neighboring_entry = (*p1).depth_neighboring_entry;
        (*this).epoch = (*p1).epoch;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_op_assign_Entry_ref_319a0(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).value = (*p1).value;
        (*this).block = (*p1).block;
        (*this).hash = (*p1).hash;
        (*this).depth_neighboring_entry = (*p1).depth_neighboring_entry;
        (*this).epoch = (*p1).epoch;
        this
    }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { (*this).hash == 0 }
}

impl ValueNumberingReducer_c194 {
    #[inline]
    pub unsafe fn EffectsAllowGVN(this: *mut Self, effects: OpEffects) -> bool {
        OpEffects::IsSubsetOf(
            &raw const effects,
            OpEffects::new().CanDependOnChecks().CanChangeControlFlow().CanAllocateWithoutIdentity().CanReadMemory(),
        )
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_AbortCSADcheckOp(this: *mut Self, op: *const AbortCSADcheckOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_AbortCSADcheckOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_AllocateOp(this: *mut Self, op: *const AllocateOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_AllocateOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_AnyConvertExternOp(this: *mut Self, op: *const AnyConvertExternOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_AnyConvertExternOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ArgumentsLengthOp(this: *mut Self, op: *const ArgumentsLengthOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_ArgumentsLengthOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ArrayAtomicRMWOp(this: *mut Self, op: *const ArrayAtomicRMWOp) -> bool {
        Self::EffectsAllowGVN(this, ArrayAtomicRMWOp::Effects(op))
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ArrayGetOp(this: *mut Self, op: *const ArrayGetOp) -> bool {
        Self::EffectsAllowGVN(this, ArrayGetOp::Effects(op))
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ArrayLengthOp(this: *mut Self, op: *const ArrayLengthOp) -> bool {
        Self::EffectsAllowGVN(this, ArrayLengthOp::Effects(op))
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ArraySetOp(this: *mut Self, op: *const ArraySetOp) -> bool {
        Self::EffectsAllowGVN(this, ArraySetOp::Effects(op))
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_AssertNotNullOp(this: *mut Self, op: *const AssertNotNullOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_AssertNotNullOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_AssumeMapOp(this: *mut Self, op: *const AssumeMapOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_AssumeMapOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_AtomicRMWOp(this: *mut Self, op: *const AtomicRMWOp) -> bool {
        Self::EffectsAllowGVN(this, AtomicRMWOp::Effects(op))
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_AtomicWord32PairOp(this: *mut Self, op: *const AtomicWord32PairOp) -> bool {
        Self::EffectsAllowGVN(this, AtomicWord32PairOp::Effects(op))
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_BigIntBinopOp(this: *mut Self, op: *const BigIntBinopOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_BigIntBinopOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_BigIntComparisonOp(this: *mut Self, op: *const BigIntComparisonOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_BigIntComparisonOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_BigIntUnaryOp(this: *mut Self, op: *const BigIntUnaryOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_BigIntUnaryOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_BitcastWord32PairToFloat64Op(
        this: *mut Self,
        op: *const BitcastWord32PairToFloat64Op,
    ) -> bool {
        Self::EffectsAllowGVN(this, OperationT_BitcastWord32PairToFloat64Op::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ChangeOp(this: *mut Self, op: *const ChangeOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_ChangeOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ChangeOrDeoptOp(this: *mut Self, op: *const ChangeOrDeoptOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_ChangeOrDeoptOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_CheckEqualsInternalizedStringOp(
        this: *mut Self,
        op: *const CheckEqualsInternalizedStringOp,
    ) -> bool {
        Self::EffectsAllowGVN(this, OperationT_CheckEqualsInternalizedStringOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_CheckHomomorphicOp(this: *mut Self, op: *const CheckHomomorphicOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_CheckHomomorphicOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_CheckMaglevTypeOp(this: *mut Self, op: *const CheckMaglevTypeOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_CheckMaglevTypeOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_CheckMapsOp(this: *mut Self, op: *const CheckMapsOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_CheckMapsOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_CheckTurboshaftTypeOfOp(this: *mut Self, op: *const CheckTurboshaftTypeOfOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_CheckTurboshaftTypeOfOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_CheckedClosureOp(this: *mut Self, op: *const CheckedClosureOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_CheckedClosureOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_CompareMapsOp(this: *mut Self, op: *const CompareMapsOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_CompareMapsOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ComparisonOp(this: *mut Self, op: *const ComparisonOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_ComparisonOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ConstantOp(this: *mut Self, op: *const ConstantOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_ConstantOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ConvertJSPrimitiveToObjectOp(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToObjectOp,
    ) -> bool {
        Self::EffectsAllowGVN(this, OperationT_ConvertJSPrimitiveToObjectOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ConvertJSPrimitiveToUntaggedOp(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToUntaggedOp,
    ) -> bool {
        Self::EffectsAllowGVN(this, OperationT_ConvertJSPrimitiveToUntaggedOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_8c14(this: *mut Self, op: *const ConvertJSPrimitiveToUntaggedOrDeoptOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_83b8::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ConvertOp(this: *mut Self, op: *const ConvertOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_ConvertOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ConvertUntaggedToJSPrimitiveOp(
        this: *mut Self,
        op: *const ConvertUntaggedToJSPrimitiveOp,
    ) -> bool {
        Self::EffectsAllowGVN(this, OperationT_ConvertUntaggedToJSPrimitiveOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ConvertWordToSmiOrDeoptOp(
        this: *mut Self,
        op: *const ConvertWordToSmiOrDeoptOp,
    ) -> bool {
        Self::EffectsAllowGVN(this, OperationT_ConvertWordToSmiOrDeoptOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_DeadOp(this: *mut Self, op: *const DeadOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_DeadOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_DebugBreakOp(this: *mut Self, op: *const DebugBreakOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_DebugBreakOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_DebugPrintOp(this: *mut Self, op: *const DebugPrintOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_DebugPrintOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_DeoptimizeIfOp(this: *mut Self, op: *const DeoptimizeIfOp) -> bool {
        // GVNing DeoptimizeIf even though its effect would otherwise prevent it.
        true
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_DoubleArrayMinMaxOp(this: *mut Self, op: *const DoubleArrayMinMaxOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_DoubleArrayMinMaxOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_EnsureWritableFastElementsOp(
        this: *mut Self,
        op: *const EnsureWritableFastElementsOp,
    ) -> bool {
        Self::EffectsAllowGVN(this, OperationT_EnsureWritableFastElementsOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ExternConvertAnyOp(this: *mut Self, op: *const ExternConvertAnyOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_ExternConvertAnyOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_FindOrderedHashEntryOp(this: *mut Self, op: *const FindOrderedHashEntryOp) -> bool {
        Self::EffectsAllowGVN(this, FindOrderedHashEntryOp::Effects(op))
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Float64SameValueOp(this: *mut Self, op: *const Float64SameValueOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Float64SameValueOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_FloatBinopOp(this: *mut Self, op: *const FloatBinopOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_FloatBinopOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_FloatIsOp(this: *mut Self, op: *const FloatIsOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_FloatIsOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_FloatUnaryOp(this: *mut Self, op: *const FloatUnaryOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_FloatUnaryOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_FrameConstantOp(this: *mut Self, op: *const FrameConstantOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_FrameConstantOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_FrameStateOp(this: *mut Self, op: *const FrameStateOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_FrameStateOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_c8e5(this: *mut Self, op: *const GetContinuationPreservedEmbedderDataOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_b460::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_GlobalGetOp(this: *mut Self, op: *const GlobalGetOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_GlobalGetOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_GlobalSetOp(this: *mut Self, op: *const GlobalSetOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_GlobalSetOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_IsNullOp(this: *mut Self, op: *const IsNullOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_IsNullOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_IsRootConstantOp(this: *mut Self, op: *const IsRootConstantOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_IsRootConstantOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_JSStackCheckOp(this: *mut Self, op: *const JSStackCheckOp) -> bool {
        Self::EffectsAllowGVN(this, JSStackCheckOp::Effects(op))
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_LoadDataViewElementOp(this: *mut Self, op: *const LoadDataViewElementOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_LoadDataViewElementOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_LoadExternalPointerOp(this: *mut Self, op: *const LoadExternalPointerOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_LoadExternalPointerOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_LoadFieldByIndexOp(this: *mut Self, op: *const LoadFieldByIndexOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_LoadFieldByIndexOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_LoadMessageOp(this: *mut Self, op: *const LoadMessageOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_LoadMessageOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_LoadOp(this: *mut Self, op: *const LoadOp) -> bool {
        if !LoadOp::index(op).base.valid() && (*op).offset as usize == offset_of!(HeapObject, map_) {
            // We don't GVN loads at offset kMapOffset, because they could be string
            // maps loads, which can get invalidated on GCs and we don't increment
            // {current_epoch_} on operations that can_allocate but only on those
            // that can_write.
            return false;
        }
        Self::EffectsAllowGVN(this, LoadOp::Effects(op))
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_LoadRootRegisterOp(this: *mut Self, op: *const LoadRootRegisterOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_LoadRootRegisterOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_LoadStackArgumentOp(this: *mut Self, op: *const LoadStackArgumentOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_LoadStackArgumentOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_LoadStackPointerOp(this: *mut Self, op: *const LoadStackPointerOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_LoadStackPointerOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_LoadTrustedPointerOp(this: *mut Self, op: *const LoadTrustedPointerOp) -> bool {
        Self::EffectsAllowGVN(this, LoadTrustedPointerOp::Effects(op))
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_LoadTypedElementOp(this: *mut Self, op: *const LoadTypedElementOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_LoadTypedElementOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_MajorGCForCompilerTestingOp(
        this: *mut Self,
        op: *const MajorGCForCompilerTestingOp,
    ) -> bool {
        Self::EffectsAllowGVN(this, OperationT_MajorGCForCompilerTestingOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_MakeTupleOp(this: *mut Self, op: *const MakeTupleOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_MakeTupleOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_MaybeGrowFastElementsOp(this: *mut Self, op: *const MaybeGrowFastElementsOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_MaybeGrowFastElementsOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_MemoryBarrierOp(this: *mut Self, op: *const MemoryBarrierOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_MemoryBarrierOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_MemoryCopyOp(this: *mut Self, op: *const MemoryCopyOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_MemoryCopyOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_MemoryFillOp(this: *mut Self, op: *const MemoryFillOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_MemoryFillOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_NewArgumentsElementsOp(this: *mut Self, op: *const NewArgumentsElementsOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_NewArgumentsElementsOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_NewArrayOp(this: *mut Self, op: *const NewArrayOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_NewArrayOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_NewConsStringOp(this: *mut Self, op: *const NewConsStringOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_NewConsStringOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_NullOp(this: *mut Self, op: *const NullOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_NullOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ObjectIsNumericValueOp(this: *mut Self, op: *const ObjectIsNumericValueOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_ObjectIsNumericValueOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ObjectIsOp(this: *mut Self, op: *const ObjectIsOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_ObjectIsOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_OsrValueOp(this: *mut Self, op: *const OsrValueOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_OsrValueOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_OverflowCheckedBinopOp(this: *mut Self, op: *const OverflowCheckedBinopOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_OverflowCheckedBinopOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_OverflowCheckedUnaryOp(this: *mut Self, op: *const OverflowCheckedUnaryOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_OverflowCheckedUnaryOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ParameterOp(this: *mut Self, op: *const ParameterOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_ParameterOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_PauseOp(this: *mut Self, op: *const PauseOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_PauseOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_PhiOp(this: *mut Self, op: *const PhiOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_PhiOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_PrepareForLoopOp(this: *mut Self, op: *const PrepareForLoopOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_PrepareForLoopOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ProcessWasmArgumentOp(this: *mut Self, op: *const ProcessWasmArgumentOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_ProcessWasmArgumentOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ProjectionOp(this: *mut Self, op: *const ProjectionOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_ProjectionOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_RetainOp(this: *mut Self, op: *const RetainOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_RetainOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_RootConstantOp(this: *mut Self, op: *const RootConstantOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_RootConstantOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_RttCanonOp(this: *mut Self, op: *const RttCanonOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_RttCanonOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_RuntimeAbortOp(this: *mut Self, op: *const RuntimeAbortOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_RuntimeAbortOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_SameValueOp(this: *mut Self, op: *const SameValueOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_SameValueOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_SelectOp(this: *mut Self, op: *const SelectOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_SelectOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_bda6(this: *mut Self, op: *const SetContinuationPreservedEmbedderDataOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_ce60::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_SetStackPointerOp(this: *mut Self, op: *const SetStackPointerOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_SetStackPointerOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_ShiftOp(this: *mut Self, op: *const ShiftOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_ShiftOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd128BinopOp(this: *mut Self, op: *const Simd128BinopOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd128BinopOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd128ConstantOp(this: *mut Self, op: *const Simd128ConstantOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd128ConstantOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd128ExtractLaneOp(this: *mut Self, op: *const Simd128ExtractLaneOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd128ExtractLaneOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd128LaneMemoryOp(this: *mut Self, op: *const Simd128LaneMemoryOp) -> bool {
        Self::EffectsAllowGVN(this, Simd128LaneMemoryOp::Effects(op))
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd128LoadPairDeinterleaveOp(
        this: *mut Self,
        op: *const Simd128LoadPairDeinterleaveOp,
    ) -> bool {
        Self::EffectsAllowGVN(this, Simd128LoadPairDeinterleaveOp::Effects(op))
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd128LoadTransformOp(this: *mut Self, op: *const Simd128LoadTransformOp) -> bool {
        Self::EffectsAllowGVN(this, Simd128LoadTransformOp::Effects(op))
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd128MoveLaneOp(this: *mut Self, op: *const Simd128MoveLaneOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd128MoveLaneOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd128ReduceOp(this: *mut Self, op: *const Simd128ReduceOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd128ReduceOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd128ReplaceLaneOp(this: *mut Self, op: *const Simd128ReplaceLaneOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd128ReplaceLaneOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd128ShiftOp(this: *mut Self, op: *const Simd128ShiftOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd128ShiftOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd128ShuffleOp(this: *mut Self, op: *const Simd128ShuffleOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd128ShuffleOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd128SplatOp(this: *mut Self, op: *const Simd128SplatOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd128SplatOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd128TernaryOp(this: *mut Self, op: *const Simd128TernaryOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd128TernaryOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd128TestOp(this: *mut Self, op: *const Simd128TestOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd128TestOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd128UnaryOp(this: *mut Self, op: *const Simd128UnaryOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd128UnaryOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd256BinopOp(this: *mut Self, op: *const Simd256BinopOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd256BinopOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd256ConstantOp(this: *mut Self, op: *const Simd256ConstantOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd256ConstantOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd256Extract128LaneOp(this: *mut Self, op: *const Simd256Extract128LaneOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd256Extract128LaneOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd256LoadTransformOp(this: *mut Self, op: *const Simd256LoadTransformOp) -> bool {
        Self::EffectsAllowGVN(this, Simd256LoadTransformOp::Effects(op))
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd256ShiftOp(this: *mut Self, op: *const Simd256ShiftOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd256ShiftOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd256ShufdOp(this: *mut Self, op: *const Simd256ShufdOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd256ShufdOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd256ShufpsOp(this: *mut Self, op: *const Simd256ShufpsOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd256ShufpsOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd256SplatOp(this: *mut Self, op: *const Simd256SplatOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd256SplatOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd256TernaryOp(this: *mut Self, op: *const Simd256TernaryOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd256TernaryOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd256UnaryOp(this: *mut Self, op: *const Simd256UnaryOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd256UnaryOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Simd256UnpackOp(this: *mut Self, op: *const Simd256UnpackOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Simd256UnpackOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_SimdPack128To256Op(this: *mut Self, op: *const SimdPack128To256Op) -> bool {
        Self::EffectsAllowGVN(this, OperationT_SimdPack128To256Op::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_StackPointerGreaterThanOp(
        this: *mut Self,
        op: *const StackPointerGreaterThanOp,
    ) -> bool {
        Self::EffectsAllowGVN(this, OperationT_StackPointerGreaterThanOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_StackSlotOp(this: *mut Self, op: *const StackSlotOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_StackSlotOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_StaticAssertOp(this: *mut Self, op: *const StaticAssertOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_StaticAssertOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_StoreDataViewElementOp(this: *mut Self, op: *const StoreDataViewElementOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_StoreDataViewElementOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_StoreMessageOp(this: *mut Self, op: *const StoreMessageOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_StoreMessageOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_StoreOp(this: *mut Self, op: *const StoreOp) -> bool {
        Self::EffectsAllowGVN(this, StoreOp::Effects(op))
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_StoreTypedElementOp(this: *mut Self, op: *const StoreTypedElementOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_StoreTypedElementOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_StringAsWtf16Op(this: *mut Self, op: *const StringAsWtf16Op) -> bool {
        Self::EffectsAllowGVN(this, OperationT_StringAsWtf16Op::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_StringAtOp(this: *mut Self, op: *const StringAtOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_StringAtOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_StringComparisonOp(this: *mut Self, op: *const StringComparisonOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_StringComparisonOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_StringConcatOp(this: *mut Self, op: *const StringConcatOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_StringConcatOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_StringFromCodePointAtOp(this: *mut Self, op: *const StringFromCodePointAtOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_StringFromCodePointAtOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_StringIndexOfOp(this: *mut Self, op: *const StringIndexOfOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_StringIndexOfOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_StringLengthOp(this: *mut Self, op: *const StringLengthOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_StringLengthOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_StringOrOddballStrictEqualOp(
        this: *mut Self,
        op: *const StringOrOddballStrictEqualOp,
    ) -> bool {
        Self::EffectsAllowGVN(this, OperationT_StringOrOddballStrictEqualOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_StringSliceOp(this: *mut Self, op: *const StringSliceOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_StringSliceOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_StringSubstringOp(this: *mut Self, op: *const StringSubstringOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_StringSubstringOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_StructAtomicRMWOp(this: *mut Self, op: *const StructAtomicRMWOp) -> bool {
        Self::EffectsAllowGVN(this, StructAtomicRMWOp::Effects(op))
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_StructGetOp(this: *mut Self, op: *const StructGetOp) -> bool {
        Self::EffectsAllowGVN(this, StructGetOp::Effects(op))
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_StructSetOp(this: *mut Self, op: *const StructSetOp) -> bool {
        Self::EffectsAllowGVN(this, StructSetOp::Effects(op))
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_TaggedBitcastOp(this: *mut Self, op: *const TaggedBitcastOp) -> bool {
        Self::EffectsAllowGVN(this, TaggedBitcastOp::Effects(op))
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_TransitionAndStoreArrayElementOp(
        this: *mut Self,
        op: *const TransitionAndStoreArrayElementOp,
    ) -> bool {
        Self::EffectsAllowGVN(this, OperationT_TransitionAndStoreArrayElementOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_TransitionElementsKindOp(
        this: *mut Self,
        op: *const TransitionElementsKindOp,
    ) -> bool {
        Self::EffectsAllowGVN(this, OperationT_TransitionElementsKindOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_0c7c(this: *mut Self, op: *const TransitionElementsKindOrCheckMapOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_f9dd::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_TrapIfOp(this: *mut Self, op: *const TrapIfOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_TrapIfOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_TruncateJSPrimitiveToUntaggedOp(
        this: *mut Self,
        op: *const TruncateJSPrimitiveToUntaggedOp,
    ) -> bool {
        Self::EffectsAllowGVN(this, OperationT_TruncateJSPrimitiveToUntaggedOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_f561(this: *mut Self, op: *const TruncateJSPrimitiveToWord32OrDeoptOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_8435::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_TryChangeOp(this: *mut Self, op: *const TryChangeOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_TryChangeOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_TypedArrayLengthOp(this: *mut Self, op: *const TypedArrayLengthOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_TypedArrayLengthOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_WasmAllocateArrayOp(this: *mut Self, op: *const WasmAllocateArrayOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_WasmAllocateArrayOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_WasmAllocateStructOp(this: *mut Self, op: *const WasmAllocateStructOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_WasmAllocateStructOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_WasmFXArgBufferOp(this: *mut Self, op: *const WasmFXArgBufferOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_WasmFXArgBufferOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_WasmIncCoverageCounterOp(
        this: *mut Self,
        op: *const WasmIncCoverageCounterOp,
    ) -> bool {
        Self::EffectsAllowGVN(this, OperationT_WasmIncCoverageCounterOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_WasmRefFuncOp(this: *mut Self, op: *const WasmRefFuncOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_WasmRefFuncOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_WasmStackCheckOp(this: *mut Self, op: *const WasmStackCheckOp) -> bool {
        Self::EffectsAllowGVN(this, WasmStackCheckOp::Effects(op))
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_WasmTypeAnnotationOp(this: *mut Self, op: *const WasmTypeAnnotationOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_WasmTypeAnnotationOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_WasmTypeCastOp(this: *mut Self, op: *const WasmTypeCastOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_WasmTypeCastOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_WasmTypeCheckOp(this: *mut Self, op: *const WasmTypeCheckOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_WasmTypeCheckOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_WeakCollectionGetOp(this: *mut Self, op: *const WeakCollectionGetOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_WeakCollectionGetOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Word32PairBinopOp(this: *mut Self, op: *const Word32PairBinopOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Word32PairBinopOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Word64Add3Op(this: *mut Self, op: *const Word64Add3Op) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Word64Add3Op::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Word64AddSub128BinopOp(this: *mut Self, op: *const Word64AddSub128BinopOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Word64AddSub128BinopOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_Word64MulWideOp(this: *mut Self, op: *const Word64MulWideOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_Word64MulWideOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_WordBinopDeoptOnOverflowOp(
        this: *mut Self,
        op: *const WordBinopDeoptOnOverflowOp,
    ) -> bool {
        Self::EffectsAllowGVN(this, OperationT_WordBinopDeoptOnOverflowOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_WordBinopOp(this: *mut Self, op: *const WordBinopOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_WordBinopOp::Effects())
    }

    #[inline]
    pub unsafe fn EffectsAllowGVN_WordUnaryOp(this: *mut Self, op: *const WordUnaryOp) -> bool {
        Self::EffectsAllowGVN(this, OperationT_WordUnaryOp::Effects())
    }

    #[inline]
    pub unsafe fn AddOrFind_AbortCSADcheckOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const AbortCSADcheckOp = Operation::Cast_AbortCSADcheckOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_AbortCSADcheckOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_AbortCSADcheckOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_AllocateOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const AllocateOp =
            Operation::Cast_AllocateOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_AllocateOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_AllocateOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_AnyConvertExternOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const AnyConvertExternOp = Operation::Cast_AnyConvertExternOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_AnyConvertExternOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_AnyConvertExternOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ArgumentsLengthOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ArgumentsLengthOp = Operation::Cast_ArgumentsLengthOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_ArgumentsLengthOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ArgumentsLengthOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ArrayAtomicRMWOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ArrayAtomicRMWOp = Operation::Cast_ArrayAtomicRMWOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_ArrayAtomicRMWOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ArrayAtomicRMWOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ArrayGetOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ArrayGetOp =
            Operation::Cast_ArrayGetOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_ArrayGetOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ArrayGetOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ArrayLengthOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ArrayLengthOp = Operation::Cast_ArrayLengthOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_ArrayLengthOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ArrayLengthOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ArraySetOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ArraySetOp =
            Operation::Cast_ArraySetOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_ArraySetOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ArraySetOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_AssertNotNullOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const AssertNotNullOp = Operation::Cast_AssertNotNullOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_AssertNotNullOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_AssertNotNullOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_AssumeMapOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const AssumeMapOp =
            Operation::Cast_AssumeMapOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_AssumeMapOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_AssumeMapOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_AtomicRMWOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const AtomicRMWOp =
            Operation::Cast_AtomicRMWOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_AtomicRMWOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_AtomicRMWOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_AtomicWord32PairOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const AtomicWord32PairOp = Operation::Cast_AtomicWord32PairOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_AtomicWord32PairOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_AtomicWord32PairOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_BigIntBinopOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const BigIntBinopOp = Operation::Cast_BigIntBinopOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_BigIntBinopOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_BigIntBinopOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_BigIntComparisonOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const BigIntComparisonOp = Operation::Cast_BigIntComparisonOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_BigIntComparisonOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_BigIntComparisonOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_BigIntUnaryOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const BigIntUnaryOp = Operation::Cast_BigIntUnaryOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_BigIntUnaryOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_BigIntUnaryOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_BitcastWord32PairToFloat64Op(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const BitcastWord32PairToFloat64Op = Operation::Cast_BitcastWord32PairToFloat64Op(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_BitcastWord32PairToFloat64Op(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_BitcastWord32PairToFloat64Op(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ChangeOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ChangeOp =
            Operation::Cast_ChangeOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_ChangeOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ChangeOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ChangeOrDeoptOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ChangeOrDeoptOp = Operation::Cast_ChangeOrDeoptOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_ChangeOrDeoptOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ChangeOrDeoptOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_CheckEqualsInternalizedStringOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const CheckEqualsInternalizedStringOp = Operation::Cast_CheckEqualsInternalizedStringOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_CheckEqualsInternalizedStringOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_CheckEqualsInternalizedStringOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_CheckHomomorphicOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const CheckHomomorphicOp = Operation::Cast_CheckHomomorphicOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_CheckHomomorphicOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_CheckHomomorphicOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_CheckMaglevTypeOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const CheckMaglevTypeOp = Operation::Cast_CheckMaglevTypeOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_CheckMaglevTypeOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_CheckMaglevTypeOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_CheckMapsOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const CheckMapsOp =
            Operation::Cast_CheckMapsOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_CheckMapsOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_CheckMapsOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_CheckTurboshaftTypeOfOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const CheckTurboshaftTypeOfOp = Operation::Cast_CheckTurboshaftTypeOfOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_CheckTurboshaftTypeOfOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_CheckTurboshaftTypeOfOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_CheckedClosureOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const CheckedClosureOp = Operation::Cast_CheckedClosureOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_CheckedClosureOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_CheckedClosureOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_CompareMapsOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const CompareMapsOp = Operation::Cast_CompareMapsOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_CompareMapsOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_CompareMapsOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ComparisonOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ComparisonOp = Operation::Cast_ComparisonOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_ComparisonOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ComparisonOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ConstantOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ConstantOp =
            Operation::Cast_ConstantOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_ConstantOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ConstantOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ConvertJSPrimitiveToObjectOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ConvertJSPrimitiveToObjectOp = Operation::Cast_ConvertJSPrimitiveToObjectOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_ConvertJSPrimitiveToObjectOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ConvertJSPrimitiveToObjectOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ConvertJSPrimitiveToUntaggedOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ConvertJSPrimitiveToUntaggedOp = Operation::Cast_ConvertJSPrimitiveToUntaggedOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_ConvertJSPrimitiveToUntaggedOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ConvertJSPrimitiveToUntaggedOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_873a(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ConvertJSPrimitiveToUntaggedOrDeoptOp =
            Operation::Cast_7eaf(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_8c14(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_b9b1(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ConvertOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ConvertOp =
            Operation::Cast_ConvertOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_ConvertOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ConvertOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ConvertUntaggedToJSPrimitiveOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ConvertUntaggedToJSPrimitiveOp = Operation::Cast_ConvertUntaggedToJSPrimitiveOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_ConvertUntaggedToJSPrimitiveOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ConvertUntaggedToJSPrimitiveOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ConvertWordToSmiOrDeoptOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ConvertWordToSmiOrDeoptOp = Operation::Cast_ConvertWordToSmiOrDeoptOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_ConvertWordToSmiOrDeoptOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ConvertWordToSmiOrDeoptOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_DeadOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const DeadOp =
            Operation::Cast_DeadOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_DeadOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_DeadOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_DebugBreakOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const DebugBreakOp = Operation::Cast_DebugBreakOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_DebugBreakOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_DebugBreakOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_DebugPrintOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const DebugPrintOp = Operation::Cast_DebugPrintOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_DebugPrintOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_DebugPrintOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_DeoptimizeIfOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const DeoptimizeIfOp = Operation::Cast_DeoptimizeIfOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_DeoptimizeIfOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_DeoptimizeIfOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_DoubleArrayMinMaxOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const DoubleArrayMinMaxOp = Operation::Cast_DoubleArrayMinMaxOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_DoubleArrayMinMaxOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_DoubleArrayMinMaxOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_EnsureWritableFastElementsOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const EnsureWritableFastElementsOp = Operation::Cast_EnsureWritableFastElementsOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_EnsureWritableFastElementsOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_EnsureWritableFastElementsOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ExternConvertAnyOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ExternConvertAnyOp = Operation::Cast_ExternConvertAnyOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_ExternConvertAnyOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ExternConvertAnyOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_FindOrderedHashEntryOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const FindOrderedHashEntryOp = Operation::Cast_FindOrderedHashEntryOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_FindOrderedHashEntryOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_FindOrderedHashEntryOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Float64SameValueOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Float64SameValueOp = Operation::Cast_Float64SameValueOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Float64SameValueOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Float64SameValueOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_FloatBinopOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const FloatBinopOp = Operation::Cast_FloatBinopOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_FloatBinopOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_FloatBinopOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_FloatIsOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const FloatIsOp =
            Operation::Cast_FloatIsOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_FloatIsOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_FloatIsOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_FloatUnaryOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const FloatUnaryOp = Operation::Cast_FloatUnaryOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_FloatUnaryOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_FloatUnaryOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_FrameConstantOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const FrameConstantOp = Operation::Cast_FrameConstantOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_FrameConstantOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_FrameConstantOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_FrameStateOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const FrameStateOp = Operation::Cast_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_FrameStateOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_FrameStateOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_2881(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const GetContinuationPreservedEmbedderDataOp =
            Operation::Cast_00d3(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_c8e5(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_72b6(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_GlobalGetOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const GlobalGetOp =
            Operation::Cast_GlobalGetOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_GlobalGetOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_GlobalGetOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_GlobalSetOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const GlobalSetOp =
            Operation::Cast_GlobalSetOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_GlobalSetOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_GlobalSetOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_IsNullOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const IsNullOp =
            Operation::Cast_IsNullOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_IsNullOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_IsNullOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_IsRootConstantOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const IsRootConstantOp = Operation::Cast_IsRootConstantOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_IsRootConstantOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_IsRootConstantOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_JSStackCheckOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const JSStackCheckOp = Operation::Cast_JSStackCheckOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_JSStackCheckOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_JSStackCheckOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_LoadDataViewElementOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const LoadDataViewElementOp = Operation::Cast_LoadDataViewElementOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_LoadDataViewElementOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_LoadDataViewElementOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_LoadExternalPointerOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const LoadExternalPointerOp = Operation::Cast_LoadExternalPointerOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_LoadExternalPointerOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_LoadExternalPointerOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_LoadFieldByIndexOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const LoadFieldByIndexOp = Operation::Cast_LoadFieldByIndexOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_LoadFieldByIndexOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_LoadFieldByIndexOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_LoadMessageOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const LoadMessageOp = Operation::Cast_LoadMessageOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_LoadMessageOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_LoadMessageOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_LoadOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const LoadOp =
            Operation::Cast_LoadOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_LoadOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_LoadOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_LoadRootRegisterOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const LoadRootRegisterOp = Operation::Cast_LoadRootRegisterOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_LoadRootRegisterOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_LoadRootRegisterOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_LoadStackArgumentOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const LoadStackArgumentOp = Operation::Cast_LoadStackArgumentOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_LoadStackArgumentOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_LoadStackArgumentOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_LoadStackPointerOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const LoadStackPointerOp = Operation::Cast_LoadStackPointerOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_LoadStackPointerOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_LoadStackPointerOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_LoadTrustedPointerOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const LoadTrustedPointerOp = Operation::Cast_LoadTrustedPointerOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_LoadTrustedPointerOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_LoadTrustedPointerOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_LoadTypedElementOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const LoadTypedElementOp = Operation::Cast_LoadTypedElementOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_LoadTypedElementOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_LoadTypedElementOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_MajorGCForCompilerTestingOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const MajorGCForCompilerTestingOp = Operation::Cast_MajorGCForCompilerTestingOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_MajorGCForCompilerTestingOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_MajorGCForCompilerTestingOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_MakeTupleOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const MakeTupleOp =
            Operation::Cast_MakeTupleOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_MakeTupleOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_MakeTupleOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_MaybeGrowFastElementsOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const MaybeGrowFastElementsOp = Operation::Cast_MaybeGrowFastElementsOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_MaybeGrowFastElementsOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_MaybeGrowFastElementsOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_MemoryBarrierOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const MemoryBarrierOp = Operation::Cast_MemoryBarrierOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_MemoryBarrierOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_MemoryBarrierOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_MemoryCopyOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const MemoryCopyOp = Operation::Cast_MemoryCopyOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_MemoryCopyOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_MemoryCopyOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_MemoryFillOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const MemoryFillOp = Operation::Cast_MemoryFillOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_MemoryFillOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_MemoryFillOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_NewArgumentsElementsOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const NewArgumentsElementsOp = Operation::Cast_NewArgumentsElementsOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_NewArgumentsElementsOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_NewArgumentsElementsOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_NewArrayOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const NewArrayOp =
            Operation::Cast_NewArrayOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_NewArrayOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_NewArrayOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_NewConsStringOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const NewConsStringOp = Operation::Cast_NewConsStringOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_NewConsStringOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_NewConsStringOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_NullOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const NullOp =
            Operation::Cast_NullOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_NullOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_NullOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ObjectIsNumericValueOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ObjectIsNumericValueOp = Operation::Cast_ObjectIsNumericValueOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_ObjectIsNumericValueOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ObjectIsNumericValueOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ObjectIsOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ObjectIsOp =
            Operation::Cast_ObjectIsOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_ObjectIsOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ObjectIsOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_OsrValueOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const OsrValueOp =
            Operation::Cast_OsrValueOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_OsrValueOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_OsrValueOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_OverflowCheckedBinopOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const OverflowCheckedBinopOp = Operation::Cast_OverflowCheckedBinopOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_OverflowCheckedBinopOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_OverflowCheckedBinopOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_OverflowCheckedUnaryOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const OverflowCheckedUnaryOp = Operation::Cast_OverflowCheckedUnaryOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_OverflowCheckedUnaryOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_OverflowCheckedUnaryOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ParameterOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ParameterOp =
            Operation::Cast_ParameterOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_ParameterOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ParameterOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_PauseOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const PauseOp =
            Operation::Cast_PauseOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_PauseOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_PauseOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_PhiOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const PhiOp =
            Operation::Cast_PhiOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_PhiOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_PhiOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_PrepareForLoopOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const PrepareForLoopOp = Operation::Cast_PrepareForLoopOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_PrepareForLoopOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_PrepareForLoopOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ProcessWasmArgumentOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ProcessWasmArgumentOp = Operation::Cast_ProcessWasmArgumentOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_ProcessWasmArgumentOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ProcessWasmArgumentOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ProjectionOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ProjectionOp = Operation::Cast_ProjectionOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_ProjectionOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ProjectionOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_RetainOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const RetainOp =
            Operation::Cast_RetainOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_RetainOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_RetainOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_RootConstantOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const RootConstantOp = Operation::Cast_RootConstantOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_RootConstantOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_RootConstantOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_RttCanonOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const RttCanonOp =
            Operation::Cast_RttCanonOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_RttCanonOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_RttCanonOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_RuntimeAbortOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const RuntimeAbortOp = Operation::Cast_RuntimeAbortOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_RuntimeAbortOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_RuntimeAbortOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_SameValueOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const SameValueOp =
            Operation::Cast_SameValueOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_SameValueOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_SameValueOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_SelectOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const SelectOp =
            Operation::Cast_SelectOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_SelectOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_SelectOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_32bc(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const SetContinuationPreservedEmbedderDataOp =
            Operation::Cast_e0f9(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_bda6(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_87e8(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_SetStackPointerOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const SetStackPointerOp = Operation::Cast_SetStackPointerOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_SetStackPointerOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_SetStackPointerOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_ShiftOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const ShiftOp =
            Operation::Cast_ShiftOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_ShiftOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_ShiftOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd128BinopOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd128BinopOp = Operation::Cast_Simd128BinopOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd128BinopOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd128BinopOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd128ConstantOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd128ConstantOp = Operation::Cast_Simd128ConstantOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd128ConstantOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd128ConstantOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd128ExtractLaneOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd128ExtractLaneOp = Operation::Cast_Simd128ExtractLaneOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd128ExtractLaneOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd128ExtractLaneOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd128LaneMemoryOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd128LaneMemoryOp = Operation::Cast_Simd128LaneMemoryOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd128LaneMemoryOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd128LaneMemoryOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd128LoadPairDeinterleaveOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd128LoadPairDeinterleaveOp = Operation::Cast_Simd128LoadPairDeinterleaveOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd128LoadPairDeinterleaveOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd128LoadPairDeinterleaveOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd128LoadTransformOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd128LoadTransformOp = Operation::Cast_Simd128LoadTransformOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd128LoadTransformOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd128LoadTransformOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd128MoveLaneOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd128MoveLaneOp = Operation::Cast_Simd128MoveLaneOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd128MoveLaneOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd128MoveLaneOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd128ReduceOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd128ReduceOp = Operation::Cast_Simd128ReduceOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd128ReduceOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd128ReduceOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd128ReplaceLaneOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd128ReplaceLaneOp = Operation::Cast_Simd128ReplaceLaneOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd128ReplaceLaneOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd128ReplaceLaneOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd128ShiftOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd128ShiftOp = Operation::Cast_Simd128ShiftOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd128ShiftOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd128ShiftOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd128ShuffleOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd128ShuffleOp = Operation::Cast_Simd128ShuffleOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd128ShuffleOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd128ShuffleOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd128SplatOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd128SplatOp = Operation::Cast_Simd128SplatOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd128SplatOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd128SplatOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd128TernaryOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd128TernaryOp = Operation::Cast_Simd128TernaryOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd128TernaryOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd128TernaryOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd128TestOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd128TestOp = Operation::Cast_Simd128TestOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd128TestOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd128TestOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd128UnaryOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd128UnaryOp = Operation::Cast_Simd128UnaryOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd128UnaryOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd128UnaryOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd256BinopOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd256BinopOp = Operation::Cast_Simd256BinopOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd256BinopOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd256BinopOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd256ConstantOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd256ConstantOp = Operation::Cast_Simd256ConstantOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd256ConstantOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd256ConstantOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd256Extract128LaneOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd256Extract128LaneOp = Operation::Cast_Simd256Extract128LaneOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd256Extract128LaneOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd256Extract128LaneOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd256LoadTransformOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd256LoadTransformOp = Operation::Cast_Simd256LoadTransformOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd256LoadTransformOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd256LoadTransformOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd256ShiftOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd256ShiftOp = Operation::Cast_Simd256ShiftOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd256ShiftOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd256ShiftOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd256ShufdOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd256ShufdOp = Operation::Cast_Simd256ShufdOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd256ShufdOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd256ShufdOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd256ShufpsOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd256ShufpsOp = Operation::Cast_Simd256ShufpsOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd256ShufpsOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd256ShufpsOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd256SplatOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd256SplatOp = Operation::Cast_Simd256SplatOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd256SplatOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd256SplatOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd256TernaryOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd256TernaryOp = Operation::Cast_Simd256TernaryOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd256TernaryOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd256TernaryOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd256UnaryOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd256UnaryOp = Operation::Cast_Simd256UnaryOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd256UnaryOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd256UnaryOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Simd256UnpackOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Simd256UnpackOp = Operation::Cast_Simd256UnpackOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Simd256UnpackOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Simd256UnpackOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_SimdPack128To256Op(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const SimdPack128To256Op = Operation::Cast_SimdPack128To256Op(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_SimdPack128To256Op(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_SimdPack128To256Op(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_StackPointerGreaterThanOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const StackPointerGreaterThanOp = Operation::Cast_StackPointerGreaterThanOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_StackPointerGreaterThanOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_StackPointerGreaterThanOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_StackSlotOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const StackSlotOp =
            Operation::Cast_StackSlotOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_StackSlotOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_StackSlotOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_StaticAssertOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const StaticAssertOp = Operation::Cast_StaticAssertOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_StaticAssertOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_StaticAssertOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_StoreDataViewElementOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const StoreDataViewElementOp = Operation::Cast_StoreDataViewElementOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_StoreDataViewElementOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_StoreDataViewElementOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_StoreMessageOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const StoreMessageOp = Operation::Cast_StoreMessageOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_StoreMessageOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_StoreMessageOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_StoreOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const StoreOp =
            Operation::Cast_StoreOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_StoreOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_StoreOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_StoreTypedElementOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const StoreTypedElementOp = Operation::Cast_StoreTypedElementOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_StoreTypedElementOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_StoreTypedElementOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_StringAsWtf16Op(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const StringAsWtf16Op = Operation::Cast_StringAsWtf16Op(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_StringAsWtf16Op(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_StringAsWtf16Op(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_StringAtOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const StringAtOp =
            Operation::Cast_StringAtOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_StringAtOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_StringAtOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_StringComparisonOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const StringComparisonOp = Operation::Cast_StringComparisonOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_StringComparisonOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_StringComparisonOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_StringConcatOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const StringConcatOp = Operation::Cast_StringConcatOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_StringConcatOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_StringConcatOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_StringFromCodePointAtOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const StringFromCodePointAtOp = Operation::Cast_StringFromCodePointAtOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_StringFromCodePointAtOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_StringFromCodePointAtOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_StringIndexOfOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const StringIndexOfOp = Operation::Cast_StringIndexOfOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_StringIndexOfOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_StringIndexOfOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_StringLengthOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const StringLengthOp = Operation::Cast_StringLengthOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_StringLengthOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_StringLengthOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_StringOrOddballStrictEqualOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const StringOrOddballStrictEqualOp = Operation::Cast_StringOrOddballStrictEqualOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_StringOrOddballStrictEqualOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_StringOrOddballStrictEqualOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_StringSliceOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const StringSliceOp = Operation::Cast_StringSliceOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_StringSliceOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_StringSliceOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_StringSubstringOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const StringSubstringOp = Operation::Cast_StringSubstringOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_StringSubstringOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_StringSubstringOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_StructAtomicRMWOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const StructAtomicRMWOp = Operation::Cast_StructAtomicRMWOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_StructAtomicRMWOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_StructAtomicRMWOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_StructGetOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const StructGetOp =
            Operation::Cast_StructGetOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_StructGetOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_StructGetOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_StructSetOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const StructSetOp =
            Operation::Cast_StructSetOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_StructSetOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_StructSetOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_TaggedBitcastOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const TaggedBitcastOp = Operation::Cast_TaggedBitcastOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_TaggedBitcastOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_TaggedBitcastOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_TransitionAndStoreArrayElementOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const TransitionAndStoreArrayElementOp = Operation::Cast_TransitionAndStoreArrayElementOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_TransitionAndStoreArrayElementOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_TransitionAndStoreArrayElementOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_TransitionElementsKindOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const TransitionElementsKindOp = Operation::Cast_TransitionElementsKindOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_TransitionElementsKindOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_TransitionElementsKindOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_286d(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const TransitionElementsKindOrCheckMapOp =
            Operation::Cast_8d12(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_0c7c(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_4a27(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_TrapIfOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const TrapIfOp =
            Operation::Cast_TrapIfOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_TrapIfOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_TrapIfOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_TruncateJSPrimitiveToUntaggedOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const TruncateJSPrimitiveToUntaggedOp = Operation::Cast_TruncateJSPrimitiveToUntaggedOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_TruncateJSPrimitiveToUntaggedOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_TruncateJSPrimitiveToUntaggedOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_c1f7(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const TruncateJSPrimitiveToWord32OrDeoptOp =
            Operation::Cast_ada3(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_f561(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_df09(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_TryChangeOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const TryChangeOp =
            Operation::Cast_TryChangeOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_TryChangeOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_TryChangeOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_TypedArrayLengthOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const TypedArrayLengthOp = Operation::Cast_TypedArrayLengthOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_TypedArrayLengthOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_TypedArrayLengthOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_WasmAllocateArrayOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const WasmAllocateArrayOp = Operation::Cast_WasmAllocateArrayOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_WasmAllocateArrayOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_WasmAllocateArrayOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_WasmAllocateStructOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const WasmAllocateStructOp = Operation::Cast_WasmAllocateStructOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_WasmAllocateStructOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_WasmAllocateStructOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_WasmFXArgBufferOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const WasmFXArgBufferOp = Operation::Cast_WasmFXArgBufferOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_WasmFXArgBufferOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_WasmFXArgBufferOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_WasmIncCoverageCounterOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const WasmIncCoverageCounterOp = Operation::Cast_WasmIncCoverageCounterOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_WasmIncCoverageCounterOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_WasmIncCoverageCounterOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_WasmRefFuncOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const WasmRefFuncOp = Operation::Cast_WasmRefFuncOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_WasmRefFuncOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_WasmRefFuncOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_WasmStackCheckOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const WasmStackCheckOp = Operation::Cast_WasmStackCheckOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_WasmStackCheckOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_WasmStackCheckOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_WasmTypeAnnotationOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const WasmTypeAnnotationOp = Operation::Cast_WasmTypeAnnotationOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_WasmTypeAnnotationOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_WasmTypeAnnotationOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_WasmTypeCastOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const WasmTypeCastOp = Operation::Cast_WasmTypeCastOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_WasmTypeCastOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_WasmTypeCastOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_WasmTypeCheckOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const WasmTypeCheckOp = Operation::Cast_WasmTypeCheckOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_WasmTypeCheckOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_WasmTypeCheckOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_WeakCollectionGetOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const WeakCollectionGetOp = Operation::Cast_WeakCollectionGetOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_WeakCollectionGetOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_WeakCollectionGetOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Word32PairBinopOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Word32PairBinopOp = Operation::Cast_Word32PairBinopOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Word32PairBinopOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Word32PairBinopOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Word64Add3Op(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Word64Add3Op = Operation::Cast_Word64Add3Op(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Word64Add3Op(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Word64Add3Op(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Word64AddSub128BinopOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Word64AddSub128BinopOp = Operation::Cast_Word64AddSub128BinopOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Word64AddSub128BinopOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Word64AddSub128BinopOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_Word64MulWideOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const Word64MulWideOp = Operation::Cast_Word64MulWideOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_Word64MulWideOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_Word64MulWideOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_WordBinopDeoptOnOverflowOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const WordBinopDeoptOnOverflowOp = Operation::Cast_WordBinopDeoptOnOverflowOp(Graph::Get(
            Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)),
            op_idx,
        ));
        if !Self::EffectsAllowGVN_WordBinopDeoptOnOverflowOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_WordBinopDeoptOnOverflowOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_WordBinopOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const WordBinopOp =
            Operation::Cast_WordBinopOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_WordBinopOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_WordBinopOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn AddOrFind_WordUnaryOp(this: *mut Self, op_idx: OpIndex) -> OpIndex {
        if Self::is_disabled(this) {
            return op_idx;
        }
        let op: *const WordUnaryOp =
            Operation::Cast_WordUnaryOp(Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), op_idx));
        if !Self::EffectsAllowGVN_WordUnaryOp(this, op) {
            return op_idx;
        }
        Self::RehashIfNeeded(this);
        let mut hash: usize = 0;
        let entry = Self::Find_WordUnaryOp(this, op, &raw mut hash);
        if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
            ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_319a0(
                entry,
                &mut ValueNumberingReducer_c194_Entry {
                    value: op_idx,
                    block: Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
                    hash,
                    depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_),
                    epoch: (*this).current_epoch_,
                },
            );
            *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_) = entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
            op_idx
        } else {
            ReducerBase_a1fc::RemoveLast(this as *mut ReducerBase_a1fc, op_idx);
            (*entry).value
        }
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_AbortCSADcheckOp(this: *mut Self, op: *const AbortCSADcheckOp) -> bool {
        OperationT_AbortCSADcheckOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_AllocateOp(this: *mut Self, op: *const AllocateOp) -> bool {
        OperationT_AllocateOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_AnyConvertExternOp(this: *mut Self, op: *const AnyConvertExternOp) -> bool {
        OperationT_AnyConvertExternOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ArgumentsLengthOp(this: *mut Self, op: *const ArgumentsLengthOp) -> bool {
        OperationT_ArgumentsLengthOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ArrayAtomicRMWOp(this: *mut Self, op: *const ArrayAtomicRMWOp) -> bool {
        ArrayAtomicRMWOp::Effects(op).can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ArrayGetOp(this: *mut Self, op: *const ArrayGetOp) -> bool {
        ArrayGetOp::Effects(op).can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ArrayLengthOp(this: *mut Self, op: *const ArrayLengthOp) -> bool {
        ArrayLengthOp::Effects(op).can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ArraySetOp(this: *mut Self, op: *const ArraySetOp) -> bool {
        ArraySetOp::Effects(op).can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_AssertNotNullOp(this: *mut Self, op: *const AssertNotNullOp) -> bool {
        OperationT_AssertNotNullOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_AssumeMapOp(this: *mut Self, op: *const AssumeMapOp) -> bool {
        OperationT_AssumeMapOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_AtomicRMWOp(this: *mut Self, op: *const AtomicRMWOp) -> bool {
        AtomicRMWOp::Effects(op).can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_AtomicWord32PairOp(this: *mut Self, op: *const AtomicWord32PairOp) -> bool {
        AtomicWord32PairOp::Effects(op).can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_BigIntBinopOp(this: *mut Self, op: *const BigIntBinopOp) -> bool {
        OperationT_BigIntBinopOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_BigIntComparisonOp(this: *mut Self, op: *const BigIntComparisonOp) -> bool {
        OperationT_BigIntComparisonOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_BigIntUnaryOp(this: *mut Self, op: *const BigIntUnaryOp) -> bool {
        OperationT_BigIntUnaryOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_BitcastWord32PairToFloat64Op(
        this: *mut Self,
        op: *const BitcastWord32PairToFloat64Op,
    ) -> bool {
        OperationT_BitcastWord32PairToFloat64Op::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ChangeOp(this: *mut Self, op: *const ChangeOp) -> bool {
        OperationT_ChangeOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ChangeOrDeoptOp(this: *mut Self, op: *const ChangeOrDeoptOp) -> bool {
        OperationT_ChangeOrDeoptOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_CheckEqualsInternalizedStringOp(
        this: *mut Self,
        op: *const CheckEqualsInternalizedStringOp,
    ) -> bool {
        OperationT_CheckEqualsInternalizedStringOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_CheckHomomorphicOp(this: *mut Self, op: *const CheckHomomorphicOp) -> bool {
        OperationT_CheckHomomorphicOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_CheckMaglevTypeOp(this: *mut Self, op: *const CheckMaglevTypeOp) -> bool {
        OperationT_CheckMaglevTypeOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_CheckMapsOp(this: *mut Self, op: *const CheckMapsOp) -> bool {
        OperationT_CheckMapsOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_CheckTurboshaftTypeOfOp(this: *mut Self, op: *const CheckTurboshaftTypeOfOp) -> bool {
        OperationT_CheckTurboshaftTypeOfOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_CheckedClosureOp(this: *mut Self, op: *const CheckedClosureOp) -> bool {
        OperationT_CheckedClosureOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_CompareMapsOp(this: *mut Self, op: *const CompareMapsOp) -> bool {
        OperationT_CompareMapsOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ComparisonOp(this: *mut Self, op: *const ComparisonOp) -> bool {
        OperationT_ComparisonOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ConstantOp(this: *mut Self, op: *const ConstantOp) -> bool {
        OperationT_ConstantOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ConvertJSPrimitiveToObjectOp(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToObjectOp,
    ) -> bool {
        OperationT_ConvertJSPrimitiveToObjectOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ConvertJSPrimitiveToUntaggedOp(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToUntaggedOp,
    ) -> bool {
        OperationT_ConvertJSPrimitiveToUntaggedOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_a77f(this: *mut Self, op: *const ConvertJSPrimitiveToUntaggedOrDeoptOp) -> bool {
        OperationT_83b8::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ConvertOp(this: *mut Self, op: *const ConvertOp) -> bool {
        OperationT_ConvertOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ConvertUntaggedToJSPrimitiveOp(
        this: *mut Self,
        op: *const ConvertUntaggedToJSPrimitiveOp,
    ) -> bool {
        OperationT_ConvertUntaggedToJSPrimitiveOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ConvertWordToSmiOrDeoptOp(
        this: *mut Self,
        op: *const ConvertWordToSmiOrDeoptOp,
    ) -> bool {
        OperationT_ConvertWordToSmiOrDeoptOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_DeadOp(this: *mut Self, op: *const DeadOp) -> bool {
        OperationT_DeadOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_DebugBreakOp(this: *mut Self, op: *const DebugBreakOp) -> bool {
        OperationT_DebugBreakOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_DebugPrintOp(this: *mut Self, op: *const DebugPrintOp) -> bool {
        OperationT_DebugPrintOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_DeoptimizeIfOp(this: *mut Self, op: *const DeoptimizeIfOp) -> bool {
        OperationT_DeoptimizeIfOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_DoubleArrayMinMaxOp(this: *mut Self, op: *const DoubleArrayMinMaxOp) -> bool {
        OperationT_DoubleArrayMinMaxOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_EnsureWritableFastElementsOp(
        this: *mut Self,
        op: *const EnsureWritableFastElementsOp,
    ) -> bool {
        OperationT_EnsureWritableFastElementsOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ExternConvertAnyOp(this: *mut Self, op: *const ExternConvertAnyOp) -> bool {
        OperationT_ExternConvertAnyOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_FindOrderedHashEntryOp(this: *mut Self, op: *const FindOrderedHashEntryOp) -> bool {
        FindOrderedHashEntryOp::Effects(op).can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Float64SameValueOp(this: *mut Self, op: *const Float64SameValueOp) -> bool {
        OperationT_Float64SameValueOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_FloatBinopOp(this: *mut Self, op: *const FloatBinopOp) -> bool {
        OperationT_FloatBinopOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_FloatIsOp(this: *mut Self, op: *const FloatIsOp) -> bool {
        OperationT_FloatIsOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_FloatUnaryOp(this: *mut Self, op: *const FloatUnaryOp) -> bool {
        OperationT_FloatUnaryOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_FrameConstantOp(this: *mut Self, op: *const FrameConstantOp) -> bool {
        OperationT_FrameConstantOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_FrameStateOp(this: *mut Self, op: *const FrameStateOp) -> bool {
        OperationT_FrameStateOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_d69e(this: *mut Self, op: *const GetContinuationPreservedEmbedderDataOp) -> bool {
        OperationT_b460::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_GlobalGetOp(this: *mut Self, op: *const GlobalGetOp) -> bool {
        OperationT_GlobalGetOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_GlobalSetOp(this: *mut Self, op: *const GlobalSetOp) -> bool {
        OperationT_GlobalSetOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_IsNullOp(this: *mut Self, op: *const IsNullOp) -> bool {
        OperationT_IsNullOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_IsRootConstantOp(this: *mut Self, op: *const IsRootConstantOp) -> bool {
        OperationT_IsRootConstantOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_JSStackCheckOp(this: *mut Self, op: *const JSStackCheckOp) -> bool {
        JSStackCheckOp::Effects(op).can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_LoadDataViewElementOp(this: *mut Self, op: *const LoadDataViewElementOp) -> bool {
        OperationT_LoadDataViewElementOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_LoadExternalPointerOp(this: *mut Self, op: *const LoadExternalPointerOp) -> bool {
        OperationT_LoadExternalPointerOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_LoadFieldByIndexOp(this: *mut Self, op: *const LoadFieldByIndexOp) -> bool {
        OperationT_LoadFieldByIndexOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_LoadMessageOp(this: *mut Self, op: *const LoadMessageOp) -> bool {
        OperationT_LoadMessageOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_LoadOp(this: *mut Self, op: *const LoadOp) -> bool {
        // Immutable loads don't need epoch check.
        let o_1 = &raw const (*Operation::Cast_LoadOp_const(&raw const (*op).base.base)).kind;
        !(*o_1).is_immutable()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_LoadRootRegisterOp(this: *mut Self, op: *const LoadRootRegisterOp) -> bool {
        OperationT_LoadRootRegisterOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_LoadStackArgumentOp(this: *mut Self, op: *const LoadStackArgumentOp) -> bool {
        OperationT_LoadStackArgumentOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_LoadStackPointerOp(this: *mut Self, op: *const LoadStackPointerOp) -> bool {
        OperationT_LoadStackPointerOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_LoadTrustedPointerOp(this: *mut Self, op: *const LoadTrustedPointerOp) -> bool {
        LoadTrustedPointerOp::Effects(op).can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_LoadTypedElementOp(this: *mut Self, op: *const LoadTypedElementOp) -> bool {
        OperationT_LoadTypedElementOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_MajorGCForCompilerTestingOp(
        this: *mut Self,
        op: *const MajorGCForCompilerTestingOp,
    ) -> bool {
        OperationT_MajorGCForCompilerTestingOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_MakeTupleOp(this: *mut Self, op: *const MakeTupleOp) -> bool {
        OperationT_MakeTupleOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_MaybeGrowFastElementsOp(this: *mut Self, op: *const MaybeGrowFastElementsOp) -> bool {
        OperationT_MaybeGrowFastElementsOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_MemoryBarrierOp(this: *mut Self, op: *const MemoryBarrierOp) -> bool {
        OperationT_MemoryBarrierOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_MemoryCopyOp(this: *mut Self, op: *const MemoryCopyOp) -> bool {
        OperationT_MemoryCopyOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_MemoryFillOp(this: *mut Self, op: *const MemoryFillOp) -> bool {
        OperationT_MemoryFillOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_NewArgumentsElementsOp(this: *mut Self, op: *const NewArgumentsElementsOp) -> bool {
        OperationT_NewArgumentsElementsOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_NewArrayOp(this: *mut Self, op: *const NewArrayOp) -> bool {
        OperationT_NewArrayOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_NewConsStringOp(this: *mut Self, op: *const NewConsStringOp) -> bool {
        OperationT_NewConsStringOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_NullOp(this: *mut Self, op: *const NullOp) -> bool {
        OperationT_NullOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ObjectIsNumericValueOp(this: *mut Self, op: *const ObjectIsNumericValueOp) -> bool {
        OperationT_ObjectIsNumericValueOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ObjectIsOp(this: *mut Self, op: *const ObjectIsOp) -> bool {
        OperationT_ObjectIsOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_OsrValueOp(this: *mut Self, op: *const OsrValueOp) -> bool {
        OperationT_OsrValueOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_OverflowCheckedBinopOp(this: *mut Self, op: *const OverflowCheckedBinopOp) -> bool {
        OperationT_OverflowCheckedBinopOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_OverflowCheckedUnaryOp(this: *mut Self, op: *const OverflowCheckedUnaryOp) -> bool {
        OperationT_OverflowCheckedUnaryOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ParameterOp(this: *mut Self, op: *const ParameterOp) -> bool {
        OperationT_ParameterOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_PauseOp(this: *mut Self, op: *const PauseOp) -> bool {
        OperationT_PauseOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_PhiOp(this: *mut Self, op: *const PhiOp) -> bool {
        OperationT_PhiOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_PrepareForLoopOp(this: *mut Self, op: *const PrepareForLoopOp) -> bool {
        OperationT_PrepareForLoopOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ProcessWasmArgumentOp(this: *mut Self, op: *const ProcessWasmArgumentOp) -> bool {
        OperationT_ProcessWasmArgumentOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ProjectionOp(this: *mut Self, op: *const ProjectionOp) -> bool {
        OperationT_ProjectionOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_RetainOp(this: *mut Self, op: *const RetainOp) -> bool {
        OperationT_RetainOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_RootConstantOp(this: *mut Self, op: *const RootConstantOp) -> bool {
        OperationT_RootConstantOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_RttCanonOp(this: *mut Self, op: *const RttCanonOp) -> bool {
        OperationT_RttCanonOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_RuntimeAbortOp(this: *mut Self, op: *const RuntimeAbortOp) -> bool {
        OperationT_RuntimeAbortOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_SameValueOp(this: *mut Self, op: *const SameValueOp) -> bool {
        OperationT_SameValueOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_SelectOp(this: *mut Self, op: *const SelectOp) -> bool {
        OperationT_SelectOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_92c0(this: *mut Self, op: *const SetContinuationPreservedEmbedderDataOp) -> bool {
        OperationT_ce60::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_SetStackPointerOp(this: *mut Self, op: *const SetStackPointerOp) -> bool {
        OperationT_SetStackPointerOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_ShiftOp(this: *mut Self, op: *const ShiftOp) -> bool {
        OperationT_ShiftOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd128BinopOp(this: *mut Self, op: *const Simd128BinopOp) -> bool {
        OperationT_Simd128BinopOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd128ConstantOp(this: *mut Self, op: *const Simd128ConstantOp) -> bool {
        OperationT_Simd128ConstantOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd128ExtractLaneOp(this: *mut Self, op: *const Simd128ExtractLaneOp) -> bool {
        OperationT_Simd128ExtractLaneOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd128LaneMemoryOp(this: *mut Self, op: *const Simd128LaneMemoryOp) -> bool {
        Simd128LaneMemoryOp::Effects(op).can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd128LoadPairDeinterleaveOp(
        this: *mut Self,
        op: *const Simd128LoadPairDeinterleaveOp,
    ) -> bool {
        Simd128LoadPairDeinterleaveOp::Effects(op).can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd128LoadTransformOp(this: *mut Self, op: *const Simd128LoadTransformOp) -> bool {
        Simd128LoadTransformOp::Effects(op).can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd128MoveLaneOp(this: *mut Self, op: *const Simd128MoveLaneOp) -> bool {
        OperationT_Simd128MoveLaneOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd128ReduceOp(this: *mut Self, op: *const Simd128ReduceOp) -> bool {
        OperationT_Simd128ReduceOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd128ReplaceLaneOp(this: *mut Self, op: *const Simd128ReplaceLaneOp) -> bool {
        OperationT_Simd128ReplaceLaneOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd128ShiftOp(this: *mut Self, op: *const Simd128ShiftOp) -> bool {
        OperationT_Simd128ShiftOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd128ShuffleOp(this: *mut Self, op: *const Simd128ShuffleOp) -> bool {
        OperationT_Simd128ShuffleOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd128SplatOp(this: *mut Self, op: *const Simd128SplatOp) -> bool {
        OperationT_Simd128SplatOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd128TernaryOp(this: *mut Self, op: *const Simd128TernaryOp) -> bool {
        OperationT_Simd128TernaryOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd128TestOp(this: *mut Self, op: *const Simd128TestOp) -> bool {
        OperationT_Simd128TestOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd128UnaryOp(this: *mut Self, op: *const Simd128UnaryOp) -> bool {
        OperationT_Simd128UnaryOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd256BinopOp(this: *mut Self, op: *const Simd256BinopOp) -> bool {
        OperationT_Simd256BinopOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd256ConstantOp(this: *mut Self, op: *const Simd256ConstantOp) -> bool {
        OperationT_Simd256ConstantOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd256Extract128LaneOp(this: *mut Self, op: *const Simd256Extract128LaneOp) -> bool {
        OperationT_Simd256Extract128LaneOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd256LoadTransformOp(this: *mut Self, op: *const Simd256LoadTransformOp) -> bool {
        Simd256LoadTransformOp::Effects(op).can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd256ShiftOp(this: *mut Self, op: *const Simd256ShiftOp) -> bool {
        OperationT_Simd256ShiftOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd256ShufdOp(this: *mut Self, op: *const Simd256ShufdOp) -> bool {
        OperationT_Simd256ShufdOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd256ShufpsOp(this: *mut Self, op: *const Simd256ShufpsOp) -> bool {
        OperationT_Simd256ShufpsOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd256SplatOp(this: *mut Self, op: *const Simd256SplatOp) -> bool {
        OperationT_Simd256SplatOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd256TernaryOp(this: *mut Self, op: *const Simd256TernaryOp) -> bool {
        OperationT_Simd256TernaryOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd256UnaryOp(this: *mut Self, op: *const Simd256UnaryOp) -> bool {
        OperationT_Simd256UnaryOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Simd256UnpackOp(this: *mut Self, op: *const Simd256UnpackOp) -> bool {
        OperationT_Simd256UnpackOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_SimdPack128To256Op(this: *mut Self, op: *const SimdPack128To256Op) -> bool {
        OperationT_SimdPack128To256Op::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_StackPointerGreaterThanOp(
        this: *mut Self,
        op: *const StackPointerGreaterThanOp,
    ) -> bool {
        OperationT_StackPointerGreaterThanOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_StackSlotOp(this: *mut Self, op: *const StackSlotOp) -> bool {
        OperationT_StackSlotOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_StaticAssertOp(this: *mut Self, op: *const StaticAssertOp) -> bool {
        OperationT_StaticAssertOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_StoreDataViewElementOp(this: *mut Self, op: *const StoreDataViewElementOp) -> bool {
        OperationT_StoreDataViewElementOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_StoreMessageOp(this: *mut Self, op: *const StoreMessageOp) -> bool {
        OperationT_StoreMessageOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_StoreOp(this: *mut Self, op: *const StoreOp) -> bool {
        StoreOp::Effects(op).can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_StoreTypedElementOp(this: *mut Self, op: *const StoreTypedElementOp) -> bool {
        OperationT_StoreTypedElementOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_StringAsWtf16Op(this: *mut Self, op: *const StringAsWtf16Op) -> bool {
        OperationT_StringAsWtf16Op::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_StringAtOp(this: *mut Self, op: *const StringAtOp) -> bool {
        OperationT_StringAtOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_StringComparisonOp(this: *mut Self, op: *const StringComparisonOp) -> bool {
        OperationT_StringComparisonOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_StringConcatOp(this: *mut Self, op: *const StringConcatOp) -> bool {
        OperationT_StringConcatOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_StringFromCodePointAtOp(this: *mut Self, op: *const StringFromCodePointAtOp) -> bool {
        OperationT_StringFromCodePointAtOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_StringIndexOfOp(this: *mut Self, op: *const StringIndexOfOp) -> bool {
        OperationT_StringIndexOfOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_StringLengthOp(this: *mut Self, op: *const StringLengthOp) -> bool {
        OperationT_StringLengthOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_StringOrOddballStrictEqualOp(
        this: *mut Self,
        op: *const StringOrOddballStrictEqualOp,
    ) -> bool {
        OperationT_StringOrOddballStrictEqualOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_StringSliceOp(this: *mut Self, op: *const StringSliceOp) -> bool {
        OperationT_StringSliceOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_StringSubstringOp(this: *mut Self, op: *const StringSubstringOp) -> bool {
        OperationT_StringSubstringOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_StructAtomicRMWOp(this: *mut Self, op: *const StructAtomicRMWOp) -> bool {
        StructAtomicRMWOp::Effects(op).can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_StructGetOp(this: *mut Self, op: *const StructGetOp) -> bool {
        StructGetOp::Effects(op).can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_StructSetOp(this: *mut Self, op: *const StructSetOp) -> bool {
        StructSetOp::Effects(op).can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_TaggedBitcastOp(this: *mut Self, op: *const TaggedBitcastOp) -> bool {
        TaggedBitcastOp::Effects(op).can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_TransitionAndStoreArrayElementOp(
        this: *mut Self,
        op: *const TransitionAndStoreArrayElementOp,
    ) -> bool {
        OperationT_TransitionAndStoreArrayElementOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_TransitionElementsKindOp(
        this: *mut Self,
        op: *const TransitionElementsKindOp,
    ) -> bool {
        OperationT_TransitionElementsKindOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_755f(this: *mut Self, op: *const TransitionElementsKindOrCheckMapOp) -> bool {
        OperationT_f9dd::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_TrapIfOp(this: *mut Self, op: *const TrapIfOp) -> bool {
        OperationT_TrapIfOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_TruncateJSPrimitiveToUntaggedOp(
        this: *mut Self,
        op: *const TruncateJSPrimitiveToUntaggedOp,
    ) -> bool {
        OperationT_TruncateJSPrimitiveToUntaggedOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_00bb(this: *mut Self, op: *const TruncateJSPrimitiveToWord32OrDeoptOp) -> bool {
        OperationT_8435::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_TryChangeOp(this: *mut Self, op: *const TryChangeOp) -> bool {
        OperationT_TryChangeOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_TypedArrayLengthOp(this: *mut Self, op: *const TypedArrayLengthOp) -> bool {
        OperationT_TypedArrayLengthOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_WasmAllocateArrayOp(this: *mut Self, op: *const WasmAllocateArrayOp) -> bool {
        OperationT_WasmAllocateArrayOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_WasmAllocateStructOp(this: *mut Self, op: *const WasmAllocateStructOp) -> bool {
        OperationT_WasmAllocateStructOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_WasmFXArgBufferOp(this: *mut Self, op: *const WasmFXArgBufferOp) -> bool {
        OperationT_WasmFXArgBufferOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_WasmIncCoverageCounterOp(
        this: *mut Self,
        op: *const WasmIncCoverageCounterOp,
    ) -> bool {
        OperationT_WasmIncCoverageCounterOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_WasmRefFuncOp(this: *mut Self, op: *const WasmRefFuncOp) -> bool {
        OperationT_WasmRefFuncOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_WasmStackCheckOp(this: *mut Self, op: *const WasmStackCheckOp) -> bool {
        WasmStackCheckOp::Effects(op).can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_WasmTypeAnnotationOp(this: *mut Self, op: *const WasmTypeAnnotationOp) -> bool {
        OperationT_WasmTypeAnnotationOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_WasmTypeCastOp(this: *mut Self, op: *const WasmTypeCastOp) -> bool {
        OperationT_WasmTypeCastOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_WasmTypeCheckOp(this: *mut Self, op: *const WasmTypeCheckOp) -> bool {
        OperationT_WasmTypeCheckOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_WeakCollectionGetOp(this: *mut Self, op: *const WeakCollectionGetOp) -> bool {
        OperationT_WeakCollectionGetOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Word32PairBinopOp(this: *mut Self, op: *const Word32PairBinopOp) -> bool {
        OperationT_Word32PairBinopOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Word64Add3Op(this: *mut Self, op: *const Word64Add3Op) -> bool {
        OperationT_Word64Add3Op::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Word64AddSub128BinopOp(this: *mut Self, op: *const Word64AddSub128BinopOp) -> bool {
        OperationT_Word64AddSub128BinopOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_Word64MulWideOp(this: *mut Self, op: *const Word64MulWideOp) -> bool {
        OperationT_Word64MulWideOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_WordBinopDeoptOnOverflowOp(
        this: *mut Self,
        op: *const WordBinopDeoptOnOverflowOp,
    ) -> bool {
        OperationT_WordBinopDeoptOnOverflowOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_WordBinopOp(this: *mut Self, op: *const WordBinopOp) -> bool {
        OperationT_WordBinopOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn NeedsEpochCheck_WordUnaryOp(this: *mut Self, op: *const WordUnaryOp) -> bool {
        OperationT_WordUnaryOp::Effects().can_read_mutable_memory()
    }

    #[inline]
    pub unsafe fn Find_AbortCSADcheckOp(
        this: *mut Self,
        op: *const AbortCSADcheckOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_AbortCSADcheckOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_AbortCSADcheckOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_AbortCSADcheckOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_AbortCSADcheckOp::EqualsForGVN(
                        &raw const (*Operation::Cast_AbortCSADcheckOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_AllocateOp(
        this: *mut Self,
        op: *const AllocateOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_AllocateOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_AllocateOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_AllocateOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_AllocateOp::EqualsForGVN(
                        &raw const (*Operation::Cast_AllocateOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_AnyConvertExternOp(
        this: *mut Self,
        op: *const AnyConvertExternOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_AnyConvertExternOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_AnyConvertExternOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_AnyConvertExternOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_AnyConvertExternOp::EqualsForGVN(
                        &raw const (*Operation::Cast_AnyConvertExternOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ArgumentsLengthOp(
        this: *mut Self,
        op: *const ArgumentsLengthOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ArgumentsLengthOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ArgumentsLengthOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ArgumentsLengthOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ArgumentsLengthOp::EqualsForGVN(
                        &raw const (*Operation::Cast_ArgumentsLengthOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ArrayAtomicRMWOp(
        this: *mut Self,
        op: *const ArrayAtomicRMWOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ArrayAtomicRMWOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ArrayAtomicRMWOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ArrayAtomicRMWOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ArrayAtomicRMWOp::EqualsForGVN(
                        Operation::Cast_ArrayAtomicRMWOp_const(entry_op) as *const OperationT_ArrayAtomicRMWOp,
                        op as *const OperationT_ArrayAtomicRMWOp,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ArrayGetOp(
        this: *mut Self,
        op: *const ArrayGetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ArrayGetOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ArrayGetOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ArrayGetOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ArrayGetOp::EqualsForGVN(
                        &raw const (*Operation::Cast_ArrayGetOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ArrayLengthOp(
        this: *mut Self,
        op: *const ArrayLengthOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ArrayLengthOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ArrayLengthOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ArrayLengthOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ArrayLengthOp::EqualsForGVN(
                        Operation::Cast_ArrayLengthOp_const(entry_op) as *const OperationT_ArrayLengthOp,
                        op as *const OperationT_ArrayLengthOp,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ArraySetOp(
        this: *mut Self,
        op: *const ArraySetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ArraySetOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ArraySetOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ArraySetOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ArraySetOp::EqualsForGVN(
                        &raw const (*Operation::Cast_ArraySetOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_AssertNotNullOp(
        this: *mut Self,
        op: *const AssertNotNullOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_AssertNotNullOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_AssertNotNullOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_AssertNotNullOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_AssertNotNullOp::EqualsForGVN(
                        Operation::Cast_AssertNotNullOp_const(entry_op) as *const OperationT_AssertNotNullOp,
                        op as *const OperationT_AssertNotNullOp,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_AssumeMapOp(
        this: *mut Self,
        op: *const AssumeMapOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_AssumeMapOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_AssumeMapOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_AssumeMapOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_AssumeMapOp::EqualsForGVN(
                        &raw const (*Operation::Cast_AssumeMapOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_AtomicRMWOp(
        this: *mut Self,
        op: *const AtomicRMWOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_AtomicRMWOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_AtomicRMWOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_AtomicRMWOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_AtomicRMWOp::EqualsForGVN(
                        Operation::Cast_AtomicRMWOp_const(entry_op) as *const OperationT_AtomicRMWOp,
                        op as *const OperationT_AtomicRMWOp,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_AtomicWord32PairOp(
        this: *mut Self,
        op: *const AtomicWord32PairOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_AtomicWord32PairOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_AtomicWord32PairOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_AtomicWord32PairOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_AtomicWord32PairOp::EqualsForGVN(
                        Operation::Cast_AtomicWord32PairOp_const(entry_op) as *const OperationT_AtomicWord32PairOp,
                        op as *const OperationT_AtomicWord32PairOp,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_BigIntBinopOp(
        this: *mut Self,
        op: *const BigIntBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_BigIntBinopOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_BigIntBinopOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_BigIntBinopOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_BigIntBinopOp::EqualsForGVN(
                        &raw const (*Operation::Cast_BigIntBinopOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_BigIntComparisonOp(
        this: *mut Self,
        op: *const BigIntComparisonOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_BigIntComparisonOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_BigIntComparisonOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_BigIntComparisonOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_BigIntComparisonOp::EqualsForGVN(
                        &raw const (*Operation::Cast_BigIntComparisonOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_BigIntUnaryOp(
        this: *mut Self,
        op: *const BigIntUnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_BigIntUnaryOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_BigIntUnaryOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_BigIntUnaryOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_BigIntUnaryOp::EqualsForGVN(
                        &raw const (*Operation::Cast_BigIntUnaryOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_BitcastWord32PairToFloat64Op(
        this: *mut Self,
        op: *const BitcastWord32PairToFloat64Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_BitcastWord32PairToFloat64Op(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_BitcastWord32PairToFloat64Op(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_BitcastWord32PairToFloat64Op(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_BitcastWord32PairToFloat64Op::EqualsForGVN(
                        &raw const (*Operation::Cast_BitcastWord32PairToFloat64Op_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ChangeOp(
        this: *mut Self,
        op: *const ChangeOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ChangeOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ChangeOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ChangeOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ChangeOp::EqualsForGVN(
                        &raw const (*Operation::Cast_ChangeOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ChangeOrDeoptOp(
        this: *mut Self,
        op: *const ChangeOrDeoptOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ChangeOrDeoptOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ChangeOrDeoptOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ChangeOrDeoptOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ChangeOrDeoptOp::EqualsForGVN(
                        &raw const (*Operation::Cast_ChangeOrDeoptOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_CheckEqualsInternalizedStringOp(
        this: *mut Self,
        op: *const CheckEqualsInternalizedStringOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_CheckEqualsInternalizedStringOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_c15e(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_CheckEqualsInternalizedStringOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_CheckEqualsInternalizedStringOp::EqualsForGVN(
                        &raw const (*Operation::Cast_CheckEqualsInternalizedStringOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_CheckHomomorphicOp(
        this: *mut Self,
        op: *const CheckHomomorphicOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_CheckHomomorphicOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_CheckHomomorphicOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_CheckHomomorphicOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_CheckHomomorphicOp::EqualsForGVN(
                        &raw const (*Operation::Cast_CheckHomomorphicOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_CheckMaglevTypeOp(
        this: *mut Self,
        op: *const CheckMaglevTypeOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_CheckMaglevTypeOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_CheckMaglevTypeOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_CheckMaglevTypeOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_CheckMaglevTypeOp::EqualsForGVN(
                        &raw const (*Operation::Cast_CheckMaglevTypeOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_CheckMapsOp(
        this: *mut Self,
        op: *const CheckMapsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_CheckMapsOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_CheckMapsOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_CheckMapsOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_CheckMapsOp::EqualsForGVN(
                        Operation::Cast_CheckMapsOp_const(entry_op) as *const OperationT_CheckMapsOp,
                        op as *const OperationT_CheckMapsOp,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_CheckTurboshaftTypeOfOp(
        this: *mut Self,
        op: *const CheckTurboshaftTypeOfOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_CheckTurboshaftTypeOfOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_CheckTurboshaftTypeOfOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_CheckTurboshaftTypeOfOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_CheckTurboshaftTypeOfOp::EqualsForGVN(
                        &raw const (*Operation::Cast_CheckTurboshaftTypeOfOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_CheckedClosureOp(
        this: *mut Self,
        op: *const CheckedClosureOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_CheckedClosureOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_CheckedClosureOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_CheckedClosureOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_CheckedClosureOp::EqualsForGVN(
                        &raw const (*Operation::Cast_CheckedClosureOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_CompareMapsOp(
        this: *mut Self,
        op: *const CompareMapsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_CompareMapsOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_CompareMapsOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_CompareMapsOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_CompareMapsOp::EqualsForGVN(
                        Operation::Cast_CompareMapsOp_const(entry_op) as *const OperationT_CompareMapsOp,
                        op as *const OperationT_CompareMapsOp,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ComparisonOp(
        this: *mut Self,
        op: *const ComparisonOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ComparisonOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ComparisonOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ComparisonOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ComparisonOp::EqualsForGVN(
                        &raw const (*Operation::Cast_ComparisonOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ConstantOp(
        this: *mut Self,
        op: *const ConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ConstantOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ConstantOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ConstantOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ConstantOp::EqualsForGVN(
                        &raw const (*Operation::Cast_ConstantOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ConvertJSPrimitiveToObjectOp(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToObjectOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ConvertJSPrimitiveToObjectOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ConvertJSPrimitiveToObjectOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ConvertJSPrimitiveToObjectOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ConvertJSPrimitiveToObjectOp::EqualsForGVN(
                        &raw const (*Operation::Cast_ConvertJSPrimitiveToObjectOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ConvertJSPrimitiveToUntaggedOp(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToUntaggedOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ConvertJSPrimitiveToUntaggedOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ConvertJSPrimitiveToUntaggedOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ConvertJSPrimitiveToUntaggedOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ConvertJSPrimitiveToUntaggedOp::EqualsForGVN(
                        &raw const (*Operation::Cast_ConvertJSPrimitiveToUntaggedOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_b9b1(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_a77f(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_4b89(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_05a0(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_83b8::EqualsForGVN(
                        &raw const (*Operation::Cast_b24d(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ConvertOp(
        this: *mut Self,
        op: *const ConvertOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ConvertOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ConvertOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ConvertOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ConvertOp::EqualsForGVN(
                        &raw const (*Operation::Cast_ConvertOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ConvertUntaggedToJSPrimitiveOp(
        this: *mut Self,
        op: *const ConvertUntaggedToJSPrimitiveOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ConvertUntaggedToJSPrimitiveOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ConvertUntaggedToJSPrimitiveOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ConvertUntaggedToJSPrimitiveOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ConvertUntaggedToJSPrimitiveOp::EqualsForGVN(
                        &raw const (*Operation::Cast_ConvertUntaggedToJSPrimitiveOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ConvertWordToSmiOrDeoptOp(
        this: *mut Self,
        op: *const ConvertWordToSmiOrDeoptOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ConvertWordToSmiOrDeoptOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ConvertWordToSmiOrDeoptOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ConvertWordToSmiOrDeoptOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ConvertWordToSmiOrDeoptOp::EqualsForGVN(
                        &raw const (*Operation::Cast_ConvertWordToSmiOrDeoptOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_DeadOp(
        this: *mut Self,
        op: *const DeadOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_DeadOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_DeadOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_DeadOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_DeadOp::EqualsForGVN(
                        &raw const (*Operation::Cast_DeadOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_DebugBreakOp(
        this: *mut Self,
        op: *const DebugBreakOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_DebugBreakOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_DebugBreakOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_DebugBreakOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_DebugBreakOp::EqualsForGVN(
                        &raw const (*Operation::Cast_DebugBreakOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_DebugPrintOp(
        this: *mut Self,
        op: *const DebugPrintOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_DebugPrintOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_DebugPrintOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_DebugPrintOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_DebugPrintOp::EqualsForGVN(
                        Operation::Cast_DebugPrintOp_const(entry_op) as *const OperationT_DebugPrintOp,
                        op as *const OperationT_DebugPrintOp,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_DeoptimizeIfOp(
        this: *mut Self,
        op: *const DeoptimizeIfOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_DeoptimizeIfOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_DeoptimizeIfOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_DeoptimizeIfOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && DeoptimizeIfOp::EqualsForGVN(Operation::Cast_DeoptimizeIfOp_const(entry_op), op)
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_DoubleArrayMinMaxOp(
        this: *mut Self,
        op: *const DoubleArrayMinMaxOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_DoubleArrayMinMaxOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_DoubleArrayMinMaxOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_DoubleArrayMinMaxOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_DoubleArrayMinMaxOp::EqualsForGVN(
                        &raw const (*Operation::Cast_DoubleArrayMinMaxOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_EnsureWritableFastElementsOp(
        this: *mut Self,
        op: *const EnsureWritableFastElementsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_EnsureWritableFastElementsOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_EnsureWritableFastElementsOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_EnsureWritableFastElementsOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_EnsureWritableFastElementsOp::EqualsForGVN(
                        &raw const (*Operation::Cast_EnsureWritableFastElementsOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ExternConvertAnyOp(
        this: *mut Self,
        op: *const ExternConvertAnyOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ExternConvertAnyOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ExternConvertAnyOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ExternConvertAnyOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ExternConvertAnyOp::EqualsForGVN(
                        &raw const (*Operation::Cast_ExternConvertAnyOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_FindOrderedHashEntryOp(
        this: *mut Self,
        op: *const FindOrderedHashEntryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_FindOrderedHashEntryOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_FindOrderedHashEntryOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_FindOrderedHashEntryOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_FindOrderedHashEntryOp::EqualsForGVN(
                        &raw const (*Operation::Cast_FindOrderedHashEntryOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Float64SameValueOp(
        this: *mut Self,
        op: *const Float64SameValueOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Float64SameValueOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Float64SameValueOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Float64SameValueOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Float64SameValueOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Float64SameValueOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_FloatBinopOp(
        this: *mut Self,
        op: *const FloatBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_FloatBinopOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_FloatBinopOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_FloatBinopOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_FloatBinopOp::EqualsForGVN(
                        &raw const (*Operation::Cast_FloatBinopOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_FloatIsOp(
        this: *mut Self,
        op: *const FloatIsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_FloatIsOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_FloatIsOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_FloatIsOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_FloatIsOp::EqualsForGVN(
                        &raw const (*Operation::Cast_FloatIsOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_FloatUnaryOp(
        this: *mut Self,
        op: *const FloatUnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_FloatUnaryOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_FloatUnaryOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_FloatUnaryOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_FloatUnaryOp::EqualsForGVN(
                        &raw const (*Operation::Cast_FloatUnaryOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_FrameConstantOp(
        this: *mut Self,
        op: *const FrameConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_FrameConstantOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_FrameConstantOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_FrameConstantOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_FrameConstantOp::EqualsForGVN(
                        &raw const (*Operation::Cast_FrameConstantOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_FrameStateOp(
        this: *mut Self,
        op: *const FrameStateOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_FrameStateOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_FrameStateOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_FrameStateOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_FrameStateOp::EqualsForGVN(
                        Operation::Cast_FrameStateOp_const(entry_op) as *const OperationT_FrameStateOp,
                        op as *const OperationT_FrameStateOp,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_72b6(
        this: *mut Self,
        op: *const GetContinuationPreservedEmbedderDataOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_d69e(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_b03d(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_0215(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_b460::EqualsForGVN(
                        &raw const (*Operation::Cast_078e(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_GlobalGetOp(
        this: *mut Self,
        op: *const GlobalGetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_GlobalGetOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_GlobalGetOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_GlobalGetOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_GlobalGetOp::EqualsForGVN(
                        &raw const (*Operation::Cast_GlobalGetOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_GlobalSetOp(
        this: *mut Self,
        op: *const GlobalSetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_GlobalSetOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_GlobalSetOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_GlobalSetOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_GlobalSetOp::EqualsForGVN(
                        &raw const (*Operation::Cast_GlobalSetOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_IsNullOp(
        this: *mut Self,
        op: *const IsNullOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_IsNullOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_IsNullOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_IsNullOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_IsNullOp::EqualsForGVN(
                        &raw const (*Operation::Cast_IsNullOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_IsRootConstantOp(
        this: *mut Self,
        op: *const IsRootConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_IsRootConstantOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_IsRootConstantOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_IsRootConstantOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_IsRootConstantOp::EqualsForGVN(
                        &raw const (*Operation::Cast_IsRootConstantOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_JSStackCheckOp(
        this: *mut Self,
        op: *const JSStackCheckOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_JSStackCheckOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_JSStackCheckOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_JSStackCheckOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_JSStackCheckOp::EqualsForGVN(
                        Operation::Cast_JSStackCheckOp_const(entry_op) as *const OperationT_JSStackCheckOp,
                        op as *const OperationT_JSStackCheckOp,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_LoadDataViewElementOp(
        this: *mut Self,
        op: *const LoadDataViewElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_LoadDataViewElementOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_LoadDataViewElementOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_LoadDataViewElementOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_LoadDataViewElementOp::EqualsForGVN(
                        &raw const (*Operation::Cast_LoadDataViewElementOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_LoadExternalPointerOp(
        this: *mut Self,
        op: *const LoadExternalPointerOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_LoadExternalPointerOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_LoadExternalPointerOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_LoadExternalPointerOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_LoadExternalPointerOp::EqualsForGVN(
                        &raw const (*Operation::Cast_LoadExternalPointerOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_LoadFieldByIndexOp(
        this: *mut Self,
        op: *const LoadFieldByIndexOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_LoadFieldByIndexOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_LoadFieldByIndexOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_LoadFieldByIndexOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_LoadFieldByIndexOp::EqualsForGVN(
                        &raw const (*Operation::Cast_LoadFieldByIndexOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_LoadMessageOp(
        this: *mut Self,
        op: *const LoadMessageOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_LoadMessageOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_LoadMessageOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_LoadMessageOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_LoadMessageOp::EqualsForGVN(
                        &raw const (*Operation::Cast_LoadMessageOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_LoadOp(
        this: *mut Self,
        op: *const LoadOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_LoadOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_LoadOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_LoadOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_LoadOp::EqualsForGVN(
                        Operation::Cast_LoadOp_const(entry_op) as *const OperationT_LoadOp,
                        op as *const OperationT_LoadOp,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_LoadRootRegisterOp(
        this: *mut Self,
        op: *const LoadRootRegisterOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_LoadRootRegisterOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_LoadRootRegisterOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_LoadRootRegisterOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_LoadRootRegisterOp::EqualsForGVN(
                        &raw const (*Operation::Cast_LoadRootRegisterOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_LoadStackArgumentOp(
        this: *mut Self,
        op: *const LoadStackArgumentOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_LoadStackArgumentOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_LoadStackArgumentOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_LoadStackArgumentOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_LoadStackArgumentOp::EqualsForGVN(
                        &raw const (*Operation::Cast_LoadStackArgumentOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_LoadStackPointerOp(
        this: *mut Self,
        op: *const LoadStackPointerOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_LoadStackPointerOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_LoadStackPointerOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_LoadStackPointerOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_LoadStackPointerOp::EqualsForGVN(
                        &raw const (*Operation::Cast_LoadStackPointerOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_LoadTrustedPointerOp(
        this: *mut Self,
        op: *const LoadTrustedPointerOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_LoadTrustedPointerOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_LoadTrustedPointerOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_LoadTrustedPointerOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_LoadTrustedPointerOp::EqualsForGVN(
                        &raw const (*Operation::Cast_LoadTrustedPointerOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_LoadTypedElementOp(
        this: *mut Self,
        op: *const LoadTypedElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_LoadTypedElementOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_LoadTypedElementOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_LoadTypedElementOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_LoadTypedElementOp::EqualsForGVN(
                        &raw const (*Operation::Cast_LoadTypedElementOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_MajorGCForCompilerTestingOp(
        this: *mut Self,
        op: *const MajorGCForCompilerTestingOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_MajorGCForCompilerTestingOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_MajorGCForCompilerTestingOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_MajorGCForCompilerTestingOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_MajorGCForCompilerTestingOp::EqualsForGVN(
                        &raw const (*Operation::Cast_MajorGCForCompilerTestingOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_MakeTupleOp(
        this: *mut Self,
        op: *const MakeTupleOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_MakeTupleOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_MakeTupleOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_MakeTupleOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_MakeTupleOp::EqualsForGVN(
                        Operation::Cast_MakeTupleOp_const(entry_op) as *const OperationT_MakeTupleOp,
                        op as *const OperationT_MakeTupleOp,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_MaybeGrowFastElementsOp(
        this: *mut Self,
        op: *const MaybeGrowFastElementsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_MaybeGrowFastElementsOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_MaybeGrowFastElementsOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_MaybeGrowFastElementsOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_MaybeGrowFastElementsOp::EqualsForGVN(
                        &raw const (*Operation::Cast_MaybeGrowFastElementsOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_MemoryBarrierOp(
        this: *mut Self,
        op: *const MemoryBarrierOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_MemoryBarrierOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_MemoryBarrierOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_MemoryBarrierOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_MemoryBarrierOp::EqualsForGVN(
                        &raw const (*Operation::Cast_MemoryBarrierOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_MemoryCopyOp(
        this: *mut Self,
        op: *const MemoryCopyOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_MemoryCopyOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_MemoryCopyOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_MemoryCopyOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_MemoryCopyOp::EqualsForGVN(
                        &raw const (*Operation::Cast_MemoryCopyOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_MemoryFillOp(
        this: *mut Self,
        op: *const MemoryFillOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_MemoryFillOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_MemoryFillOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_MemoryFillOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_MemoryFillOp::EqualsForGVN(
                        &raw const (*Operation::Cast_MemoryFillOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_NewArgumentsElementsOp(
        this: *mut Self,
        op: *const NewArgumentsElementsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_NewArgumentsElementsOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_NewArgumentsElementsOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_NewArgumentsElementsOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_NewArgumentsElementsOp::EqualsForGVN(
                        &raw const (*Operation::Cast_NewArgumentsElementsOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_NewArrayOp(
        this: *mut Self,
        op: *const NewArrayOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_NewArrayOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_NewArrayOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_NewArrayOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_NewArrayOp::EqualsForGVN(
                        &raw const (*Operation::Cast_NewArrayOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_NewConsStringOp(
        this: *mut Self,
        op: *const NewConsStringOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_NewConsStringOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_NewConsStringOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_NewConsStringOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_NewConsStringOp::EqualsForGVN(
                        &raw const (*Operation::Cast_NewConsStringOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_NullOp(
        this: *mut Self,
        op: *const NullOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_NullOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_NullOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_NullOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_NullOp::EqualsForGVN(
                        &raw const (*Operation::Cast_NullOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ObjectIsNumericValueOp(
        this: *mut Self,
        op: *const ObjectIsNumericValueOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ObjectIsNumericValueOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ObjectIsNumericValueOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ObjectIsNumericValueOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ObjectIsNumericValueOp::EqualsForGVN(
                        &raw const (*Operation::Cast_ObjectIsNumericValueOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ObjectIsOp(
        this: *mut Self,
        op: *const ObjectIsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ObjectIsOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ObjectIsOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ObjectIsOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ObjectIsOp::EqualsForGVN(
                        &raw const (*Operation::Cast_ObjectIsOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_OsrValueOp(
        this: *mut Self,
        op: *const OsrValueOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_OsrValueOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_OsrValueOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_OsrValueOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_OsrValueOp::EqualsForGVN(
                        &raw const (*Operation::Cast_OsrValueOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_OverflowCheckedBinopOp(
        this: *mut Self,
        op: *const OverflowCheckedBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_OverflowCheckedBinopOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_OverflowCheckedBinopOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_OverflowCheckedBinopOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_OverflowCheckedBinopOp::EqualsForGVN(
                        &raw const (*Operation::Cast_OverflowCheckedBinopOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_OverflowCheckedUnaryOp(
        this: *mut Self,
        op: *const OverflowCheckedUnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_OverflowCheckedUnaryOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_OverflowCheckedUnaryOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_OverflowCheckedUnaryOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_OverflowCheckedUnaryOp::EqualsForGVN(
                        &raw const (*Operation::Cast_OverflowCheckedUnaryOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ParameterOp(
        this: *mut Self,
        op: *const ParameterOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ParameterOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ParameterOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ParameterOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ParameterOp::EqualsForGVN(
                        &raw const (*Operation::Cast_ParameterOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_PauseOp(
        this: *mut Self,
        op: *const PauseOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_PauseOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_PauseOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_PauseOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_PauseOp::EqualsForGVN(
                        &raw const (*Operation::Cast_PauseOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_PhiOp(
        this: *mut Self,
        op: *const PhiOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_PhiOp(this, op);
        let same_block_only: bool = true;
        let hash = Self::ComputeHash_1_PhiOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_PhiOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_PhiOp::EqualsForGVN(
                        Operation::Cast_PhiOp_const(entry_op) as *const OperationT_PhiOp,
                        op as *const OperationT_PhiOp,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_PrepareForLoopOp(
        this: *mut Self,
        op: *const PrepareForLoopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_PrepareForLoopOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_PrepareForLoopOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_PrepareForLoopOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_PrepareForLoopOp::EqualsForGVN(
                        &raw const (*Operation::Cast_PrepareForLoopOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ProcessWasmArgumentOp(
        this: *mut Self,
        op: *const ProcessWasmArgumentOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ProcessWasmArgumentOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ProcessWasmArgumentOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ProcessWasmArgumentOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ProcessWasmArgumentOp::EqualsForGVN(
                        &raw const (*Operation::Cast_ProcessWasmArgumentOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ProjectionOp(
        this: *mut Self,
        op: *const ProjectionOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ProjectionOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ProjectionOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ProjectionOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ProjectionOp::EqualsForGVN(
                        &raw const (*Operation::Cast_ProjectionOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_RetainOp(
        this: *mut Self,
        op: *const RetainOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_RetainOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_RetainOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_RetainOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_RetainOp::EqualsForGVN(
                        &raw const (*Operation::Cast_RetainOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_RootConstantOp(
        this: *mut Self,
        op: *const RootConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_RootConstantOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_RootConstantOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_RootConstantOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_RootConstantOp::EqualsForGVN(
                        &raw const (*Operation::Cast_RootConstantOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_RttCanonOp(
        this: *mut Self,
        op: *const RttCanonOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_RttCanonOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_RttCanonOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_RttCanonOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_RttCanonOp::EqualsForGVN(
                        &raw const (*Operation::Cast_RttCanonOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_RuntimeAbortOp(
        this: *mut Self,
        op: *const RuntimeAbortOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_RuntimeAbortOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_RuntimeAbortOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_RuntimeAbortOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_RuntimeAbortOp::EqualsForGVN(
                        &raw const (*Operation::Cast_RuntimeAbortOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_SameValueOp(
        this: *mut Self,
        op: *const SameValueOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_SameValueOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_SameValueOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_SameValueOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_SameValueOp::EqualsForGVN(
                        &raw const (*Operation::Cast_SameValueOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_SelectOp(
        this: *mut Self,
        op: *const SelectOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_SelectOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_SelectOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_SelectOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_SelectOp::EqualsForGVN(
                        &raw const (*Operation::Cast_SelectOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_87e8(
        this: *mut Self,
        op: *const SetContinuationPreservedEmbedderDataOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_92c0(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_4c2e(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_299a(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ce60::EqualsForGVN(
                        &raw const (*Operation::Cast_3ee5(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_SetStackPointerOp(
        this: *mut Self,
        op: *const SetStackPointerOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_SetStackPointerOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_SetStackPointerOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_SetStackPointerOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_SetStackPointerOp::EqualsForGVN(
                        &raw const (*Operation::Cast_SetStackPointerOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_ShiftOp(
        this: *mut Self,
        op: *const ShiftOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_ShiftOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_ShiftOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_ShiftOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_ShiftOp::EqualsForGVN(
                        &raw const (*Operation::Cast_ShiftOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd128BinopOp(
        this: *mut Self,
        op: *const Simd128BinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128BinopOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd128BinopOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd128BinopOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd128BinopOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd128BinopOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd128ConstantOp(
        this: *mut Self,
        op: *const Simd128ConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128ConstantOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd128ConstantOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd128ConstantOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd128ConstantOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd128ConstantOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd128ExtractLaneOp(
        this: *mut Self,
        op: *const Simd128ExtractLaneOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128ExtractLaneOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd128ExtractLaneOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd128ExtractLaneOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd128ExtractLaneOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd128ExtractLaneOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd128LaneMemoryOp(
        this: *mut Self,
        op: *const Simd128LaneMemoryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128LaneMemoryOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd128LaneMemoryOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd128LaneMemoryOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd128LaneMemoryOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd128LaneMemoryOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd128LoadPairDeinterleaveOp(
        this: *mut Self,
        op: *const Simd128LoadPairDeinterleaveOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128LoadPairDeinterleaveOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd128LoadPairDeinterleaveOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd128LoadPairDeinterleaveOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd128LoadPairDeinterleaveOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd128LoadPairDeinterleaveOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd128LoadTransformOp(
        this: *mut Self,
        op: *const Simd128LoadTransformOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128LoadTransformOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd128LoadTransformOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd128LoadTransformOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd128LoadTransformOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd128LoadTransformOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd128MoveLaneOp(
        this: *mut Self,
        op: *const Simd128MoveLaneOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128MoveLaneOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd128MoveLaneOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd128MoveLaneOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd128MoveLaneOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd128MoveLaneOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd128ReduceOp(
        this: *mut Self,
        op: *const Simd128ReduceOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128ReduceOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd128ReduceOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd128ReduceOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd128ReduceOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd128ReduceOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd128ReplaceLaneOp(
        this: *mut Self,
        op: *const Simd128ReplaceLaneOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128ReplaceLaneOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd128ReplaceLaneOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd128ReplaceLaneOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd128ReplaceLaneOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd128ReplaceLaneOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd128ShiftOp(
        this: *mut Self,
        op: *const Simd128ShiftOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128ShiftOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd128ShiftOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd128ShiftOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd128ShiftOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd128ShiftOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd128ShuffleOp(
        this: *mut Self,
        op: *const Simd128ShuffleOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128ShuffleOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd128ShuffleOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd128ShuffleOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd128ShuffleOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd128ShuffleOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd128SplatOp(
        this: *mut Self,
        op: *const Simd128SplatOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128SplatOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd128SplatOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd128SplatOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd128SplatOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd128SplatOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd128TernaryOp(
        this: *mut Self,
        op: *const Simd128TernaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128TernaryOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd128TernaryOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd128TernaryOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd128TernaryOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd128TernaryOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd128TestOp(
        this: *mut Self,
        op: *const Simd128TestOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128TestOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd128TestOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd128TestOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd128TestOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd128TestOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd128UnaryOp(
        this: *mut Self,
        op: *const Simd128UnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd128UnaryOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd128UnaryOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd128UnaryOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd128UnaryOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd128UnaryOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd256BinopOp(
        this: *mut Self,
        op: *const Simd256BinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256BinopOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd256BinopOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd256BinopOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd256BinopOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd256BinopOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd256ConstantOp(
        this: *mut Self,
        op: *const Simd256ConstantOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256ConstantOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd256ConstantOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd256ConstantOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd256ConstantOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd256ConstantOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd256Extract128LaneOp(
        this: *mut Self,
        op: *const Simd256Extract128LaneOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256Extract128LaneOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd256Extract128LaneOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd256Extract128LaneOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd256Extract128LaneOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd256Extract128LaneOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd256LoadTransformOp(
        this: *mut Self,
        op: *const Simd256LoadTransformOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256LoadTransformOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd256LoadTransformOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd256LoadTransformOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd256LoadTransformOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd256LoadTransformOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd256ShiftOp(
        this: *mut Self,
        op: *const Simd256ShiftOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256ShiftOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd256ShiftOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd256ShiftOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd256ShiftOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd256ShiftOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd256ShufdOp(
        this: *mut Self,
        op: *const Simd256ShufdOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256ShufdOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd256ShufdOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd256ShufdOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd256ShufdOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd256ShufdOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd256ShufpsOp(
        this: *mut Self,
        op: *const Simd256ShufpsOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256ShufpsOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd256ShufpsOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd256ShufpsOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd256ShufpsOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd256ShufpsOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd256SplatOp(
        this: *mut Self,
        op: *const Simd256SplatOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256SplatOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd256SplatOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd256SplatOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd256SplatOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd256SplatOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd256TernaryOp(
        this: *mut Self,
        op: *const Simd256TernaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256TernaryOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd256TernaryOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd256TernaryOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd256TernaryOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd256TernaryOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd256UnaryOp(
        this: *mut Self,
        op: *const Simd256UnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256UnaryOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd256UnaryOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd256UnaryOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd256UnaryOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd256UnaryOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Simd256UnpackOp(
        this: *mut Self,
        op: *const Simd256UnpackOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Simd256UnpackOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Simd256UnpackOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Simd256UnpackOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Simd256UnpackOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Simd256UnpackOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_SimdPack128To256Op(
        this: *mut Self,
        op: *const SimdPack128To256Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_SimdPack128To256Op(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_SimdPack128To256Op(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_SimdPack128To256Op(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_SimdPack128To256Op::EqualsForGVN(
                        &raw const (*Operation::Cast_SimdPack128To256Op_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_StackPointerGreaterThanOp(
        this: *mut Self,
        op: *const StackPointerGreaterThanOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StackPointerGreaterThanOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_StackPointerGreaterThanOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_StackPointerGreaterThanOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_StackPointerGreaterThanOp::EqualsForGVN(
                        &raw const (*Operation::Cast_StackPointerGreaterThanOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_StackSlotOp(
        this: *mut Self,
        op: *const StackSlotOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StackSlotOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_StackSlotOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_StackSlotOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_StackSlotOp::EqualsForGVN(
                        &raw const (*Operation::Cast_StackSlotOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_StaticAssertOp(
        this: *mut Self,
        op: *const StaticAssertOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StaticAssertOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_StaticAssertOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_StaticAssertOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_StaticAssertOp::EqualsForGVN(
                        &raw const (*Operation::Cast_StaticAssertOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_StoreDataViewElementOp(
        this: *mut Self,
        op: *const StoreDataViewElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StoreDataViewElementOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_StoreDataViewElementOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_StoreDataViewElementOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_StoreDataViewElementOp::EqualsForGVN(
                        &raw const (*Operation::Cast_StoreDataViewElementOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_StoreMessageOp(
        this: *mut Self,
        op: *const StoreMessageOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StoreMessageOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_StoreMessageOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_StoreMessageOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_StoreMessageOp::EqualsForGVN(
                        &raw const (*Operation::Cast_StoreMessageOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_StoreOp(
        this: *mut Self,
        op: *const StoreOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StoreOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_StoreOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_StoreOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_StoreOp::EqualsForGVN(
                        Operation::Cast_StoreOp_const(entry_op) as *const OperationT_StoreOp,
                        op as *const OperationT_StoreOp,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_StoreTypedElementOp(
        this: *mut Self,
        op: *const StoreTypedElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StoreTypedElementOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_StoreTypedElementOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_StoreTypedElementOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_StoreTypedElementOp::EqualsForGVN(
                        &raw const (*Operation::Cast_StoreTypedElementOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_StringAsWtf16Op(
        this: *mut Self,
        op: *const StringAsWtf16Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StringAsWtf16Op(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_StringAsWtf16Op(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_StringAsWtf16Op(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_StringAsWtf16Op::EqualsForGVN(
                        &raw const (*Operation::Cast_StringAsWtf16Op_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_StringAtOp(
        this: *mut Self,
        op: *const StringAtOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StringAtOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_StringAtOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_StringAtOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_StringAtOp::EqualsForGVN(
                        &raw const (*Operation::Cast_StringAtOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_StringComparisonOp(
        this: *mut Self,
        op: *const StringComparisonOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StringComparisonOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_StringComparisonOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_StringComparisonOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_StringComparisonOp::EqualsForGVN(
                        &raw const (*Operation::Cast_StringComparisonOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_StringConcatOp(
        this: *mut Self,
        op: *const StringConcatOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StringConcatOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_StringConcatOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_StringConcatOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_StringConcatOp::EqualsForGVN(
                        &raw const (*Operation::Cast_StringConcatOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_StringFromCodePointAtOp(
        this: *mut Self,
        op: *const StringFromCodePointAtOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StringFromCodePointAtOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_StringFromCodePointAtOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_StringFromCodePointAtOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_StringFromCodePointAtOp::EqualsForGVN(
                        &raw const (*Operation::Cast_StringFromCodePointAtOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_StringIndexOfOp(
        this: *mut Self,
        op: *const StringIndexOfOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StringIndexOfOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_StringIndexOfOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_StringIndexOfOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_StringIndexOfOp::EqualsForGVN(
                        &raw const (*Operation::Cast_StringIndexOfOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_StringLengthOp(
        this: *mut Self,
        op: *const StringLengthOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StringLengthOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_StringLengthOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_StringLengthOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_StringLengthOp::EqualsForGVN(
                        &raw const (*Operation::Cast_StringLengthOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_StringOrOddballStrictEqualOp(
        this: *mut Self,
        op: *const StringOrOddballStrictEqualOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StringOrOddballStrictEqualOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_StringOrOddballStrictEqualOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_StringOrOddballStrictEqualOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_StringOrOddballStrictEqualOp::EqualsForGVN(
                        &raw const (*Operation::Cast_StringOrOddballStrictEqualOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_StringSliceOp(
        this: *mut Self,
        op: *const StringSliceOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StringSliceOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_StringSliceOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_StringSliceOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_StringSliceOp::EqualsForGVN(
                        &raw const (*Operation::Cast_StringSliceOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_StringSubstringOp(
        this: *mut Self,
        op: *const StringSubstringOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StringSubstringOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_StringSubstringOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_StringSubstringOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_StringSubstringOp::EqualsForGVN(
                        &raw const (*Operation::Cast_StringSubstringOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_StructAtomicRMWOp(
        this: *mut Self,
        op: *const StructAtomicRMWOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StructAtomicRMWOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_StructAtomicRMWOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_StructAtomicRMWOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_StructAtomicRMWOp::EqualsForGVN(
                        Operation::Cast_StructAtomicRMWOp_const(entry_op) as *const OperationT_StructAtomicRMWOp,
                        op as *const OperationT_StructAtomicRMWOp,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_StructGetOp(
        this: *mut Self,
        op: *const StructGetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StructGetOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_StructGetOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_StructGetOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_StructGetOp::EqualsForGVN(
                        Operation::Cast_StructGetOp_const(entry_op) as *const OperationT_StructGetOp,
                        op as *const OperationT_StructGetOp,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_StructSetOp(
        this: *mut Self,
        op: *const StructSetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_StructSetOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_StructSetOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_StructSetOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_StructSetOp::EqualsForGVN(
                        Operation::Cast_StructSetOp_const(entry_op) as *const OperationT_StructSetOp,
                        op as *const OperationT_StructSetOp,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_TaggedBitcastOp(
        this: *mut Self,
        op: *const TaggedBitcastOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_TaggedBitcastOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_TaggedBitcastOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_TaggedBitcastOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_TaggedBitcastOp::EqualsForGVN(
                        &raw const (*Operation::Cast_TaggedBitcastOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_TransitionAndStoreArrayElementOp(
        this: *mut Self,
        op: *const TransitionAndStoreArrayElementOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_TransitionAndStoreArrayElementOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_8765(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_TransitionAndStoreArrayElementOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_TransitionAndStoreArrayElementOp::EqualsForGVN(
                        &raw const (*Operation::Cast_TransitionAndStoreArrayElementOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_TransitionElementsKindOp(
        this: *mut Self,
        op: *const TransitionElementsKindOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_TransitionElementsKindOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_TransitionElementsKindOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_TransitionElementsKindOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_TransitionElementsKindOp::EqualsForGVN(
                        &raw const (*Operation::Cast_TransitionElementsKindOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_4a27(
        this: *mut Self,
        op: *const TransitionElementsKindOrCheckMapOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_755f(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_4aed(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_9a55(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_f9dd::EqualsForGVN(
                        &raw const (*Operation::Cast_b2d7(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_TrapIfOp(
        this: *mut Self,
        op: *const TrapIfOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_TrapIfOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_TrapIfOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_TrapIfOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_TrapIfOp::EqualsForGVN(
                        Operation::Cast_TrapIfOp_const(entry_op) as *const OperationT_TrapIfOp,
                        op as *const OperationT_TrapIfOp,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_TruncateJSPrimitiveToUntaggedOp(
        this: *mut Self,
        op: *const TruncateJSPrimitiveToUntaggedOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_TruncateJSPrimitiveToUntaggedOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_679e(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_TruncateJSPrimitiveToUntaggedOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_TruncateJSPrimitiveToUntaggedOp::EqualsForGVN(
                        &raw const (*Operation::Cast_TruncateJSPrimitiveToUntaggedOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_df09(
        this: *mut Self,
        op: *const TruncateJSPrimitiveToWord32OrDeoptOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_00bb(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_a893(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_9bef(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_8435::EqualsForGVN(
                        &raw const (*Operation::Cast_149d(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_TryChangeOp(
        this: *mut Self,
        op: *const TryChangeOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_TryChangeOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_TryChangeOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_TryChangeOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_TryChangeOp::EqualsForGVN(
                        &raw const (*Operation::Cast_TryChangeOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_TypedArrayLengthOp(
        this: *mut Self,
        op: *const TypedArrayLengthOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_TypedArrayLengthOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_TypedArrayLengthOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_TypedArrayLengthOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_TypedArrayLengthOp::EqualsForGVN(
                        &raw const (*Operation::Cast_TypedArrayLengthOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_WasmAllocateArrayOp(
        this: *mut Self,
        op: *const WasmAllocateArrayOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WasmAllocateArrayOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_WasmAllocateArrayOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_WasmAllocateArrayOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_WasmAllocateArrayOp::EqualsForGVN(
                        &raw const (*Operation::Cast_WasmAllocateArrayOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_WasmAllocateStructOp(
        this: *mut Self,
        op: *const WasmAllocateStructOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WasmAllocateStructOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_WasmAllocateStructOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_WasmAllocateStructOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_WasmAllocateStructOp::EqualsForGVN(
                        &raw const (*Operation::Cast_WasmAllocateStructOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_WasmFXArgBufferOp(
        this: *mut Self,
        op: *const WasmFXArgBufferOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WasmFXArgBufferOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_WasmFXArgBufferOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_WasmFXArgBufferOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_WasmFXArgBufferOp::EqualsForGVN(
                        &raw const (*Operation::Cast_WasmFXArgBufferOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_WasmIncCoverageCounterOp(
        this: *mut Self,
        op: *const WasmIncCoverageCounterOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WasmIncCoverageCounterOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_WasmIncCoverageCounterOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_WasmIncCoverageCounterOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_WasmIncCoverageCounterOp::EqualsForGVN(
                        &raw const (*Operation::Cast_WasmIncCoverageCounterOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_WasmRefFuncOp(
        this: *mut Self,
        op: *const WasmRefFuncOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WasmRefFuncOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_WasmRefFuncOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_WasmRefFuncOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_WasmRefFuncOp::EqualsForGVN(
                        &raw const (*Operation::Cast_WasmRefFuncOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_WasmStackCheckOp(
        this: *mut Self,
        op: *const WasmStackCheckOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WasmStackCheckOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_WasmStackCheckOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_WasmStackCheckOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_WasmStackCheckOp::EqualsForGVN(
                        &raw const (*Operation::Cast_WasmStackCheckOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_WasmTypeAnnotationOp(
        this: *mut Self,
        op: *const WasmTypeAnnotationOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WasmTypeAnnotationOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_WasmTypeAnnotationOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_WasmTypeAnnotationOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_WasmTypeAnnotationOp::EqualsForGVN(
                        &raw const (*Operation::Cast_WasmTypeAnnotationOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_WasmTypeCastOp(
        this: *mut Self,
        op: *const WasmTypeCastOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WasmTypeCastOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_WasmTypeCastOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_WasmTypeCastOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_WasmTypeCastOp::EqualsForGVN(
                        Operation::Cast_WasmTypeCastOp_const(entry_op) as *const OperationT_WasmTypeCastOp,
                        op as *const OperationT_WasmTypeCastOp,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_WasmTypeCheckOp(
        this: *mut Self,
        op: *const WasmTypeCheckOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WasmTypeCheckOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_WasmTypeCheckOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_WasmTypeCheckOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_WasmTypeCheckOp::EqualsForGVN(
                        Operation::Cast_WasmTypeCheckOp_const(entry_op) as *const OperationT_WasmTypeCheckOp,
                        op as *const OperationT_WasmTypeCheckOp,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_WeakCollectionGetOp(
        this: *mut Self,
        op: *const WeakCollectionGetOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WeakCollectionGetOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_WeakCollectionGetOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_WeakCollectionGetOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_WeakCollectionGetOp::EqualsForGVN(
                        &raw const (*Operation::Cast_WeakCollectionGetOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Word32PairBinopOp(
        this: *mut Self,
        op: *const Word32PairBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Word32PairBinopOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Word32PairBinopOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Word32PairBinopOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Word32PairBinopOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Word32PairBinopOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Word64Add3Op(
        this: *mut Self,
        op: *const Word64Add3Op,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Word64Add3Op(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Word64Add3Op(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Word64Add3Op(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Word64Add3Op::EqualsForGVN(
                        &raw const (*Operation::Cast_Word64Add3Op_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Word64AddSub128BinopOp(
        this: *mut Self,
        op: *const Word64AddSub128BinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Word64AddSub128BinopOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Word64AddSub128BinopOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Word64AddSub128BinopOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Word64AddSub128BinopOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Word64AddSub128BinopOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_Word64MulWideOp(
        this: *mut Self,
        op: *const Word64MulWideOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_Word64MulWideOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_Word64MulWideOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_Word64MulWideOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_Word64MulWideOp::EqualsForGVN(
                        &raw const (*Operation::Cast_Word64MulWideOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_WordBinopDeoptOnOverflowOp(
        this: *mut Self,
        op: *const WordBinopDeoptOnOverflowOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WordBinopDeoptOnOverflowOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_WordBinopDeoptOnOverflowOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_WordBinopDeoptOnOverflowOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_WordBinopDeoptOnOverflowOp::EqualsForGVN(
                        &raw const (*Operation::Cast_WordBinopDeoptOnOverflowOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_WordBinopOp(
        this: *mut Self,
        op: *const WordBinopOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WordBinopOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_WordBinopOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_WordBinopOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_WordBinopOp::EqualsForGVN(
                        &raw const (*Operation::Cast_WordBinopOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    #[inline]
    pub unsafe fn Find_WordUnaryOp(
        this: *mut Self,
        op: *const WordUnaryOp,
        hash_ret: *mut usize,
    ) -> *mut ValueNumberingReducer_c194_Entry {
        let needs_epoch_check = Self::NeedsEpochCheck_WordUnaryOp(this, op);
        let same_block_only: bool = false;
        let hash = Self::ComputeHash_0_WordUnaryOp(this, op, needs_epoch_check);
        let start_index: usize = hash & (*this).mask_;
        let mut i = start_index;
        loop {
            let entry: *mut ValueNumberingReducer_c194_Entry = (*this).table_.op_index(i);
            if ValueNumberingReducer_c194_Entry::IsEmpty(entry) {
                if !hash_ret.is_null() {
                    *hash_ret = hash;
                }
                return entry;
            }
            if (*entry).hash == hash {
                let entry_op: *const Operation =
                    Graph::Get(Assembler_GraphVisitor_f4d1::output_graph(Self::Asm(this)), (*entry).value);
                if Operation::Is_WordUnaryOp(entry_op)
                    && (!same_block_only
                        || (*entry)
                            .block
                            .op_eq(Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this)))))
                    && (!needs_epoch_check || (*this).current_epoch_ == (*entry).epoch)
                    && OperationT_WordUnaryOp::EqualsForGVN(
                        &raw const (*Operation::Cast_WordUnaryOp_const(entry_op)).base.base,
                        &raw const (*op).base.base,
                    )
                {
                    return entry;
                }
            }
            i = Self::NextEntryIndex(this, i);
        }
    }

    // Remove all of the Entries of the current depth.
    #[inline]
    pub unsafe fn ClearCurrentDepthEntries(this: *mut Self) {
        let mut entry = *internal_ZoneVector_Entry_ptr_8392b::back(&raw mut (*this).depths_heads_);
        while !entry.is_null() {
            (*entry).hash = 0;
            let next_entry = (*entry).depth_neighboring_entry;
            (*entry).depth_neighboring_entry = std::ptr::null_mut::<ValueNumberingReducer_c194_Entry>();
            entry = next_entry;
            (*this).entry_count_ = (*this).entry_count_.wrapping_sub(1);
        }
        internal_ZoneVector_Entry_ptr_8392b::pop_back(&raw mut (*this).depths_heads_);
        ZoneVector_Block_ptr::pop_back(&raw mut (*this).dominator_path_);
    }

    // If the table is too full, double its size and re-insert the old entries.
    #[inline]
    pub unsafe fn RehashIfNeeded(this: *mut Self) {
        if (*this).table_.size().wrapping_sub((*this).table_.size() / 4) > (*this).entry_count_ {
            return;
        }
        (*this).table_ = Zone::internal_NewVector_Entry_Entry_array_usize_133_60df6(
            Assembler_GraphVisitor_f4d1::phase_zone(Self::Asm(this)),
            (*this).table_.size().wrapping_mul(2),
        );
        let new_table = (*this).table_;
        (*this).mask_ = (*this).table_.size().wrapping_sub(1);
        let mask: usize = (*this).mask_;
        let mut depth_idx: usize = 0;
        while depth_idx < internal_ZoneVector_Entry_ptr_8392b::size(&raw const (*this).depths_heads_) {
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
            let mut entry = *internal_ZoneVector_Entry_ptr_8392b::op_index(&raw mut (*this).depths_heads_, depth_idx);
            *internal_ZoneVector_Entry_ptr_8392b::op_index(&raw mut (*this).depths_heads_, depth_idx) =
                std::ptr::null_mut::<ValueNumberingReducer_c194_Entry>();
            while !entry.is_null() {
                let mut i: usize = (*entry).hash & mask;
                loop {
                    if (*new_table.op_index(i)).hash == 0 {
                        ValueNumberingReducer_c194_Entry::turboshaft_op_assign_Entry_ref_955d4(
                            new_table.op_index(i),
                            entry,
                        );
                        let next_entry = (*entry).depth_neighboring_entry;
                        (*new_table.op_index(i)).depth_neighboring_entry =
                            *internal_ZoneVector_Entry_ptr_8392b::op_index(&raw mut (*this).depths_heads_, depth_idx);
                        *internal_ZoneVector_Entry_ptr_8392b::op_index(&raw mut (*this).depths_heads_, depth_idx) =
                            new_table.op_index(i);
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
    pub unsafe fn ComputeHash_0_AbortCSADcheckOp(
        this: *mut Self,
        op: *const AbortCSADcheckOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_AbortCSADcheckOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_AllocateOp(this: *mut Self, op: *const AllocateOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_AllocateOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_AnyConvertExternOp(
        this: *mut Self,
        op: *const AnyConvertExternOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_AnyConvertExternOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ArgumentsLengthOp(
        this: *mut Self,
        op: *const ArgumentsLengthOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_ArgumentsLengthOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ArrayAtomicRMWOp(
        this: *mut Self,
        op: *const ArrayAtomicRMWOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_ArrayAtomicRMWOp::hash_value(
            op as *const OperationT_ArrayAtomicRMWOp,
            hashing_strategy::kDefault,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ArrayGetOp(this: *mut Self, op: *const ArrayGetOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_ArrayGetOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ArrayLengthOp(
        this: *mut Self,
        op: *const ArrayLengthOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_ArrayLengthOp::hash_value(op as *const OperationT_ArrayLengthOp, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ArraySetOp(this: *mut Self, op: *const ArraySetOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_ArraySetOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_AssertNotNullOp(
        this: *mut Self,
        op: *const AssertNotNullOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_AssertNotNullOp::hash_value(op as *const OperationT_AssertNotNullOp, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_AssumeMapOp(this: *mut Self, op: *const AssumeMapOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_AssumeMapOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_AtomicRMWOp(this: *mut Self, op: *const AtomicRMWOp, needs_epoch_check: bool) -> usize {
        let mut hash =
            OperationT_AtomicRMWOp::hash_value(op as *const OperationT_AtomicRMWOp, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_AtomicWord32PairOp(
        this: *mut Self,
        op: *const AtomicWord32PairOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_AtomicWord32PairOp::hash_value(
            op as *const OperationT_AtomicWord32PairOp,
            hashing_strategy::kDefault,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_BigIntBinopOp(
        this: *mut Self,
        op: *const BigIntBinopOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_BigIntBinopOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_BigIntComparisonOp(
        this: *mut Self,
        op: *const BigIntComparisonOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_BigIntComparisonOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_BigIntUnaryOp(
        this: *mut Self,
        op: *const BigIntUnaryOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_BigIntUnaryOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_BitcastWord32PairToFloat64Op(
        this: *mut Self,
        op: *const BitcastWord32PairToFloat64Op,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_BitcastWord32PairToFloat64Op::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ChangeOp(this: *mut Self, op: *const ChangeOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_ChangeOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ChangeOrDeoptOp(
        this: *mut Self,
        op: *const ChangeOrDeoptOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_ChangeOrDeoptOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_c15e(
        this: *mut Self,
        op: *const CheckEqualsInternalizedStringOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_CheckEqualsInternalizedStringOp::hash_value(
            &raw const (*op).base.base,
            hashing_strategy::kDefault,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_CheckHomomorphicOp(
        this: *mut Self,
        op: *const CheckHomomorphicOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_CheckHomomorphicOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_CheckMaglevTypeOp(
        this: *mut Self,
        op: *const CheckMaglevTypeOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_CheckMaglevTypeOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_CheckMapsOp(this: *mut Self, op: *const CheckMapsOp, needs_epoch_check: bool) -> usize {
        let mut hash =
            OperationT_CheckMapsOp::hash_value(op as *const OperationT_CheckMapsOp, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_CheckTurboshaftTypeOfOp(
        this: *mut Self,
        op: *const CheckTurboshaftTypeOfOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_CheckTurboshaftTypeOfOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_CheckedClosureOp(
        this: *mut Self,
        op: *const CheckedClosureOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_CheckedClosureOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_CompareMapsOp(
        this: *mut Self,
        op: *const CompareMapsOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_CompareMapsOp::hash_value(op as *const OperationT_CompareMapsOp, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ComparisonOp(
        this: *mut Self,
        op: *const ComparisonOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_ComparisonOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ConstantOp(this: *mut Self, op: *const ConstantOp, needs_epoch_check: bool) -> usize {
        let mut hash = ConstantOp::hash_value(op, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ConvertJSPrimitiveToObjectOp(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToObjectOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_ConvertJSPrimitiveToObjectOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ConvertJSPrimitiveToUntaggedOp(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToUntaggedOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_ConvertJSPrimitiveToUntaggedOp::hash_value(
            &raw const (*op).base.base,
            hashing_strategy::kDefault,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_4b89(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_83b8::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ConvertOp(this: *mut Self, op: *const ConvertOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_ConvertOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ConvertUntaggedToJSPrimitiveOp(
        this: *mut Self,
        op: *const ConvertUntaggedToJSPrimitiveOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_ConvertUntaggedToJSPrimitiveOp::hash_value(
            &raw const (*op).base.base,
            hashing_strategy::kDefault,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ConvertWordToSmiOrDeoptOp(
        this: *mut Self,
        op: *const ConvertWordToSmiOrDeoptOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_ConvertWordToSmiOrDeoptOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_DeadOp(this: *mut Self, op: *const DeadOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_DeadOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_DebugBreakOp(
        this: *mut Self,
        op: *const DebugBreakOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_DebugBreakOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_DebugPrintOp(
        this: *mut Self,
        op: *const DebugPrintOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_DebugPrintOp::hash_value(op as *const OperationT_DebugPrintOp, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_DeoptimizeIfOp(
        this: *mut Self,
        op: *const DeoptimizeIfOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = DeoptimizeIfOp::hash_value(op, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_DoubleArrayMinMaxOp(
        this: *mut Self,
        op: *const DoubleArrayMinMaxOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_DoubleArrayMinMaxOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_EnsureWritableFastElementsOp(
        this: *mut Self,
        op: *const EnsureWritableFastElementsOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_EnsureWritableFastElementsOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ExternConvertAnyOp(
        this: *mut Self,
        op: *const ExternConvertAnyOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_ExternConvertAnyOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_FindOrderedHashEntryOp(
        this: *mut Self,
        op: *const FindOrderedHashEntryOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_FindOrderedHashEntryOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Float64SameValueOp(
        this: *mut Self,
        op: *const Float64SameValueOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_Float64SameValueOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_FloatBinopOp(
        this: *mut Self,
        op: *const FloatBinopOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_FloatBinopOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_FloatIsOp(this: *mut Self, op: *const FloatIsOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_FloatIsOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_FloatUnaryOp(
        this: *mut Self,
        op: *const FloatUnaryOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_FloatUnaryOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_FrameConstantOp(
        this: *mut Self,
        op: *const FrameConstantOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_FrameConstantOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_FrameStateOp(
        this: *mut Self,
        op: *const FrameStateOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = FrameStateOp::hash_value(op, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_b03d(
        this: *mut Self,
        op: *const GetContinuationPreservedEmbedderDataOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_b460::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_GlobalGetOp(this: *mut Self, op: *const GlobalGetOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_GlobalGetOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_GlobalSetOp(this: *mut Self, op: *const GlobalSetOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_GlobalSetOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_IsNullOp(this: *mut Self, op: *const IsNullOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_IsNullOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_IsRootConstantOp(
        this: *mut Self,
        op: *const IsRootConstantOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_IsRootConstantOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_JSStackCheckOp(
        this: *mut Self,
        op: *const JSStackCheckOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_JSStackCheckOp::hash_value(op as *const OperationT_JSStackCheckOp, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_LoadDataViewElementOp(
        this: *mut Self,
        op: *const LoadDataViewElementOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_LoadDataViewElementOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_LoadExternalPointerOp(
        this: *mut Self,
        op: *const LoadExternalPointerOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_LoadExternalPointerOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_LoadFieldByIndexOp(
        this: *mut Self,
        op: *const LoadFieldByIndexOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_LoadFieldByIndexOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_LoadMessageOp(
        this: *mut Self,
        op: *const LoadMessageOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_LoadMessageOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_LoadOp(this: *mut Self, op: *const LoadOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_LoadOp::hash_value(op as *const OperationT_LoadOp, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_LoadRootRegisterOp(
        this: *mut Self,
        op: *const LoadRootRegisterOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_LoadRootRegisterOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_LoadStackArgumentOp(
        this: *mut Self,
        op: *const LoadStackArgumentOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_LoadStackArgumentOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_LoadStackPointerOp(
        this: *mut Self,
        op: *const LoadStackPointerOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_LoadStackPointerOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_LoadTrustedPointerOp(
        this: *mut Self,
        op: *const LoadTrustedPointerOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_LoadTrustedPointerOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_LoadTypedElementOp(
        this: *mut Self,
        op: *const LoadTypedElementOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_LoadTypedElementOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_MajorGCForCompilerTestingOp(
        this: *mut Self,
        op: *const MajorGCForCompilerTestingOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_MajorGCForCompilerTestingOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_MakeTupleOp(this: *mut Self, op: *const MakeTupleOp, needs_epoch_check: bool) -> usize {
        let mut hash =
            OperationT_MakeTupleOp::hash_value(op as *const OperationT_MakeTupleOp, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_MaybeGrowFastElementsOp(
        this: *mut Self,
        op: *const MaybeGrowFastElementsOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_MaybeGrowFastElementsOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_MemoryBarrierOp(
        this: *mut Self,
        op: *const MemoryBarrierOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_MemoryBarrierOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_MemoryCopyOp(
        this: *mut Self,
        op: *const MemoryCopyOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_MemoryCopyOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_MemoryFillOp(
        this: *mut Self,
        op: *const MemoryFillOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_MemoryFillOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_NewArgumentsElementsOp(
        this: *mut Self,
        op: *const NewArgumentsElementsOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_NewArgumentsElementsOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_NewArrayOp(this: *mut Self, op: *const NewArrayOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_NewArrayOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_NewConsStringOp(
        this: *mut Self,
        op: *const NewConsStringOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_NewConsStringOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_NullOp(this: *mut Self, op: *const NullOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_NullOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ObjectIsNumericValueOp(
        this: *mut Self,
        op: *const ObjectIsNumericValueOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_ObjectIsNumericValueOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ObjectIsOp(this: *mut Self, op: *const ObjectIsOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_ObjectIsOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_OsrValueOp(this: *mut Self, op: *const OsrValueOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_OsrValueOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_OverflowCheckedBinopOp(
        this: *mut Self,
        op: *const OverflowCheckedBinopOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_OverflowCheckedBinopOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_OverflowCheckedUnaryOp(
        this: *mut Self,
        op: *const OverflowCheckedUnaryOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_OverflowCheckedUnaryOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ParameterOp(this: *mut Self, op: *const ParameterOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_ParameterOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_PauseOp(this: *mut Self, op: *const PauseOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_PauseOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_PrepareForLoopOp(
        this: *mut Self,
        op: *const PrepareForLoopOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_PrepareForLoopOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ProcessWasmArgumentOp(
        this: *mut Self,
        op: *const ProcessWasmArgumentOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_ProcessWasmArgumentOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ProjectionOp(
        this: *mut Self,
        op: *const ProjectionOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_ProjectionOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_RetainOp(this: *mut Self, op: *const RetainOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_RetainOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_RootConstantOp(
        this: *mut Self,
        op: *const RootConstantOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_RootConstantOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_RttCanonOp(this: *mut Self, op: *const RttCanonOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_RttCanonOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_RuntimeAbortOp(
        this: *mut Self,
        op: *const RuntimeAbortOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_RuntimeAbortOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_SameValueOp(this: *mut Self, op: *const SameValueOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_SameValueOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_SelectOp(this: *mut Self, op: *const SelectOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_SelectOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_4c2e(
        this: *mut Self,
        op: *const SetContinuationPreservedEmbedderDataOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_ce60::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_SetStackPointerOp(
        this: *mut Self,
        op: *const SetStackPointerOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_SetStackPointerOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_ShiftOp(this: *mut Self, op: *const ShiftOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_ShiftOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd128BinopOp(
        this: *mut Self,
        op: *const Simd128BinopOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Simd128BinopOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd128ConstantOp(
        this: *mut Self,
        op: *const Simd128ConstantOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Simd128ConstantOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd128ExtractLaneOp(
        this: *mut Self,
        op: *const Simd128ExtractLaneOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_Simd128ExtractLaneOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd128LaneMemoryOp(
        this: *mut Self,
        op: *const Simd128LaneMemoryOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_Simd128LaneMemoryOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd128LoadPairDeinterleaveOp(
        this: *mut Self,
        op: *const Simd128LoadPairDeinterleaveOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Simd128LoadPairDeinterleaveOp::hash_value(
            &raw const (*op).base.base,
            hashing_strategy::kDefault,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd128LoadTransformOp(
        this: *mut Self,
        op: *const Simd128LoadTransformOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_Simd128LoadTransformOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd128MoveLaneOp(
        this: *mut Self,
        op: *const Simd128MoveLaneOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Simd128MoveLaneOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd128ReduceOp(
        this: *mut Self,
        op: *const Simd128ReduceOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Simd128ReduceOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd128ReplaceLaneOp(
        this: *mut Self,
        op: *const Simd128ReplaceLaneOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_Simd128ReplaceLaneOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd128ShiftOp(
        this: *mut Self,
        op: *const Simd128ShiftOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Simd128ShiftOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd128ShuffleOp(
        this: *mut Self,
        op: *const Simd128ShuffleOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Simd128ShuffleOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd128SplatOp(
        this: *mut Self,
        op: *const Simd128SplatOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Simd128SplatOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd128TernaryOp(
        this: *mut Self,
        op: *const Simd128TernaryOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Simd128TernaryOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd128TestOp(
        this: *mut Self,
        op: *const Simd128TestOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Simd128TestOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd128UnaryOp(
        this: *mut Self,
        op: *const Simd128UnaryOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Simd128UnaryOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd256BinopOp(
        this: *mut Self,
        op: *const Simd256BinopOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Simd256BinopOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd256ConstantOp(
        this: *mut Self,
        op: *const Simd256ConstantOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Simd256ConstantOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd256Extract128LaneOp(
        this: *mut Self,
        op: *const Simd256Extract128LaneOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_Simd256Extract128LaneOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd256LoadTransformOp(
        this: *mut Self,
        op: *const Simd256LoadTransformOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_Simd256LoadTransformOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd256ShiftOp(
        this: *mut Self,
        op: *const Simd256ShiftOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Simd256ShiftOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd256ShufdOp(
        this: *mut Self,
        op: *const Simd256ShufdOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Simd256ShufdOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd256ShufpsOp(
        this: *mut Self,
        op: *const Simd256ShufpsOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Simd256ShufpsOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd256SplatOp(
        this: *mut Self,
        op: *const Simd256SplatOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Simd256SplatOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd256TernaryOp(
        this: *mut Self,
        op: *const Simd256TernaryOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Simd256TernaryOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd256UnaryOp(
        this: *mut Self,
        op: *const Simd256UnaryOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Simd256UnaryOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Simd256UnpackOp(
        this: *mut Self,
        op: *const Simd256UnpackOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Simd256UnpackOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_SimdPack128To256Op(
        this: *mut Self,
        op: *const SimdPack128To256Op,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_SimdPack128To256Op::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_StackPointerGreaterThanOp(
        this: *mut Self,
        op: *const StackPointerGreaterThanOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_StackPointerGreaterThanOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_StackSlotOp(this: *mut Self, op: *const StackSlotOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_StackSlotOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_StaticAssertOp(
        this: *mut Self,
        op: *const StaticAssertOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_StaticAssertOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_StoreDataViewElementOp(
        this: *mut Self,
        op: *const StoreDataViewElementOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_StoreDataViewElementOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_StoreMessageOp(
        this: *mut Self,
        op: *const StoreMessageOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_StoreMessageOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_StoreOp(this: *mut Self, op: *const StoreOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_StoreOp::hash_value(op as *const OperationT_StoreOp, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_StoreTypedElementOp(
        this: *mut Self,
        op: *const StoreTypedElementOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_StoreTypedElementOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_StringAsWtf16Op(
        this: *mut Self,
        op: *const StringAsWtf16Op,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_StringAsWtf16Op::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_StringAtOp(this: *mut Self, op: *const StringAtOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_StringAtOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_StringComparisonOp(
        this: *mut Self,
        op: *const StringComparisonOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_StringComparisonOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_StringConcatOp(
        this: *mut Self,
        op: *const StringConcatOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_StringConcatOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_StringFromCodePointAtOp(
        this: *mut Self,
        op: *const StringFromCodePointAtOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_StringFromCodePointAtOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_StringIndexOfOp(
        this: *mut Self,
        op: *const StringIndexOfOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_StringIndexOfOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_StringLengthOp(
        this: *mut Self,
        op: *const StringLengthOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_StringLengthOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_StringOrOddballStrictEqualOp(
        this: *mut Self,
        op: *const StringOrOddballStrictEqualOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_StringOrOddballStrictEqualOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_StringSliceOp(
        this: *mut Self,
        op: *const StringSliceOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_StringSliceOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_StringSubstringOp(
        this: *mut Self,
        op: *const StringSubstringOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_StringSubstringOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_StructAtomicRMWOp(
        this: *mut Self,
        op: *const StructAtomicRMWOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_StructAtomicRMWOp::hash_value(
            op as *const OperationT_StructAtomicRMWOp,
            hashing_strategy::kDefault,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_StructGetOp(this: *mut Self, op: *const StructGetOp, needs_epoch_check: bool) -> usize {
        let mut hash =
            OperationT_StructGetOp::hash_value(op as *const OperationT_StructGetOp, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_StructSetOp(this: *mut Self, op: *const StructSetOp, needs_epoch_check: bool) -> usize {
        let mut hash =
            OperationT_StructSetOp::hash_value(op as *const OperationT_StructSetOp, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_TaggedBitcastOp(
        this: *mut Self,
        op: *const TaggedBitcastOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_TaggedBitcastOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_8765(
        this: *mut Self,
        op: *const TransitionAndStoreArrayElementOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_TransitionAndStoreArrayElementOp::hash_value(
            &raw const (*op).base.base,
            hashing_strategy::kDefault,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_TransitionElementsKindOp(
        this: *mut Self,
        op: *const TransitionElementsKindOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_TransitionElementsKindOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_4aed(
        this: *mut Self,
        op: *const TransitionElementsKindOrCheckMapOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_f9dd::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_TrapIfOp(this: *mut Self, op: *const TrapIfOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_TrapIfOp::hash_value(op as *const OperationT_TrapIfOp, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_679e(
        this: *mut Self,
        op: *const TruncateJSPrimitiveToUntaggedOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_TruncateJSPrimitiveToUntaggedOp::hash_value(
            &raw const (*op).base.base,
            hashing_strategy::kDefault,
        );
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_a893(
        this: *mut Self,
        op: *const TruncateJSPrimitiveToWord32OrDeoptOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_8435::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_TryChangeOp(this: *mut Self, op: *const TryChangeOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_TryChangeOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_TypedArrayLengthOp(
        this: *mut Self,
        op: *const TypedArrayLengthOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_TypedArrayLengthOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_WasmAllocateArrayOp(
        this: *mut Self,
        op: *const WasmAllocateArrayOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_WasmAllocateArrayOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_WasmAllocateStructOp(
        this: *mut Self,
        op: *const WasmAllocateStructOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_WasmAllocateStructOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_WasmFXArgBufferOp(
        this: *mut Self,
        op: *const WasmFXArgBufferOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_WasmFXArgBufferOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_WasmIncCoverageCounterOp(
        this: *mut Self,
        op: *const WasmIncCoverageCounterOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_WasmIncCoverageCounterOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_WasmRefFuncOp(
        this: *mut Self,
        op: *const WasmRefFuncOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_WasmRefFuncOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_WasmStackCheckOp(
        this: *mut Self,
        op: *const WasmStackCheckOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_WasmStackCheckOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_WasmTypeAnnotationOp(
        this: *mut Self,
        op: *const WasmTypeAnnotationOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_WasmTypeAnnotationOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_WasmTypeCastOp(
        this: *mut Self,
        op: *const WasmTypeCastOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_WasmTypeCastOp::hash_value(op as *const OperationT_WasmTypeCastOp, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_WasmTypeCheckOp(
        this: *mut Self,
        op: *const WasmTypeCheckOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_WasmTypeCheckOp::hash_value(op as *const OperationT_WasmTypeCheckOp, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_WeakCollectionGetOp(
        this: *mut Self,
        op: *const WeakCollectionGetOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_WeakCollectionGetOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Word32PairBinopOp(
        this: *mut Self,
        op: *const Word32PairBinopOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Word32PairBinopOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Word64Add3Op(
        this: *mut Self,
        op: *const Word64Add3Op,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Word64Add3Op::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Word64AddSub128BinopOp(
        this: *mut Self,
        op: *const Word64AddSub128BinopOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_Word64AddSub128BinopOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_Word64MulWideOp(
        this: *mut Self,
        op: *const Word64MulWideOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash = OperationT_Word64MulWideOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_WordBinopDeoptOnOverflowOp(
        this: *mut Self,
        op: *const WordBinopDeoptOnOverflowOp,
        needs_epoch_check: bool,
    ) -> usize {
        let mut hash =
            OperationT_WordBinopDeoptOnOverflowOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_WordBinopOp(this: *mut Self, op: *const WordBinopOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_WordBinopOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_0_WordUnaryOp(this: *mut Self, op: *const WordUnaryOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_WordUnaryOp::hash_value(&raw const (*op).base.base, hashing_strategy::kDefault);
        if needs_epoch_check {
            hash = fast_hash_combine_i32_usize((*this).current_epoch_, hash);
        }
        if hash == 0 {
            return 1;
        }
        hash
    }

    #[inline]
    pub unsafe fn ComputeHash_1_PhiOp(this: *mut Self, op: *const PhiOp, needs_epoch_check: bool) -> usize {
        let mut hash = OperationT_PhiOp::hash_value(op as *const OperationT_PhiOp, hashing_strategy::kDefault);
        hash = fast_hash_combine_BlockIndex_usize(
            Block::index(Assembler_GraphVisitor_f4d1::current_block(Self::Asm(this))),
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

    #[inline]
    pub unsafe fn NextEntryIndex(this: *mut Self, index: usize) -> usize { index.wrapping_add(1) & (*this).mask_ }

    #[inline]
    pub unsafe fn is_disabled(this: *mut Self) -> bool { ScopeCounter::is_active(&raw mut (*this).disabled_scope_) }
}
