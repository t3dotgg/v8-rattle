// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/assembler.h

use crate::include::v8_internal::{ExternalPointerTag, kBoundedSizeShift, kSmiShiftSize, kSmiTag, kSmiTagMask, kSmiTagSize};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::{isnan, isnan_f64};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::__utility::integer_sequence::integer_sequence_usize_0;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::tuple::tuple;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::{Use, bit_cast_usize_f64};
use crate::src::base::small_vector::{
    SmallVector_Block_ptr_8, SmallVector_OpIndex_16, SmallVector_OpIndex_8, SmallVector_V_Any_8,
    SmallVector_V_BigInt_2, SmallVector_V_Boolean_2, SmallVector_V_Float64_2, SmallVector_V_Number_2,
    SmallVector_V_Object_2, SmallVector_V_String__2, SmallVector_V_Union_HeapNumber_Undefined_2,
    SmallVector_V_Word32_2,
};
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow, SharedFlag};
use crate::src::base::template_utils::tuple_drop_1_tuple_bool_ref;
use crate::src::base::vector::{
    VectorOf_OpIndex_OpIndex_ptr, VectorOf_SmallVector_OpIndex_8_ref, VectorOf_SmallVector_V_Any_8_ref,
    VectorOf_SmallVector_V_BigInt_2_ref, VectorOf_SmallVector_V_Boolean_2_ref, VectorOf_SmallVector_V_Float64_2_ref,
    VectorOf_SmallVector_V_Number_2_ref, VectorOf_SmallVector_V_Object_2_ref, VectorOf_SmallVector_V_String__2_ref,
    VectorOf_SmallVector_V_Word32_2_ref, VectorOf_d4d3, Vector_EffectHandler, Vector_V_BigInt, Vector_V_Boolean,
    Vector_V_Float64, Vector_V_Number, Vector_V_Object, Vector_V_String_, Vector_V_Union_HeapNumber_Undefined,
    Vector_V_Word32, Vector_const_OpIndex, Vector_const_RegisterRepresentation, Vector_const_V_Any,
};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::copies::lib::__algorithm::find_if::find_if_EffectHandler_ptr_Lambda;
use crate::src::builtins::copies::lib::tuple::{
    apply_Lambda_1291, apply_Lambda_42c1, apply_Lambda_e992, apply_Lambda_tuple_V_BigInt_ref,
    apply_Lambda_tuple_V_Boolean_ref, apply_Lambda_tuple_V_Number_ref, apply_Lambda_tuple_V_Object_ref,
    apply_Lambda_tuple_V_String__ref, apply_Lambda_tuple_ref,
};
use crate::src::builtins::copies::src::compiler::turboshaft::access_builder::FieldAccessTS_Union_HeapNumber_Oddball_Float64;
use crate::src::builtins::copies::src::compiler::turboshaft::builtin_call_descriptors::builtin_Descriptor_NonNumberToNumeric;
use crate::src::builtins::copies::src::compiler::turboshaft::index::{V_BytecodeArray, V_Oddball, V_Smi_rep_};
use crate::src::builtins::copies::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer_43c5;
use crate::src::builtins::copies::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer_6e09;
use crate::src::builtins::copies::src::compiler::turboshaft::runtime_call_descriptors::{
    runtime_Descriptor_BigIntUnaryOp, runtime_Descriptor_ReThrow,
};
use crate::src::builtins::copies::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_7556, UniformReducerAdapter_7556_ReduceAllocateContinuation,
    UniformReducerAdapter_7556_ReduceBranchContinuation, UniformReducerAdapter_7556_ReduceCallContinuation,
    UniformReducerAdapter_7556_ReduceChangeContinuation, UniformReducerAdapter_7556_ReduceCommentContinuation,
    UniformReducerAdapter_7556_ReduceComparisonContinuation, UniformReducerAdapter_7556_ReduceConstantContinuation,
    UniformReducerAdapter_7556_ReduceFloatBinopContinuation, UniformReducerAdapter_7556_ReduceFloatUnaryContinuation,
    UniformReducerAdapter_7556_ReduceFrameConstantContinuation,
    UniformReducerAdapter_7556_ReduceFrameStateContinuation, UniformReducerAdapter_7556_ReduceGotoContinuation,
    UniformReducerAdapter_7556_ReduceLoadContinuation,
    UniformReducerAdapter_7556_ReduceLoadExternalPointerContinuation,
    UniformReducerAdapter_7556_ReduceLoadRootRegisterContinuation,
    UniformReducerAdapter_7556_ReduceMakeTupleContinuation,
    UniformReducerAdapter_7556_ReduceOverflowCheckedBinopContinuation,
    UniformReducerAdapter_7556_ReduceParameterContinuation,
    UniformReducerAdapter_7556_ReducePendingLoopPhiContinuation, UniformReducerAdapter_7556_ReducePhiContinuation,
    UniformReducerAdapter_7556_ReduceProjectionContinuation, UniformReducerAdapter_7556_ReduceRttCanonContinuation,
    UniformReducerAdapter_7556_ReduceShiftContinuation, UniformReducerAdapter_7556_ReduceStoreContinuation,
    UniformReducerAdapter_7556_ReduceTaggedBitcastContinuation, UniformReducerAdapter_7556_ReduceTailCallContinuation,
    UniformReducerAdapter_7556_ReduceUnreachableContinuation, UniformReducerAdapter_7556_ReduceWordBinopContinuation,
};
use crate::src::builtins::copies::src::compiler::turboshaft::variable_reducer::VariableReducer_9797;
use crate::src::builtins::number_builtins_reducer::NumberBuiltinsReducer_5626;
use crate::src::codegen::code_factory::CodeFactory;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::turboshaft_builtins_assembler::{BuiltinsReducer_3ab1, FeedbackCollectorReducer_35d3};
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, ArgvMode, BranchHint, allocation_type, argv_mode, branch_hint,
    kMinParameterIndex, kTaggedAligned, stub_call_mode,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::code_assembler::CodeAssembler_MessageWithSourceLocation;
use crate::src::compiler::globals::{CheckForMinusZeroMode, check_for_minus_zero_mode, kTaggedBase};
use crate::src::compiler::simplified_operator::{ElementAccess, FieldAccess};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::access_builder::{
    AccessBuilderTS, ElementAccessTS_SeqTwoByteString_Word32, FieldAccessTS_HeapNumber_Float64,
    FieldAccessTS_Name_Word32, FieldAccessTS_Object_Map, FieldAccessTS_String__Word32,
};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, CanonicalizeEmbeddedBuiltinsConstantIfNeededImpl, ConditionWithHint, ConditionalGotoStatus, Label,
    LabelBase_0, LabelBase_0_BigInt, LabelBase_0_BigInt_BlockData, LabelBase_0_BigInt_Likelyness,
    LabelBase_0_BlockData, LabelBase_0_Boolean, LabelBase_0_Boolean_BlockData, LabelBase_0_Boolean_Likelyness,
    LabelBase_0_Float64, LabelBase_0_Float64_BlockData, LabelBase_0_Float64_Likelyness, LabelBase_0_Likelyness,
    LabelBase_0_Number, LabelBase_0_Number_BlockData, LabelBase_0_Number_Likelyness, LabelBase_0_Object,
    LabelBase_0_Object_BlockData, LabelBase_0_Object_Likelyness, LabelBase_0_String_, LabelBase_0_String__BlockData,
    LabelBase_0_String__Likelyness, LabelBase_0_Union_HeapNumber_Undefined,
    LabelBase_0_Union_HeapNumber_Undefined_BlockData, LabelBase_0_Union_HeapNumber_Undefined_Likelyness,
    LabelBase_0_Word32, LabelBase_0_Word32_BlockData, LabelBase_0_Word32_Likelyness, LabelBase_1,
    LabelBase_1_BlockData, Label_BigInt, Label_Boolean, Label_Float64, Label_Number, Label_Object, Label_String_,
    Label_Union_HeapNumber_Undefined, Label_Word32, LoopLabel, MakeShadowy, MakeShadowy_1865,
    MakeShadowy_AllocationAlignment_ref, MakeShadowy_AllocationType_ref, MakeShadowy_Any,
    MakeShadowy_Any_Vector_const_V_Any, MakeShadowy_Assumption_ref, MakeShadowy_Block_ptr_ref,
    MakeShadowy_BranchHint_ref, MakeShadowy_CallTarget, MakeShadowy_ExternalPointerTag_ref,
    MakeShadowy_ExternalReference_ref, MakeShadowy_FixedArray, MakeShadowy_Float, MakeShadowy_Float32,
    MakeShadowy_Float32_ref, MakeShadowy_Float64, MakeShadowy_Float64_ref, MakeShadowy_FloatRepresentation_ref,
    MakeShadowy_FrameStateData_ptr_ref, MakeShadowy_MemoryRepresentation_ref, MakeShadowy_ModuleTypeIndex_ref,
    MakeShadowy_OpEffects_ref, MakeShadowy_OptionalOpIndex_ref, MakeShadowy_OptionalV_LazyFrameState_ref,
    MakeShadowy_RegisterRepresentation_ref, MakeShadowy_Storage_ref, MakeShadowy_TSCallDescriptor_ptr_ref,
    MakeShadowy_Tagged_Smi_ref, MakeShadowy_TrustedPointerTag_ref, MakeShadowy_Vector_EffectHandler_ref,
    MakeShadowy_Vector_const_OpIndex, MakeShadowy_Word, MakeShadowy_Word32, MakeShadowy_Word64,
    MakeShadowy_WordRepresentation_ref, MakeShadowy_WriteBarrierKind_ref, MakeShadowy_bool_ref, MakeShadowy_i32_ref,
    MakeShadowy_i8_ptr_ref, MakeShadowy_optional_AtomicMemoryOrder_ref, MakeShadowy_u16_ref, MakeShadowy_u8_ref,
    MakeShadowy_usize_ref, Uninitialized_FreshlyAllocatedBigInt, Uninitialized_HeapNumber,
    Uninitialized_SeqTwoByteString, detail_MakeShadowy_Kind_ref_Kind_ref_1163_023b8,
    detail_MakeShadowy_Kind_ref_Kind_ref_1163_12ca1, detail_MakeShadowy_Kind_ref_Kind_ref_1163_14bbd,
    detail_MakeShadowy_Kind_ref_Kind_ref_1163_2e208, detail_MakeShadowy_Kind_ref_Kind_ref_1163_323e1,
    detail_MakeShadowy_Kind_ref_Kind_ref_1163_59113, detail_MakeShadowy_Kind_ref_Kind_ref_1163_7c37c,
    detail_MakeShadowy_Kind_ref_Kind_ref_1163_7c977, detail_MakeShadowy_Kind_ref_Kind_ref_1163_aa255,
    detail_MakeShadowy_Kind_ref_Kind_ref_1163_e81d8, detail_MakeShadowy_Kind_ref_Kind_ref_1163_ff332, kBranch,
    kGotoDestination,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    builtin_NonNumberToNumeric, builtin_NonNumberToNumeric_Arguments,
};
use crate::src::compiler::turboshaft::call_descriptors_util::CallDescriptorBuilder;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::{Block, Graph, block_kind};
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Float32_f32, ConstOrV_Float64_f64, ConstOrV_Smi_Tagged_Smi, ConstOrV_Word32_u32, ConstOrV_Word64_usize,
    OpIndex, OptionalOpIndex, OptionalV_LazyFrameState, ShadowyOpIndex, ShadowyOpIndexVectorWrapper, V_Any,
    V_AnyFrameState, V_AnyOrNone, V_BigInt, V_Boolean, V_CallTarget, V_Code, V_Context, V_False, V_FixedArray, V_Float,
    V_Float32, V_Float64, V_FreshlyAllocatedBigInt, V_HeapNumber, V_HeapObject, V_HeapObject_rep_, V_JSPrimitive,
    V_Map, V_MaybeObject, V_None_, V_Number, V_Numeric, V_Object, V_Object_rep_, V_SeqTwoByteString, V_Smi, V_String_,
    V_True, V_Undefined, V_Union_HeapNumber_Undefined, V_Untagged, V_Word, V_Word32, V_Word32Pair, V_Word64,
    V_Word64_rep_,
};
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, BranchOp, CallOp, CatchBlockBeginOp, ChangeOp, ChangeOp_Assumption, ChangeOp_Kind, CheckExceptionOp,
    CommentOp, ComparisonOp, ComparisonOp_Kind, ConstantOp, ConstantOp_Kind, ConstantOp_Storage,
    ConvertUntaggedToJSPrimitiveOp_InputInterpretation, ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind, DidntThrowOp,
    EffectHandler, FloatBinopOp, FloatBinopOp_Kind, FloatUnaryOp, FloatUnaryOp_Kind, FrameConstantOp,
    FrameConstantOp_Kind, FrameStateOp, GotoOp, LoadExternalPointerOp, LoadOp, LoadOp_Kind, LoadRootRegisterOp,
    MakeTupleOp, NumericKind, OpEffects, Operation, OperationT_AllocateOp, OperationT_BranchOp, OperationT_CallOp,
    OperationT_CatchBlockBeginOp, OperationT_ChangeOp, OperationT_CheckExceptionOp, OperationT_CommentOp,
    OperationT_ComparisonOp, OperationT_ConstantOp, OperationT_DidntThrowOp, OperationT_FloatBinopOp,
    OperationT_FloatUnaryOp, OperationT_FrameConstantOp, OperationT_FrameStateOp, OperationT_GotoOp,
    OperationT_LoadExternalPointerOp, OperationT_LoadOp, OperationT_LoadRootRegisterOp, OperationT_MakeTupleOp,
    OperationT_OverflowCheckedBinopOp, OperationT_ParameterOp, OperationT_PendingLoopPhiOp, OperationT_PhiOp,
    OperationT_ProjectionOp, OperationT_RttCanonOp, OperationT_ShiftOp, OperationT_StoreOp, OperationT_TaggedBitcastOp,
    OperationT_TailCallOp, OperationT_UnreachableOp, OperationT_WordBinopOp, OverflowCheckedBinopOp,
    OverflowCheckedBinopOp_Kind, ParameterOp, PendingLoopPhiOp, PhiOp, ProjectionOp, RttCanonOp, ShiftOp, ShiftOp_Kind,
    StoreOp, SupportedOperations, SwitchOp, TSCallDescriptor, TaggedBitcastOp, TaggedBitcastOp_Kind, TailCallOp,
    UnreachableOp, WordBinopOp, WordBinopOp_Kind, change_op_assumption, change_op_kind, comparison_op_kind,
    constant_op_kind, convert_untagged_to_js_primitive_op_input_interpretation,
    convert_untagged_to_js_primitive_op_js_primitive_kind, float_binop_op_kind, float_unary_op_kind,
    frame_constant_op_kind, numeric_kind, opcode, overflow_checked_binop_op_kind, shift_op_kind,
    tagged_bitcast_op_kind, word_binop_op_kind,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, turboshaft_pipeline_kind};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    runtime_BigIntUnaryOp, runtime_BigIntUnaryOp_Arguments, runtime_ReThrow, runtime_ReThrow_Arguments,
};
use crate::src::compiler::turboshaft::sidetable::{
    GrowingOpIndexSidetable_OpIndex, GrowingOpIndexSidetable_SourcePosition, GrowingSidetable_SourcePosition_OpIndex,
};
use crate::src::compiler::turboshaft::snapshot_table::Variable;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName_compilation_zone;
use crate::src::compiler::write_barrier_kind::{WriteBarrierKind, kMapWriteBarrier};
use crate::src::copies::base::macros::bit_cast_u32_f32;
use crate::src::copies::lib::__functional::function::__Cr_function_fn_f9fd1;
use crate::src::copies::lib::__optional::optional::{optional_AtomicMemoryOrder, optional_tuple};
use crate::src::copies::lib::__utility::integer_sequence::integer_sequence_usize;
use crate::src::copies::lib::tuple::{
    get_0_SmallVector_V_BigInt_2, get_0_SmallVector_V_Boolean_2, get_0_SmallVector_V_Float64_2,
    get_0_SmallVector_V_Number_2, get_0_SmallVector_V_Object_2, get_0_SmallVector_V_String__2,
    get_0_SmallVector_V_Word32_2, get_0_bool, get_0_bool_1102, get_0_e780, make_tuple_bool_ref_LoopLabel_Label,
    tuple_ConstOrV_Float64_f64, tuple_ConstOrV_Word32_u32, tuple_V_BigInt, tuple_V_Boolean, tuple_V_Float64,
    tuple_V_Number, tuple_V_Object, tuple_V_String_, tuple_V_Union_HeapNumber_Undefined, tuple_V_Word32, tuple_bool,
    tuple_bool_LoopLabel_Label, tuple_bool_V_BigInt, tuple_bool_V_Boolean, tuple_bool_V_Float64, tuple_bool_V_Number,
    tuple_bool_V_Object, tuple_bool_V_String_, tuple_bool_V_Word32, tuple_bool_bb91, tuple_cat_tuple_bool_6cdd,
    tuple_cat_tuple_bool_tuple, tuple_cat_tuple_bool_tuple_V_BigInt, tuple_cat_tuple_bool_tuple_V_Boolean,
    tuple_cat_tuple_bool_tuple_V_Float64, tuple_cat_tuple_bool_tuple_V_Number, tuple_cat_tuple_bool_tuple_V_Object,
    tuple_cat_tuple_bool_tuple_V_String_, tuple_cat_tuple_bool_tuple_V_Word32, tuple_cat_tuple_bool_tuple_ref,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{
    Handle_Code, Handle_False, Handle_HeapObject, Handle_Map, Handle_True, Handle_Undefined,
};
use crate::src::handles::maybe_handles::MaybeHandle_Code;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::interpreter::interpreter_generator_tsa::BytecodeHandlerReducer_57de;
use crate::src::objects::casting::{Cast_Map_Object_Handle, Cast_Undefined_Object_Handle};
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::roots::roots::RootsTable;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::trusted_pointer_tag::{TrustedPointerTag, kTrustedPointerNullTag};
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::memcopy::MemCopy;
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::zone::zone::Zone;

pub unsafe fn ResolveAll_431d(assembler: *mut Assembler_e670, const_or_values: tuple) -> tuple {
    apply_Lambda_tuple_ref(&mut ResolveAll_431d_Lambda { assembler }, const_or_values)
}

pub unsafe fn ResolveAll_be5b(
    assembler: *mut Assembler_e670,
    const_or_values: *const tuple_ConstOrV_Float64_f64,
) -> tuple_V_Float64 {
    apply_Lambda_42c1(&mut ResolveAll_be5b_Lambda { assembler }, const_or_values)
}

pub unsafe fn ResolveAll_cd98(
    assembler: *mut Assembler_e670,
    const_or_values: *const tuple_ConstOrV_Word32_u32,
) -> tuple_V_Word32 {
    apply_Lambda_e992(&mut ResolveAll_cd98_Lambda { assembler }, const_or_values)
}

pub unsafe fn ResolveAll_31b9(
    assembler: *mut Assembler_e670,
    const_or_values: *const tuple_V_BigInt,
) -> tuple_V_BigInt {
    apply_Lambda_tuple_V_BigInt_ref(&mut ResolveAll_31b9_Lambda { assembler }, const_or_values)
}

pub unsafe fn ResolveAll_506a(
    assembler: *mut Assembler_e670,
    const_or_values: *const tuple_V_Boolean,
) -> tuple_V_Boolean {
    apply_Lambda_tuple_V_Boolean_ref(&mut ResolveAll_506a_Lambda { assembler }, const_or_values)
}

pub unsafe fn ResolveAll_b3c6(
    assembler: *mut Assembler_e670,
    const_or_values: *const tuple_V_Object,
) -> tuple_V_Object {
    apply_Lambda_tuple_V_Object_ref(&mut ResolveAll_b3c6_Lambda { assembler }, const_or_values)
}

pub unsafe fn ResolveAll_c8e1(
    assembler: *mut Assembler_e670,
    const_or_values: *const tuple_V_String_,
) -> tuple_V_String_ {
    apply_Lambda_tuple_V_String__ref(&mut ResolveAll_c8e1_Lambda { assembler }, const_or_values)
}

pub unsafe fn ResolveAll_e7d1(
    assembler: *mut Assembler_e670,
    const_or_values: *const tuple_V_Union_HeapNumber_Undefined,
) -> tuple_V_Union_HeapNumber_Undefined {
    apply_Lambda_1291(&mut ResolveAll_e7d1_Lambda { assembler }, const_or_values)
}

pub unsafe fn ResolveAll_2120(
    assembler: *mut Assembler_e670,
    const_or_values: *const tuple_V_Number,
) -> tuple_V_Number {
    apply_Lambda_tuple_V_Number_ref(&mut ResolveAll_2120_Lambda { assembler }, const_or_values)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveAll_c8e1_Lambda {
    pub assembler: *mut Assembler_e670,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveAll_431d_Lambda {
    pub assembler: *mut Assembler_e670,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveAll_cd98_Lambda {
    pub assembler: *mut Assembler_e670,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveAll_506a_Lambda {
    pub assembler: *mut Assembler_e670,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveAll_2120_Lambda {
    pub assembler: *mut Assembler_e670,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveAll_b3c6_Lambda {
    pub assembler: *mut Assembler_e670,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveAll_e7d1_Lambda {
    pub assembler: *mut Assembler_e670,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveAll_31b9_Lambda {
    pub assembler: *mut Assembler_e670,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveAll_be5b_Lambda {
    pub assembler: *mut Assembler_e670,
}

impl ResolveAll_431d_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> tuple { rt::zeroed!(tuple) }
}

impl ResolveAll_be5b_Lambda {
    #[inline]
    pub unsafe fn call_const_ConstOrV_Float64_f64(
        this: *const Self,
        args: *const ConstOrV_Float64_f64,
    ) -> tuple_V_Float64 {
        tuple_V_Float64::new_V_Float64_0(AssemblerOpInterface_4a7d::resolve_ConstOrV_Float64_f64_ref(
            &raw mut (*(*this).assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            args,
        ))
    }
}

impl ResolveAll_cd98_Lambda {
    #[inline]
    pub unsafe fn call_const_ConstOrV_Word32_u32(
        this: *const Self,
        args: *const ConstOrV_Word32_u32,
    ) -> tuple_V_Word32 {
        tuple_V_Word32::new_V_Word32_0(AssemblerOpInterface_4a7d::resolve(
            &raw mut (*(*this).assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            args,
        ))
    }
}

impl ResolveAll_31b9_Lambda {
    #[inline]
    pub unsafe fn call_const_V_BigInt(this: *const Self, args: V_BigInt) -> tuple_V_BigInt {
        tuple_V_BigInt::new_V_BigInt_0(AssemblerOpInterface_4a7d::resolve_BigInt(
            &raw mut (*(*this).assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            args,
        ))
    }
}

impl ResolveAll_506a_Lambda {
    #[inline]
    pub unsafe fn call_const_V_Boolean(this: *const Self, args: V_Boolean) -> tuple_V_Boolean {
        tuple_V_Boolean::new_V_Boolean_0(AssemblerOpInterface_4a7d::resolve_Boolean(
            &raw mut (*(*this).assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            args,
        ))
    }
}

impl ResolveAll_b3c6_Lambda {
    #[inline]
    pub unsafe fn call_const_V_Object(this: *const Self, args: V_Object) -> tuple_V_Object {
        tuple_V_Object::new_V_Object_0(AssemblerOpInterface_4a7d::resolve_Object(
            &raw mut (*(*this).assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            args,
        ))
    }
}

impl ResolveAll_c8e1_Lambda {
    #[inline]
    pub unsafe fn call_const_V_String_(this: *const Self, args: V_String_) -> tuple_V_String_ {
        tuple_V_String_::new_V_String__0(AssemblerOpInterface_4a7d::resolve_String_(
            &raw mut (*(*this).assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            args,
        ))
    }
}

impl ResolveAll_e7d1_Lambda {
    #[inline]
    pub unsafe fn call_a7df(
        this: *const Self,
        args: V_Union_HeapNumber_Undefined,
    ) -> tuple_V_Union_HeapNumber_Undefined {
        tuple_V_Union_HeapNumber_Undefined::new_V_Union_HeapNumber_Undefined_0(
            AssemblerOpInterface_4a7d::resolve_Union_HeapNumber_Undefined(
                &raw mut (*(*this).assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                args,
            ),
        )
    }
}

impl ResolveAll_2120_Lambda {
    #[inline]
    pub unsafe fn call_const_V_Number(this: *const Self, args: V_Number) -> tuple_V_Number {
        tuple_V_Number::new_V_Number_0(AssemblerOpInterface_4a7d::resolve_Number(
            &raw mut (*(*this).assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            args,
        ))
    }
}

impl LabelBase_0_BigInt {
    #[inline]
    pub unsafe fn Goto_7ce5(this: *mut Self, assembler: *mut Assembler_e670, values: *const tuple_V_BigInt) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        AssemblerOpInterface_4a7d::Goto(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            (*this).data_.block,
        );
        Self::RecordValues(current_block, &raw mut (*this).data_, values);
    }
}

impl LabelBase_0_Boolean {
    #[inline]
    pub unsafe fn Goto_478d(this: *mut Self, assembler: *mut Assembler_e670, values: *const tuple_V_Boolean) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        AssemblerOpInterface_4a7d::Goto(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            (*this).data_.block,
        );
        Self::RecordValues(current_block, &raw mut (*this).data_, values);
    }
}

impl LabelBase_0_Object {
    #[inline]
    pub unsafe fn Goto_a955(this: *mut Self, assembler: *mut Assembler_e670, values: *const tuple_V_Object) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        AssemblerOpInterface_4a7d::Goto(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            (*this).data_.block,
        );
        Self::RecordValues(current_block, &raw mut (*this).data_, values);
    }
}

impl LabelBase_0_String_ {
    #[inline]
    pub unsafe fn Goto_9fdd(this: *mut Self, assembler: *mut Assembler_e670, values: *const tuple_V_String_) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        AssemblerOpInterface_4a7d::Goto(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            (*this).data_.block,
        );
        Self::RecordValues(current_block, &raw mut (*this).data_, values);
    }
}

impl LabelBase_0_Union_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn Goto_9629(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        values: *const tuple_V_Union_HeapNumber_Undefined,
    ) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        AssemblerOpInterface_4a7d::Goto(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            (*this).data_.block,
        );
        Self::RecordValues(current_block, &raw mut (*this).data_, values);
    }
}

impl LabelBase_0_Number {
    #[inline]
    pub unsafe fn Goto_9686(this: *mut Self, assembler: *mut Assembler_e670, values: *const tuple_V_Number) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        AssemblerOpInterface_4a7d::Goto(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            (*this).data_.block,
        );
        Self::RecordValues(current_block, &raw mut (*this).data_, values);
    }
}

impl LabelBase_0_Float64 {
    #[inline]
    pub unsafe fn Goto_3358(this: *mut Self, assembler: *mut Assembler_e670, values: *const tuple_V_Float64) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        AssemblerOpInterface_4a7d::Goto(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            (*this).data_.block,
        );
        Self::RecordValues(current_block, &raw mut (*this).data_, values);
    }
}

impl LabelBase_0_Word32 {
    #[inline]
    pub unsafe fn Goto_49d4(this: *mut Self, assembler: *mut Assembler_e670, values: *const tuple_V_Word32) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        AssemblerOpInterface_4a7d::Goto(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            (*this).data_.block,
        );
        Self::RecordValues(current_block, &raw mut (*this).data_, values);
    }
}

impl LabelBase_0 {
    #[inline]
    pub unsafe fn Goto_63a3(this: *mut Self, assembler: *mut Assembler_e670, values: *const tuple) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        AssemblerOpInterface_4a7d::Goto(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            (*this).data_.block,
        );
        Self::RecordValues(current_block, &raw mut (*this).data_, *values);
    }
}

impl LabelBase_1 {
    #[inline]
    pub unsafe fn Goto_e844(this: *mut Self, assembler: *mut Assembler_e670, values: *const tuple) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        AssemblerOpInterface_4a7d::Goto(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            (*this).data_.block,
        );
        Self::RecordValues(current_block, &raw mut (*this).data_, *values);
    }
}

impl LabelBase_0_BigInt {
    #[inline]
    pub unsafe fn GotoIf_c64b(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        condition: OpIndex,
        mut hint: BranchHint,
        values: *const tuple_V_BigInt,
    ) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        // We give the block likelyness a preference here.
        if (*this).data_.likelyness as i32 == Self::kLikely as i32 {
            hint = branch_hint::kTrue;
        }
        if (*this).data_.likelyness as i32 == Self::kUnlikely as i32 {
            hint = branch_hint::kFalse;
        }
        if (AssemblerOpInterface_4a7d::GotoIf(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            V_Word32::new_OpIndex(condition),
            (*this).data_.block,
            hint,
        ) as i32
            & kGotoDestination as i32)
            != 0
        {
            Self::RecordValues(current_block, &raw mut (*this).data_, values);
        }
    }
}

impl LabelBase_0_String_ {
    #[inline]
    pub unsafe fn GotoIf_260b(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        condition: OpIndex,
        mut hint: BranchHint,
        values: *const tuple_V_String_,
    ) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        // We give the block likelyness a preference here.
        if (*this).data_.likelyness as i32 == Self::kLikely as i32 {
            hint = branch_hint::kTrue;
        }
        if (*this).data_.likelyness as i32 == Self::kUnlikely as i32 {
            hint = branch_hint::kFalse;
        }
        if (AssemblerOpInterface_4a7d::GotoIf(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            V_Word32::new_OpIndex(condition),
            (*this).data_.block,
            hint,
        ) as i32
            & kGotoDestination as i32)
            != 0
        {
            Self::RecordValues(current_block, &raw mut (*this).data_, values);
        }
    }
}

impl LabelBase_0_Union_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn GotoIf_7e3c(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        condition: OpIndex,
        mut hint: BranchHint,
        values: *const tuple_V_Union_HeapNumber_Undefined,
    ) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        // We give the block likelyness a preference here.
        if (*this).data_.likelyness as i32 == Self::kLikely as i32 {
            hint = branch_hint::kTrue;
        }
        if (*this).data_.likelyness as i32 == Self::kUnlikely as i32 {
            hint = branch_hint::kFalse;
        }
        if (AssemblerOpInterface_4a7d::GotoIf(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            V_Word32::new_OpIndex(condition),
            (*this).data_.block,
            hint,
        ) as i32
            & kGotoDestination as i32)
            != 0
        {
            Self::RecordValues(current_block, &raw mut (*this).data_, values);
        }
    }
}

impl LabelBase_0_Number {
    #[inline]
    pub unsafe fn GotoIf_5ea8(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        condition: OpIndex,
        mut hint: BranchHint,
        values: *const tuple_V_Number,
    ) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        // We give the block likelyness a preference here.
        if (*this).data_.likelyness as i32 == Self::kLikely as i32 {
            hint = branch_hint::kTrue;
        }
        if (*this).data_.likelyness as i32 == Self::kUnlikely as i32 {
            hint = branch_hint::kFalse;
        }
        if (AssemblerOpInterface_4a7d::GotoIf(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            V_Word32::new_OpIndex(condition),
            (*this).data_.block,
            hint,
        ) as i32
            & kGotoDestination as i32)
            != 0
        {
            Self::RecordValues(current_block, &raw mut (*this).data_, values);
        }
    }
}

impl LabelBase_0_Float64 {
    #[inline]
    pub unsafe fn GotoIf_4196(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        condition: OpIndex,
        mut hint: BranchHint,
        values: *const tuple_V_Float64,
    ) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        // We give the block likelyness a preference here.
        if (*this).data_.likelyness as i32 == Self::kLikely as i32 {
            hint = branch_hint::kTrue;
        }
        if (*this).data_.likelyness as i32 == Self::kUnlikely as i32 {
            hint = branch_hint::kFalse;
        }
        if (AssemblerOpInterface_4a7d::GotoIf(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            V_Word32::new_OpIndex(condition),
            (*this).data_.block,
            hint,
        ) as i32
            & kGotoDestination as i32)
            != 0
        {
            Self::RecordValues(current_block, &raw mut (*this).data_, values);
        }
    }
}

impl LabelBase_0_Word32 {
    #[inline]
    pub unsafe fn GotoIf_6809(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        condition: OpIndex,
        mut hint: BranchHint,
        values: *const tuple_V_Word32,
    ) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        // We give the block likelyness a preference here.
        if (*this).data_.likelyness as i32 == Self::kLikely as i32 {
            hint = branch_hint::kTrue;
        }
        if (*this).data_.likelyness as i32 == Self::kUnlikely as i32 {
            hint = branch_hint::kFalse;
        }
        if (AssemblerOpInterface_4a7d::GotoIf(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            V_Word32::new_OpIndex(condition),
            (*this).data_.block,
            hint,
        ) as i32
            & kGotoDestination as i32)
            != 0
        {
            Self::RecordValues(current_block, &raw mut (*this).data_, values);
        }
    }
}

impl LabelBase_0 {
    #[inline]
    pub unsafe fn GotoIf_7a01(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        condition: OpIndex,
        mut hint: BranchHint,
        values: *const tuple,
    ) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        // We give the block likelyness a preference here.
        if (*this).data_.likelyness as i32 == Self::kLikely as i32 {
            hint = branch_hint::kTrue;
        }
        if (*this).data_.likelyness as i32 == Self::kUnlikely as i32 {
            hint = branch_hint::kFalse;
        }
        if (AssemblerOpInterface_4a7d::GotoIf(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            V_Word32::new_OpIndex(condition),
            (*this).data_.block,
            hint,
        ) as i32
            & kGotoDestination as i32)
            != 0
        {
            Self::RecordValues(current_block, &raw mut (*this).data_, *values);
        }
    }
}

impl LabelBase_0_Float64 {
    #[inline]
    pub unsafe fn GotoIfNot_0a9d(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        condition: OpIndex,
        mut hint: BranchHint,
        values: *const tuple_V_Float64,
    ) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        // We give the block likelyness a preference here.
        if (*this).data_.likelyness as i32 == Self::kLikely as i32 {
            hint = branch_hint::kFalse;
        }
        if (*this).data_.likelyness as i32 == Self::kUnlikely as i32 {
            hint = branch_hint::kTrue;
        }
        if (AssemblerOpInterface_4a7d::GotoIfNot(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            V_Word32::new_OpIndex(condition),
            (*this).data_.block,
            hint,
        ) as i32
            & kGotoDestination as i32)
            != 0
        {
            Self::RecordValues(current_block, &raw mut (*this).data_, values);
        }
    }
}

impl LabelBase_0_Word32 {
    #[inline]
    pub unsafe fn GotoIfNot_7ab0(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        condition: OpIndex,
        mut hint: BranchHint,
        values: *const tuple_V_Word32,
    ) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        // We give the block likelyness a preference here.
        if (*this).data_.likelyness as i32 == Self::kLikely as i32 {
            hint = branch_hint::kFalse;
        }
        if (*this).data_.likelyness as i32 == Self::kUnlikely as i32 {
            hint = branch_hint::kTrue;
        }
        if (AssemblerOpInterface_4a7d::GotoIfNot(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            V_Word32::new_OpIndex(condition),
            (*this).data_.block,
            hint,
        ) as i32
            & kGotoDestination as i32)
            != 0
        {
            Self::RecordValues(current_block, &raw mut (*this).data_, values);
        }
    }
}

impl LabelBase_0 {
    #[inline]
    pub unsafe fn GotoIfNot_53f3(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        condition: OpIndex,
        mut hint: BranchHint,
        values: *const tuple,
    ) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        // We give the block likelyness a preference here.
        if (*this).data_.likelyness as i32 == Self::kLikely as i32 {
            hint = branch_hint::kFalse;
        }
        if (*this).data_.likelyness as i32 == Self::kUnlikely as i32 {
            hint = branch_hint::kTrue;
        }
        if (AssemblerOpInterface_4a7d::GotoIfNot(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            V_Word32::new_OpIndex(condition),
            (*this).data_.block,
            hint,
        ) as i32
            & kGotoDestination as i32)
            != 0
        {
            Self::RecordValues(current_block, &raw mut (*this).data_, *values);
        }
    }
}

impl LabelBase_0_BigInt {
    #[inline]
    pub unsafe fn Bind_5757(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_BigInt {
        if !Assembler_e670::Bind(assembler, (*this).data_.block, bind_location) {
            return tuple_cat_tuple_bool_tuple_V_BigInt(
                &mut tuple_bool::new_bool_0(false),
                &mut tuple_V_BigInt::new_6b81(),
            );
        }
        tuple_cat_tuple_bool_tuple_V_BigInt(
            &mut tuple_bool::new_bool_0(true),
            &mut Self::MaterializePhis_4e58(this, assembler),
        )
    }
}

impl LabelBase_0_Boolean {
    #[inline]
    pub unsafe fn Bind_f993(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_Boolean {
        if !Assembler_e670::Bind(assembler, (*this).data_.block, bind_location) {
            return tuple_cat_tuple_bool_tuple_V_Boolean(
                &mut tuple_bool::new_bool_0(false),
                &mut tuple_V_Boolean::new_9693(),
            );
        }
        tuple_cat_tuple_bool_tuple_V_Boolean(
            &mut tuple_bool::new_bool_0(true),
            &mut Self::MaterializePhis_f6f4(this, assembler),
        )
    }
}

impl LabelBase_0_Object {
    #[inline]
    pub unsafe fn Bind_330b(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_Object {
        if !Assembler_e670::Bind(assembler, (*this).data_.block, bind_location) {
            return tuple_cat_tuple_bool_tuple_V_Object(
                &mut tuple_bool::new_bool_0(false),
                &mut tuple_V_Object::new_b614(),
            );
        }
        tuple_cat_tuple_bool_tuple_V_Object(
            &mut tuple_bool::new_bool_0(true),
            &mut Self::MaterializePhis_1791(this, assembler),
        )
    }
}

impl LabelBase_0_String_ {
    #[inline]
    pub unsafe fn Bind_c60a(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_String_ {
        if !Assembler_e670::Bind(assembler, (*this).data_.block, bind_location) {
            return tuple_cat_tuple_bool_tuple_V_String_(
                &mut tuple_bool::new_bool_0(false),
                &mut tuple_V_String_::new_f3e1(),
            );
        }
        tuple_cat_tuple_bool_tuple_V_String_(
            &mut tuple_bool::new_bool_0(true),
            &mut Self::MaterializePhis_ac4d(this, assembler),
        )
    }
}

impl LabelBase_0_Union_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn Bind_5180(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        bind_location: SourceLocation,
    ) -> tuple_bool_bb91 {
        if !Assembler_e670::Bind(assembler, (*this).data_.block, bind_location) {
            return tuple_cat_tuple_bool_6cdd(
                &mut tuple_bool::new_bool_0(false),
                &mut tuple_V_Union_HeapNumber_Undefined::new_3882(),
            );
        }
        tuple_cat_tuple_bool_6cdd(&mut tuple_bool::new_bool_0(true), &mut Self::MaterializePhis_df7a(this, assembler))
    }
}

impl LabelBase_0_Number {
    #[inline]
    pub unsafe fn Bind_66db(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_Number {
        if !Assembler_e670::Bind(assembler, (*this).data_.block, bind_location) {
            return tuple_cat_tuple_bool_tuple_V_Number(
                &mut tuple_bool::new_bool_0(false),
                &mut tuple_V_Number::new_2a13(),
            );
        }
        tuple_cat_tuple_bool_tuple_V_Number(
            &mut tuple_bool::new_bool_0(true),
            &mut Self::MaterializePhis_7131(this, assembler),
        )
    }
}

impl LabelBase_0_Float64 {
    #[inline]
    pub unsafe fn Bind_bfa0(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_Float64 {
        if !Assembler_e670::Bind(assembler, (*this).data_.block, bind_location) {
            return tuple_cat_tuple_bool_tuple_V_Float64(
                &mut tuple_bool::new_bool_0(false),
                &mut tuple_V_Float64::new_af36(),
            );
        }
        tuple_cat_tuple_bool_tuple_V_Float64(
            &mut tuple_bool::new_bool_0(true),
            &mut Self::MaterializePhis_a9a4(this, assembler),
        )
    }
}

impl LabelBase_0_Word32 {
    #[inline]
    pub unsafe fn Bind_49cc(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_Word32 {
        if !Assembler_e670::Bind(assembler, (*this).data_.block, bind_location) {
            return tuple_cat_tuple_bool_tuple_V_Word32(
                &mut tuple_bool::new_bool_0(false),
                &mut tuple_V_Word32::new_e6b8(),
            );
        }
        tuple_cat_tuple_bool_tuple_V_Word32(
            &mut tuple_bool::new_bool_0(true),
            &mut Self::MaterializePhis_3f15(this, assembler),
        )
    }
}

impl LabelBase_0 {
    #[inline]
    pub unsafe fn Bind_c5f3(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        bind_location: SourceLocation,
    ) -> tuple_bool {
        if !Assembler_e670::Bind(assembler, (*this).data_.block, bind_location) {
            return tuple_cat_tuple_bool_tuple(&mut tuple_bool::new_bool_0(false), rt::zeroed!(tuple));
        }
        tuple_cat_tuple_bool_tuple(&mut tuple_bool::new_bool_0(true), Self::MaterializePhis_a26b(this, assembler))
    }
}

impl LabelBase_1 {
    #[inline]
    pub unsafe fn Bind_72a0(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        bind_location: SourceLocation,
    ) -> tuple_bool {
        if !Assembler_e670::Bind(assembler, (*this).data_.block, bind_location) {
            return tuple_cat_tuple_bool_tuple(&mut tuple_bool::new_bool_0(false), rt::zeroed!(tuple));
        }
        tuple_cat_tuple_bool_tuple(&mut tuple_bool::new_bool_0(true), Self::MaterializePhis_9429(this, assembler))
    }
}

impl LabelBase_0_BigInt {
    #[inline]
    pub unsafe fn MaterializePhis_4e58(this: *mut Self, assembler: *mut Assembler_e670) -> tuple_V_BigInt {
        Self::MaterializePhisImpl_20ef(assembler, &raw mut (*this).data_, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl LabelBase_0_Boolean {
    #[inline]
    pub unsafe fn MaterializePhis_f6f4(this: *mut Self, assembler: *mut Assembler_e670) -> tuple_V_Boolean {
        Self::MaterializePhisImpl_9860(assembler, &raw mut (*this).data_, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl LabelBase_0_Object {
    #[inline]
    pub unsafe fn MaterializePhis_1791(this: *mut Self, assembler: *mut Assembler_e670) -> tuple_V_Object {
        Self::MaterializePhisImpl_f673(assembler, &raw mut (*this).data_, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl LabelBase_0_String_ {
    #[inline]
    pub unsafe fn MaterializePhis_ac4d(this: *mut Self, assembler: *mut Assembler_e670) -> tuple_V_String_ {
        Self::MaterializePhisImpl_1535(assembler, &raw mut (*this).data_, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl LabelBase_0_Union_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn MaterializePhis_df7a(
        this: *mut Self,
        assembler: *mut Assembler_e670,
    ) -> tuple_V_Union_HeapNumber_Undefined {
        Self::MaterializePhisImpl_91c3(assembler, &raw mut (*this).data_, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl LabelBase_0_Number {
    #[inline]
    pub unsafe fn MaterializePhis_7131(this: *mut Self, assembler: *mut Assembler_e670) -> tuple_V_Number {
        Self::MaterializePhisImpl_f277(assembler, &raw mut (*this).data_, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl LabelBase_0_Float64 {
    #[inline]
    pub unsafe fn MaterializePhis_a9a4(this: *mut Self, assembler: *mut Assembler_e670) -> tuple_V_Float64 {
        Self::MaterializePhisImpl_cc67(assembler, &raw mut (*this).data_, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl LabelBase_0_Word32 {
    #[inline]
    pub unsafe fn MaterializePhis_3f15(this: *mut Self, assembler: *mut Assembler_e670) -> tuple_V_Word32 {
        Self::MaterializePhisImpl_fa04(assembler, &raw mut (*this).data_, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl LabelBase_0 {
    #[inline]
    pub unsafe fn MaterializePhis_a26b(this: *mut Self, assembler: *mut Assembler_e670) -> tuple {
        Self::MaterializePhisImpl_ee8b(assembler, &raw mut (*this).data_, rt::zeroed!(integer_sequence_usize))
    }
}

impl LabelBase_1 {
    #[inline]
    pub unsafe fn MaterializePhis_9429(this: *mut Self, assembler: *mut Assembler_e670) -> tuple {
        Self::MaterializePhisImpl_8358(assembler, &raw mut (*this).data_, rt::zeroed!(integer_sequence_usize))
    }
}

impl LabelBase_0_BigInt {
    #[inline]
    pub unsafe fn MaterializePhisImpl_20ef(
        assembler: *mut Assembler_e670,
        data: *mut LabelBase_0_BigInt_BlockData,
        p3: integer_sequence_usize_0,
    ) -> tuple_V_BigInt {
        let predecessor_count = Block::PredecessorCount((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        // With 1 predecessor, we don't need any Phis.
        if predecessor_count == 1 {
            return tuple_V_BigInt::new_V_BigInt_ref_0(*SmallVector_V_BigInt_2::op_index(
                get_0_SmallVector_V_BigInt_2(&raw mut (*data).recorded_values),
                0,
            ));
        }
        // Construct Phis.
        tuple_V_BigInt::new_V_BigInt_0(AssemblerOpInterface_4a7d::Phi_BigInt(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &VectorOf_SmallVector_V_BigInt_2_ref(get_0_SmallVector_V_BigInt_2(&raw mut (*data).recorded_values)),
        ))
    }
}

impl LabelBase_0_Boolean {
    #[inline]
    pub unsafe fn MaterializePhisImpl_9860(
        assembler: *mut Assembler_e670,
        data: *mut LabelBase_0_Boolean_BlockData,
        p3: integer_sequence_usize_0,
    ) -> tuple_V_Boolean {
        let predecessor_count = Block::PredecessorCount((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        // With 1 predecessor, we don't need any Phis.
        if predecessor_count == 1 {
            return tuple_V_Boolean::new_V_Boolean_ref_0(*SmallVector_V_Boolean_2::op_index(
                get_0_SmallVector_V_Boolean_2(&raw mut (*data).recorded_values),
                0,
            ));
        }
        // Construct Phis.
        tuple_V_Boolean::new_V_Boolean_0(AssemblerOpInterface_4a7d::Phi_Boolean(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &VectorOf_SmallVector_V_Boolean_2_ref(get_0_SmallVector_V_Boolean_2(&raw mut (*data).recorded_values)),
        ))
    }
}

impl LabelBase_0_Object {
    #[inline]
    pub unsafe fn MaterializePhisImpl_f673(
        assembler: *mut Assembler_e670,
        data: *mut LabelBase_0_Object_BlockData,
        p3: integer_sequence_usize_0,
    ) -> tuple_V_Object {
        let predecessor_count = Block::PredecessorCount((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        // With 1 predecessor, we don't need any Phis.
        if predecessor_count == 1 {
            return tuple_V_Object::new_V_Object_ref_0(*SmallVector_V_Object_2::op_index(
                get_0_SmallVector_V_Object_2(&raw mut (*data).recorded_values),
                0,
            ));
        }
        // Construct Phis.
        tuple_V_Object::new_V_Object_0(AssemblerOpInterface_4a7d::Phi_Object(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &VectorOf_SmallVector_V_Object_2_ref(get_0_SmallVector_V_Object_2(&raw mut (*data).recorded_values)),
        ))
    }
}

impl LabelBase_0_String_ {
    #[inline]
    pub unsafe fn MaterializePhisImpl_1535(
        assembler: *mut Assembler_e670,
        data: *mut LabelBase_0_String__BlockData,
        p3: integer_sequence_usize_0,
    ) -> tuple_V_String_ {
        let predecessor_count = Block::PredecessorCount((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        // With 1 predecessor, we don't need any Phis.
        if predecessor_count == 1 {
            return tuple_V_String_::new_V_String__ref_0(*SmallVector_V_String__2::op_index(
                get_0_SmallVector_V_String__2(&raw mut (*data).recorded_values),
                0,
            ));
        }
        // Construct Phis.
        tuple_V_String_::new_V_String__0(AssemblerOpInterface_4a7d::Phi_String_(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &VectorOf_SmallVector_V_String__2_ref(get_0_SmallVector_V_String__2(&raw mut (*data).recorded_values)),
        ))
    }
}

impl LabelBase_0_Union_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn MaterializePhisImpl_91c3(
        assembler: *mut Assembler_e670,
        data: *mut LabelBase_0_Union_HeapNumber_Undefined_BlockData,
        p3: integer_sequence_usize_0,
    ) -> tuple_V_Union_HeapNumber_Undefined {
        let predecessor_count = Block::PredecessorCount((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        // With 1 predecessor, we don't need any Phis.
        if predecessor_count == 1 {
            return tuple_V_Union_HeapNumber_Undefined::new_e236(
                *SmallVector_V_Union_HeapNumber_Undefined_2::op_index(get_0_e780(&raw mut (*data).recorded_values), 0),
            );
        }
        // Construct Phis.
        tuple_V_Union_HeapNumber_Undefined::new_V_Union_HeapNumber_Undefined_0(
            AssemblerOpInterface_4a7d::Phi_Union_HeapNumber_Undefined(
                &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                &VectorOf_d4d3(get_0_e780(&raw mut (*data).recorded_values)),
            ),
        )
    }
}

impl LabelBase_0_Number {
    #[inline]
    pub unsafe fn MaterializePhisImpl_f277(
        assembler: *mut Assembler_e670,
        data: *mut LabelBase_0_Number_BlockData,
        p3: integer_sequence_usize_0,
    ) -> tuple_V_Number {
        let predecessor_count = Block::PredecessorCount((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        // With 1 predecessor, we don't need any Phis.
        if predecessor_count == 1 {
            return tuple_V_Number::new_V_Number_ref_0(*SmallVector_V_Number_2::op_index(
                get_0_SmallVector_V_Number_2(&raw mut (*data).recorded_values),
                0,
            ));
        }
        // Construct Phis.
        tuple_V_Number::new_V_Number_0(AssemblerOpInterface_4a7d::Phi_Number(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &VectorOf_SmallVector_V_Number_2_ref(get_0_SmallVector_V_Number_2(&raw mut (*data).recorded_values)),
        ))
    }
}

impl LabelBase_0_Float64 {
    #[inline]
    pub unsafe fn MaterializePhisImpl_cc67(
        assembler: *mut Assembler_e670,
        data: *mut LabelBase_0_Float64_BlockData,
        p3: integer_sequence_usize_0,
    ) -> tuple_V_Float64 {
        let predecessor_count = Block::PredecessorCount((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        // With 1 predecessor, we don't need any Phis.
        if predecessor_count == 1 {
            return tuple_V_Float64::new_V_Float64_ref_0(*SmallVector_V_Float64_2::op_index(
                get_0_SmallVector_V_Float64_2(&raw mut (*data).recorded_values),
                0,
            ));
        }
        // Construct Phis.
        tuple_V_Float64::new_V_Float64_0(AssemblerOpInterface_4a7d::Phi_Float64(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &VectorOf_SmallVector_V_Float64_2_ref(get_0_SmallVector_V_Float64_2(&raw mut (*data).recorded_values)),
        ))
    }
}

impl LabelBase_0_Word32 {
    #[inline]
    pub unsafe fn MaterializePhisImpl_fa04(
        assembler: *mut Assembler_e670,
        data: *mut LabelBase_0_Word32_BlockData,
        p3: integer_sequence_usize_0,
    ) -> tuple_V_Word32 {
        let predecessor_count = Block::PredecessorCount((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        // With 1 predecessor, we don't need any Phis.
        if predecessor_count == 1 {
            return tuple_V_Word32::new_V_Word32_ref_0(*SmallVector_V_Word32_2::op_index(
                get_0_SmallVector_V_Word32_2(&raw mut (*data).recorded_values),
                0,
            ));
        }
        // Construct Phis.
        tuple_V_Word32::new_V_Word32_0(AssemblerOpInterface_4a7d::Phi_Word32(
            &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &VectorOf_SmallVector_V_Word32_2_ref(get_0_SmallVector_V_Word32_2(&raw mut (*data).recorded_values)),
        ))
    }
}

impl LabelBase_0 {
    #[inline]
    pub unsafe fn MaterializePhisImpl_ee8b(
        assembler: *mut Assembler_e670,
        data: *mut LabelBase_0_BlockData,
        p3: integer_sequence_usize,
    ) -> tuple {
        let predecessor_count = Block::PredecessorCount((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        rt::zeroed!(tuple)
    }
}

impl LabelBase_1 {
    #[inline]
    pub unsafe fn MaterializePhisImpl_8358(
        assembler: *mut Assembler_e670,
        data: *mut LabelBase_1_BlockData,
        p3: integer_sequence_usize,
    ) -> tuple {
        let predecessor_count = Block::PredecessorCount((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        rt::zeroed!(tuple)
    }
}

impl Label {
    #[inline]
    pub unsafe fn ctor_622b(
        this: *mut Self,
        reducer: *mut FeedbackCollectorReducer_35d3,
        likelyness: LabelBase_0_Likelyness,
        l: SourceLocation,
    ) {
        LabelBase_0::ctor_Block_ptr(
            this as *mut LabelBase_0,
            Assembler_e670::NewBlock(FeedbackCollectorReducer_35d3::Asm(reducer)),
            likelyness,
            l,
        );
    }

    #[inline]
    pub unsafe fn ctor_f7af(
        this: *mut Self,
        reducer: *mut AssemblerOpInterface_4a7d,
        likelyness: LabelBase_0_Likelyness,
        l: SourceLocation,
    ) {
        LabelBase_0::ctor_Block_ptr(
            this as *mut LabelBase_0,
            Assembler_e670::NewBlock(AssemblerOpInterface_4a7d::Asm(reducer)),
            likelyness,
            l,
        );
    }

    #[inline]
    pub unsafe fn ctor_af04(
        this: *mut Self,
        reducer: *mut MachineLoweringReducer_43c5,
        likelyness: LabelBase_0_Likelyness,
        l: SourceLocation,
    ) {
        LabelBase_0::ctor_Block_ptr(
            this as *mut LabelBase_0,
            Assembler_e670::NewBlock(MachineLoweringReducer_43c5::Asm(reducer)),
            likelyness,
            l,
        );
    }
}

impl Label_BigInt {
    #[inline]
    pub unsafe fn ctor_d9e9(
        this: *mut Self,
        reducer: *mut NumberBuiltinsReducer_5626,
        likelyness: LabelBase_0_BigInt_Likelyness,
        l: SourceLocation,
    ) {
        LabelBase_0_BigInt::ctor(
            this as *mut LabelBase_0_BigInt,
            Assembler_e670::NewBlock(NumberBuiltinsReducer_5626::Asm(reducer)),
            likelyness,
            l,
        );
    }

    #[inline]
    pub unsafe fn ctor_84a4(
        this: *mut Self,
        reducer: *mut MachineLoweringReducer_43c5,
        likelyness: LabelBase_0_BigInt_Likelyness,
        l: SourceLocation,
    ) {
        LabelBase_0_BigInt::ctor(
            this as *mut LabelBase_0_BigInt,
            Assembler_e670::NewBlock(MachineLoweringReducer_43c5::Asm(reducer)),
            likelyness,
            l,
        );
    }
}

impl Label_Boolean {
    #[inline]
    pub unsafe fn ctor_80e0(
        this: *mut Self,
        reducer: *mut MachineLoweringReducer_43c5,
        likelyness: LabelBase_0_Boolean_Likelyness,
        l: SourceLocation,
    ) {
        LabelBase_0_Boolean::ctor(
            this as *mut LabelBase_0_Boolean,
            Assembler_e670::NewBlock(MachineLoweringReducer_43c5::Asm(reducer)),
            likelyness,
            l,
        );
    }
}

impl Label_Object {
    #[inline]
    pub unsafe fn ctor_3d6d(
        this: *mut Self,
        reducer: *mut NumberBuiltinsReducer_5626,
        likelyness: LabelBase_0_Object_Likelyness,
        l: SourceLocation,
    ) {
        LabelBase_0_Object::ctor(
            this as *mut LabelBase_0_Object,
            Assembler_e670::NewBlock(NumberBuiltinsReducer_5626::Asm(reducer)),
            likelyness,
            l,
        );
    }
}

impl Label_String_ {
    #[inline]
    pub unsafe fn ctor_f7e2(
        this: *mut Self,
        reducer: *mut MachineLoweringReducer_43c5,
        likelyness: LabelBase_0_String__Likelyness,
        l: SourceLocation,
    ) {
        LabelBase_0_String_::ctor(
            this as *mut LabelBase_0_String_,
            Assembler_e670::NewBlock(MachineLoweringReducer_43c5::Asm(reducer)),
            likelyness,
            l,
        );
    }
}

impl Label_Union_HeapNumber_Undefined {
    #[inline]
    pub unsafe fn ctor_919b(
        this: *mut Self,
        reducer: *mut MachineLoweringReducer_43c5,
        likelyness: LabelBase_0_Union_HeapNumber_Undefined_Likelyness,
        l: SourceLocation,
    ) {
        LabelBase_0_Union_HeapNumber_Undefined::ctor(
            this as *mut LabelBase_0_Union_HeapNumber_Undefined,
            Assembler_e670::NewBlock(MachineLoweringReducer_43c5::Asm(reducer)),
            likelyness,
            l,
        );
    }
}

impl Label_Number {
    #[inline]
    pub unsafe fn ctor_3b26(
        this: *mut Self,
        reducer: *mut MachineLoweringReducer_43c5,
        likelyness: LabelBase_0_Number_Likelyness,
        l: SourceLocation,
    ) {
        LabelBase_0_Number::ctor(
            this as *mut LabelBase_0_Number,
            Assembler_e670::NewBlock(MachineLoweringReducer_43c5::Asm(reducer)),
            likelyness,
            l,
        );
    }
}

impl Label_Float64 {
    #[inline]
    pub unsafe fn ctor_12f1(
        this: *mut Self,
        reducer: *mut MachineLoweringReducer_43c5,
        likelyness: LabelBase_0_Float64_Likelyness,
        l: SourceLocation,
    ) {
        LabelBase_0_Float64::ctor(
            this as *mut LabelBase_0_Float64,
            Assembler_e670::NewBlock(MachineLoweringReducer_43c5::Asm(reducer)),
            likelyness,
            l,
        );
    }
}

impl Label_Word32 {
    #[inline]
    pub unsafe fn ctor_db54(
        this: *mut Self,
        reducer: *mut NumberBuiltinsReducer_5626,
        likelyness: LabelBase_0_Word32_Likelyness,
        l: SourceLocation,
    ) {
        LabelBase_0_Word32::ctor(
            this as *mut LabelBase_0_Word32,
            Assembler_e670::NewBlock(NumberBuiltinsReducer_5626::Asm(reducer)),
            likelyness,
            l,
        );
    }

    #[inline]
    pub unsafe fn ctor_c7e7(
        this: *mut Self,
        reducer: *mut MachineLoweringReducer_43c5,
        likelyness: LabelBase_0_Word32_Likelyness,
        l: SourceLocation,
    ) {
        LabelBase_0_Word32::ctor(
            this as *mut LabelBase_0_Word32,
            Assembler_e670::NewBlock(MachineLoweringReducer_43c5::Asm(reducer)),
            likelyness,
            l,
        );
    }
}

impl LoopLabel {
    #[inline]
    pub unsafe fn ctor_f3b8(this: *mut Self, reducer: *mut AssemblerOpInterface_4a7d, def_location: SourceLocation) {
        LabelBase_1::ctor_Block_ptr(
            this as *mut LabelBase_1,
            Assembler_e670::NewBlock(AssemblerOpInterface_4a7d::Asm(reducer)),
            LabelBase_1::kUnknown,
            def_location,
        );
        LabelBase_1_BlockData::ctor_Block_ptr(
            &raw mut (*this).loop_header_data_,
            Assembler_e670::NewLoopHeader(AssemblerOpInterface_4a7d::Asm(reducer)),
            LabelBase_1::kUnknown,
            def_location,
        );
        (*this).pending_loop_phis_ = optional_tuple::new();
    }

    #[inline]
    pub unsafe fn Goto_5ed7(this: *mut Self, assembler: *mut Assembler_e670, values: *const tuple) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        if !Block::IsBound((*this).loop_header_data_.block) {
            let current_block = Assembler_e670::current_block(assembler);
            AssemblerOpInterface_4a7d::Goto(
                &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                (*this).loop_header_data_.block,
            );
            LabelBase_1::RecordValues(current_block, &raw mut (*this).loop_header_data_, *values);
        } else {
            // We have a jump back to the loop header and wire it to the single
            // backedge block.
            LabelBase_1::Goto_e844(this as *mut LabelBase_1, assembler, values);
        }
    }

    #[inline]
    pub unsafe fn BindLoop_622d(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        bind_location: SourceLocation,
    ) -> tuple_bool {
        if !Assembler_e670::Bind(assembler, (*this).loop_header_data_.block, bind_location) {
            return tuple_cat_tuple_bool_tuple(&mut tuple_bool::new_bool_0(false), rt::zeroed!(tuple));
        }
        let mut pending_loop_phis = Self::MaterializeLoopPhis_83c0(assembler, &raw mut (*this).loop_header_data_);
        optional_tuple::op_assign_tuple_ref_0(&raw mut (*this).pending_loop_phis_, &raw mut pending_loop_phis);
        tuple_cat_tuple_bool_tuple_ref(&mut tuple_bool::new_bool_0(true), pending_loop_phis)
    }

    #[inline]
    pub unsafe fn EndLoop_0aa3(this: *mut Self, assembler: *mut Assembler_e670) {
        // First, we need to bind the backedge block.
        let mut bind_result =
            LabelBase_1::Bind_72a0(this as *mut LabelBase_1, assembler, SourceLocation::CurrentIfDebug());
        // `Bind` returns a tuple with a `bool` as first entry that indicates
        // whether the block was bound. The rest of the tuple contains the phi
        // values. Check if this block was bound (aka is reachable).
        if *get_0_bool(&raw mut bind_result) {
            // Now we build a jump from this block to the loop header.
            // Remove the "bound"-flag from the beginning of the tuple.
            let values = tuple_drop_1_tuple_bool_ref(&raw mut bind_result);
            AssemblerOpInterface_4a7d::Goto(
                &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                (*this).loop_header_data_.block,
            );
            // Finalize Phis in the loop header.
        }
        Assembler_e670::FinalizeLoop(assembler, (*this).loop_header_data_.block);
    }

    #[inline]
    pub unsafe fn MaterializeLoopPhis_83c0(assembler: *mut Assembler_e670, data: *mut LabelBase_1_BlockData) -> tuple {
        Self::MaterializeLoopPhisImpl_42ce(assembler, data, rt::zeroed!(integer_sequence_usize))
    }

    #[inline]
    pub unsafe fn MaterializeLoopPhisImpl_42ce(
        assembler: *mut Assembler_e670,
        data: *mut LabelBase_1_BlockData,
        p3: integer_sequence_usize,
    ) -> tuple {
        let predecessor_count = Block::PredecessorCount((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        rt::zeroed!(tuple)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Var_HeapObject_29b9 {
    pub base: Variable,
    pub assembler_: *mut Assembler_e670,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Var_Object_48d6 {
    pub base: Variable,
    pub assembler_: *mut Assembler_e670,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Var_Smi_be9d {
    pub base: Variable,
    pub assembler_: *mut Assembler_e670,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Var_Word64_4820 {
    pub base: Variable,
    pub assembler_: *mut Assembler_e670,
}

impl Var_HeapObject_29b9 {
    #[inline]
    pub unsafe fn new_72b9(reducer: *mut BuiltinsReducer_3ab1) -> Self { Self::new(BuiltinsReducer_3ab1::Asm(reducer)) }
}

impl Var_Object_48d6 {
    #[inline]
    pub unsafe fn new_c550(reducer: *mut BytecodeHandlerReducer_57de) -> Self {
        Self::new(BytecodeHandlerReducer_57de::Asm(reducer))
    }
}

impl Var_Smi_be9d {
    #[inline]
    pub unsafe fn new_843e(reducer: *mut FeedbackCollectorReducer_35d3) -> Self {
        Self::new(FeedbackCollectorReducer_35d3::Asm(reducer))
    }
}

impl Var_Word64_4820 {
    #[inline]
    pub unsafe fn new_d7c2(reducer: *mut BytecodeHandlerReducer_57de) -> Self {
        Self::new(BytecodeHandlerReducer_57de::Asm(reducer))
    }
}

impl Var_HeapObject_29b9 {
    #[inline]
    pub unsafe fn ctor_5951(this: *mut Self, reducer: *mut BuiltinsReducer_3ab1, initial_value: V_HeapObject) {
        *this = Self::new_72b9(reducer);
        VariableReducer_9797::SetVariable(
            &raw mut (*(*this).assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base,
            (*this).base,
            AssemblerOpInterface_4a7d::resolve_HeapObject(
                &raw mut (*(*this).assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                initial_value,
            )
            .base,
        );
    }

    #[inline]
    pub unsafe fn new(assembler: *mut Assembler_e670) -> Self {
        Self {
            base: VariableReducer_9797::NewVariable(
                &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base,
                (*V_HeapObject_rep_.p()).base,
            ),
            assembler_: assembler,
        }
    }
}

impl Var_Object_48d6 {
    #[inline]
    pub unsafe fn new(assembler: *mut Assembler_e670) -> Self {
        Self {
            base: VariableReducer_9797::NewVariable(
                &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base,
                (*V_Object_rep_.p()).base,
            ),
            assembler_: assembler,
        }
    }
}

impl Var_Smi_be9d {
    #[inline]
    pub unsafe fn new(assembler: *mut Assembler_e670) -> Self {
        Self {
            base: VariableReducer_9797::NewVariable(
                &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base,
                (*V_Smi_rep_.p()).base,
            ),
            assembler_: assembler,
        }
    }
}

impl Var_Word64_4820 {
    #[inline]
    pub unsafe fn new(assembler: *mut Assembler_e670) -> Self {
        Self {
            base: VariableReducer_9797::NewVariable(
                &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base,
                (*V_Word64_rep_.p()).base.base,
            ),
            assembler_: assembler,
        }
    }
}

impl Var_HeapObject_29b9 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, new_value: V_HeapObject) {
        VariableReducer_9797::SetVariable(
            &raw mut (*(*this).assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base,
            (*this).base,
            AssemblerOpInterface_4a7d::resolve_HeapObject(
                &raw mut (*(*this).assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                new_value,
            )
            .base,
        );
    }
}

impl Var_Object_48d6 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, new_value: V_Object) {
        VariableReducer_9797::SetVariable(
            &raw mut (*(*this).assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base,
            (*this).base,
            AssemblerOpInterface_4a7d::resolve_Object(
                &raw mut (*(*this).assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                new_value,
            )
            .base,
        );
    }
}

impl Var_Smi_be9d {
    #[inline]
    pub unsafe fn Set(this: *mut Self, new_value: ConstOrV_Smi_Tagged_Smi) {
        VariableReducer_9797::SetVariable(
            &raw mut (*(*this).assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base,
            (*this).base,
            AssemblerOpInterface_4a7d::resolve_ConstOrV_Smi_Tagged_Smi_ref(
                &raw mut (*(*this).assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                &raw const new_value,
            )
            .base,
        );
    }
}

impl Var_Word64_4820 {
    #[inline]
    pub unsafe fn Set(this: *mut Self, new_value: ConstOrV_Word64_usize) {
        VariableReducer_9797::SetVariable(
            &raw mut (*(*this).assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base,
            (*this).base,
            AssemblerOpInterface_4a7d::resolve_ConstOrV_Word64_usize_ref(
                &raw mut (*(*this).assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                &raw const new_value,
            )
            .base,
        );
    }
}

impl Var_HeapObject_29b9 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> V_HeapObject {
        V_HeapObject::new_OpIndex(VariableReducer_9797::GetVariable(
            &raw mut (*(*this).assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base,
            (*this).base,
        ))
    }
}

impl Var_Object_48d6 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> V_Object {
        V_Object::new_OpIndex(VariableReducer_9797::GetVariable(
            &raw mut (*(*this).assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base,
            (*this).base,
        ))
    }
}

impl Var_Smi_be9d {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> V_Smi {
        V_Smi::new_OpIndex(VariableReducer_9797::GetVariable(
            &raw mut (*(*this).assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base,
            (*this).base,
        ))
    }
}

impl Var_Word64_4820 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> V_Word64 {
        V_Word64::new_OpIndex(VariableReducer_9797::GetVariable(
            &raw mut (*(*this).assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base,
            (*this).base,
        ))
    }
}

impl Var_HeapObject_29b9 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, new_value: V_HeapObject) { Self::Set(this, new_value); }
}

impl Var_Object_48d6 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, new_value: V_Object) { Self::Set(this, new_value); }
}

impl Var_Smi_be9d {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, new_value: ConstOrV_Smi_Tagged_Smi) { Self::Set(this, new_value); }
}

impl Var_Word64_4820 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, new_value: ConstOrV_Word64_usize) { Self::Set(this, new_value); }
}

impl Var_HeapObject_29b9 {
    #[inline]
    pub unsafe fn to_V_Object_Object(this: *const Self) -> V_Object { V_Object::new_HeapObject(Self::Get(this)) }
}

impl Var_Object_48d6 {
    #[inline]
    pub unsafe fn to_V_Object_Object(this: *const Self) -> V_Object { Self::Get(this) }
}

impl Var_Smi_be9d {
    #[inline]
    pub unsafe fn to_V_Smi_Smi(this: *const Self) -> V_Smi { Self::Get(this) }
}

impl Var_Word64_4820 {
    #[inline]
    pub unsafe fn to_V_Word64_Word64(this: *const Self) -> V_Word64 { Self::Get(this) }
}

impl Var_HeapObject_29b9 {
    #[inline]
    pub unsafe fn to_OpIndex(this: *const Self) -> OpIndex { Self::Get(this).base }
}

impl Var_Object_48d6 {
    #[inline]
    pub unsafe fn to_OpIndex(this: *const Self) -> OpIndex { Self::Get(this).base }
}

impl Var_Word64_4820 {
    #[inline]
    pub unsafe fn to_OptionalOpIndex(this: *const Self) -> OptionalOpIndex {
        OptionalOpIndex::new_OpIndex(Self::Get(this).base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedVar_HeapObject_8cb4 {
    pub base: Var_HeapObject_29b9,
}

impl rt::Destroy for ScopedVar_HeapObject_8cb4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedVar_HeapObject_8cb4) { ScopedVar_HeapObject_8cb4::dtor(this) }
}

impl ScopedVar_HeapObject_8cb4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut BuiltinsReducer_3ab1, p2: V_HeapObject) {
        Var_HeapObject_29b9::ctor_5951(this as *mut Var_HeapObject_29b9, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Explicitly mark the variable as invalid to avoid the creation of
        // unnecessary loop phis.
        VariableReducer_9797::SetVariable(
            &raw mut (*(*this).base.assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base,
            (*this).base.base,
            OpIndex::Invalid(),
        );
    }
}

// EmitProjectionReducer ensures that projections are always emitted right after
// their input operation. To do so, when an operation with multiple outputs is
// emitted, it always emit its projections, and returns a Tuple of the
// projections.
// It should "towards" the bottom of the stack (so that calling Next::ReduceXXX
// just emits XXX without emitting any operation afterwards, and so that
// Next::ReduceXXX does indeed emit XXX rather than lower/optimize it to some
// other subgraph), but it should be before GlobalValueNumbering, so that
// operations with multiple outputs can still be GVNed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmitProjectionReducer_5904 {
    pub base: UniformReducerAdapter_7556,
}

impl EmitProjectionReducer_5904 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { UniformReducerAdapter_7556::ctor(this as *mut UniformReducerAdapter_7556); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UniformReducerAdapter_7556::dtor(this as *mut UniformReducerAdapter_7556); }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_e670 { (this as *mut u8).sub(32) as *mut Assembler_e670 }

    #[inline]
    pub unsafe fn ReduceCatchBlockBegin(this: *mut Self) -> V_Object {
        // CatchBlockBegin have a single output, so they never have projections,
        // but additionally split-edge can transform CatchBlockBeginOp into PhiOp,
        // which means that there is no guarantee here that Next::CatchBlockBegin is
        // indeed a CatchBlockBegin (which means that the .Cast<> of the generic
        // ReduceOperation could fail on CatchBlockBegin).
        ReducerBase_d13f::ReduceCatchBlockBegin(this as *mut ReducerBase_d13f)
    }

    #[inline]
    pub unsafe fn ReduceOperation_184_d4ef(
        this: *mut Self,
        args: V_Word64,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceAllocateContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_Word64_5805(args, args_2, args_3);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_AllocateOp(this, Operation::Cast_AllocateOp_const(op), V_Any::new_OpIndex(new_idx))
            .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_5_f119(
        this: *mut Self,
        args: V_Word32,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceBranchContinuation::new(this as *mut AssemblerOpInterface_4a7d)
            .Reduce_V_Word32_e88b(args, args_2, args_3, args_4)
            .base;
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_BranchOp(this, Operation::Cast_BranchOp_const(op), V_Any::new_OpIndex(new_idx)).base
    }

    #[inline]
    pub unsafe fn ReduceOperation_102_cda1(
        this: *mut Self,
        args: V_CallTarget,
        args_2: OptionalV_LazyFrameState,
        args_3: Vector_const_OpIndex,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceCallContinuation::new(this as *mut AssemblerOpInterface_4a7d)
            .Reduce_V_CallTarget_2a11(args, args_2, args_3, args_4, args_5)
            .base;
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        // Operations that can throw are lowered to an Op+DidntThrow, and what we
        // get from Next::Reduce is the DidntThrow.
        Self::WrapInTupleIfNeeded_DidntThrowOp(
            this,
            Operation::Cast_DidntThrowOp_const(op),
            V_Any::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_76_4413(
        this: *mut Self,
        args: V_Float64,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: FloatRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceChangeContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_Float64_Kind_7281(args, args_2, args_3, args_4, args_5);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ChangeOp(this, Operation::Cast_ChangeOp_const(op), V_Any::new_OpIndex(new_idx)).base
    }

    #[inline]
    pub unsafe fn ReduceOperation_76_f5dd(
        this: *mut Self,
        args: V_Word32,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: FloatRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceChangeContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_Word32_Kind_36b0(args, args_2, args_3, args_4, args_5);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ChangeOp(this, Operation::Cast_ChangeOp_const(op), V_Any::new_OpIndex(new_idx)).base
    }

    #[inline]
    pub unsafe fn ReduceOperation_76_ffab(
        this: *mut Self,
        args: V_Word32,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceChangeContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_Word32_Kind_d376(args, args_2, args_3, args_4, args_5);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ChangeOp(this, Operation::Cast_ChangeOp_const(op), V_Any::new_OpIndex(new_idx)).base
    }

    #[inline]
    pub unsafe fn ReduceOperation_76_1520(
        this: *mut Self,
        args: V_Word64,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: FloatRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceChangeContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_Word64_Kind_b193(args, args_2, args_3, args_4, args_5);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ChangeOp(this, Operation::Cast_ChangeOp_const(op), V_Any::new_OpIndex(new_idx)).base
    }

    #[inline]
    pub unsafe fn ReduceOperation_76_33c6(
        this: *mut Self,
        args: V_Word64,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceChangeContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_Word64_Kind_7465(args, args_2, args_3, args_4, args_5);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ChangeOp(this, Operation::Cast_ChangeOp_const(op), V_Any::new_OpIndex(new_idx)).base
    }

    #[inline]
    pub unsafe fn ReduceOperation_112_ac63(this: *mut Self, args: *const i8) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceCommentContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_const_i8_ptr(args);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_CommentOp(this, Operation::Cast_CommentOp_const(op), V_Any::new_OpIndex(new_idx)).base
    }

    #[inline]
    pub unsafe fn ReduceOperation_75_d069(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOp_Kind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceComparisonContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_OpIndex_OpIndex_19f2(args, args_2, args_3, args_4);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ComparisonOp(
            this,
            Operation::Cast_ComparisonOp_const(op),
            V_Any::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_75_fec9(
        this: *mut Self,
        args: V_Float32,
        args_2: V_Float32,
        args_3: ComparisonOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceComparisonContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_Float32_cb69(args, args_2, args_3, args_4);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ComparisonOp(
            this,
            Operation::Cast_ComparisonOp_const(op),
            V_Any::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_75_fc49(
        this: *mut Self,
        args: V_Float64,
        args_2: V_Float64,
        args_3: ComparisonOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceComparisonContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_Float64_b2d1(args, args_2, args_3, args_4);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ComparisonOp(
            this,
            Operation::Cast_ComparisonOp_const(op),
            V_Any::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_75_6b45(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: ComparisonOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceComparisonContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_Word32_1893(args, args_2, args_3, args_4);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ComparisonOp(
            this,
            Operation::Cast_ComparisonOp_const(op),
            V_Any::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_75_53ab(
        this: *mut Self,
        args: V_Word64,
        args_2: V_Word64,
        args_3: ComparisonOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceComparisonContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_Word64_4e8a(args, args_2, args_3, args_4);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ComparisonOp(
            this,
            Operation::Cast_ComparisonOp_const(op),
            V_Any::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_c21e(this: *mut Self, args: ConstantOp_Kind, args_2: usize) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceConstantContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_Kind_usize(args, args_2);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ConstantOp(this, Operation::Cast_ConstantOp_const(op), V_Any::new_OpIndex(new_idx))
            .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_42e9(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ExternalReference,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceConstantContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_Kind_ExternalReference(args, args_2);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ConstantOp(this, Operation::Cast_ConstantOp_const(op), V_Any::new_OpIndex(new_idx))
            .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_7a2d(this: *mut Self, args: ConstantOp_Kind, args_2: Float32) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceConstantContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_Kind_Float32(args, args_2);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ConstantOp(this, Operation::Cast_ConstantOp_const(op), V_Any::new_OpIndex(new_idx))
            .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_8715(this: *mut Self, args: ConstantOp_Kind, args_2: Float64) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceConstantContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_Kind_Float64(args, args_2);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ConstantOp(this, Operation::Cast_ConstantOp_const(op), V_Any::new_OpIndex(new_idx))
            .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_6d67(this: *mut Self, args: ConstantOp_Kind, args_2: Tagged_Smi) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceConstantContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_Kind_Tagged_Smi(args, args_2);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ConstantOp(this, Operation::Cast_ConstantOp_const(op), V_Any::new_OpIndex(new_idx))
            .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_67c1(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ConstantOp_Storage,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceConstantContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_Kind_Storage(args, args_2);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ConstantOp(this, Operation::Cast_ConstantOp_const(op), V_Any::new_OpIndex(new_idx))
            .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_65_720b(
        this: *mut Self,
        args: V_Float32,
        args_2: V_Float32,
        args_3: FloatBinopOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceFloatBinopContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_Float32_f037(args, args_2, args_3, args_4);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_FloatBinopOp(
            this,
            Operation::Cast_FloatBinopOp_const(op),
            V_Any::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_65_5ca3(
        this: *mut Self,
        args: V_Float64,
        args_2: V_Float64,
        args_3: FloatBinopOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceFloatBinopContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_Float64_077e(args, args_2, args_3, args_4);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_FloatBinopOp(
            this,
            Operation::Cast_FloatBinopOp_const(op),
            V_Any::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_73_ba3c(
        this: *mut Self,
        args: V_Float,
        args_2: FloatUnaryOp_Kind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceFloatUnaryContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_Float_Kind_FloatRepresentation(args, args_2, args_3);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_FloatUnaryOp(
            this,
            Operation::Cast_FloatUnaryOp_const(op),
            V_Any::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_92_0bde(this: *mut Self, args: FrameConstantOp_Kind) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceFrameConstantContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_Kind(args);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_FrameConstantOp(
            this,
            Operation::Cast_FrameConstantOp_const(op),
            V_Any::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_101_3f56(
        this: *mut Self,
        args: Vector_const_OpIndex,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceFrameStateContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_7506(args, args_2, args_3);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_FrameStateOp(
            this,
            Operation::Cast_FrameStateOp_const(op),
            V_Any::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_1_c90d(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceGotoContinuation::new(this as *mut AssemblerOpInterface_4a7d)
            .Reduce_Block_ptr_bool(args, args_2)
            .base;
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_GotoOp(this, Operation::Cast_GotoOp_const(op), V_Any::new_OpIndex(new_idx)).base
    }

    #[inline]
    pub unsafe fn ReduceOperation_84_e577(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOp_Kind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceLoadContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_OpIndex_2039(args, args_2, args_3, args_4, args_5, args_6, args_7);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_LoadOp(this, Operation::Cast_LoadOp_const(op), V_Any::new_OpIndex(new_idx)).base
    }

    #[inline]
    pub unsafe fn ReduceOperation_187_437a(this: *mut Self, args: V_Word32, args_2: ExternalPointerTag) -> OpIndex {
        let new_idx: OpIndex = UniformReducerAdapter_7556_ReduceLoadExternalPointerContinuation::new(
            this as *mut AssemblerOpInterface_4a7d,
        )
        .Reduce_V_Word32_ExternalPointerTag(args, args_2);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_LoadExternalPointerOp(
            this,
            Operation::Cast_LoadExternalPointerOp_const(op),
            V_Any::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_83_ed7c(this: *mut Self) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceLoadRootRegisterContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce();
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_LoadRootRegisterOp(
            this,
            Operation::Cast_LoadRootRegisterOp_const(op),
            V_Any::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_105_c879(this: *mut Self, args: Vector_const_V_Any) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceMakeTupleContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_Vector_const_V_Any(args);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_MakeTupleOp(this, Operation::Cast_MakeTupleOp_const(op), V_Any::new_OpIndex(new_idx))
            .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_70_47e8(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: OverflowCheckedBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex = UniformReducerAdapter_7556_ReduceOverflowCheckedBinopContinuation::new(
            this as *mut AssemblerOpInterface_4a7d,
        )
        .Reduce_V_Word32_57d9(args, args_2, args_3, args_4);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_OverflowCheckedBinopOp(
            this,
            Operation::Cast_OverflowCheckedBinopOp_const(op),
            V_Any::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_88_dda3(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceParameterContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_i32_6357(args, args_2, args_3);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ParameterOp(this, Operation::Cast_ParameterOp_const(op), V_Any::new_OpIndex(new_idx))
            .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_81_788a(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReducePendingLoopPhiContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_OpIndex_RegisterRepresentation(args, args_2);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_PendingLoopPhiOp(
            this,
            Operation::Cast_PendingLoopPhiOp_const(op),
            V_Any::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_100_76ff(
        this: *mut Self,
        args: Vector_const_OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReducePhiContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_dcb1(args, args_2);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_PhiOp(this, Operation::Cast_PhiOp_const(op), V_Any::new_OpIndex(new_idx)).base
    }

    #[inline]
    pub unsafe fn ReduceOperation_106_0eff(
        this: *mut Self,
        args: V_Any,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceProjectionContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_Any_u16_RegisterRepresentation(args, args_2, args_3);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ProjectionOp(
            this,
            Operation::Cast_ProjectionOp_const(op),
            V_Any::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_18_7bf7(this: *mut Self, args: V_FixedArray, args_2: ModuleTypeIndex) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceRttCanonContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_FixedArray_ModuleTypeIndex(args, args_2);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_RttCanonOp(this, Operation::Cast_RttCanonOp_const(op), V_Any::new_OpIndex(new_idx))
            .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_74_8334(
        this: *mut Self,
        args: V_Word,
        args_2: V_Word32,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceShiftContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_Word_V_Word32_34c9(args, args_2, args_3, args_4);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ShiftOp(this, Operation::Cast_ShiftOp_const(op), V_Any::new_OpIndex(new_idx)).base
    }

    #[inline]
    pub unsafe fn ReduceOperation_74_f4ba(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceShiftContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_Word32_76e1(args, args_2, args_3, args_4);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ShiftOp(this, Operation::Cast_ShiftOp_const(op), V_Any::new_OpIndex(new_idx)).base
    }

    #[inline]
    pub unsafe fn ReduceOperation_74_1ef4(
        this: *mut Self,
        args: V_Word64,
        args_2: V_Word32,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceShiftContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_Word64_f1f2(args, args_2, args_3, args_4);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_ShiftOp(this, Operation::Cast_ShiftOp_const(op), V_Any::new_OpIndex(new_idx)).base
    }

    #[inline]
    pub unsafe fn ReduceOperation_86_2e8c(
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
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceStoreContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_OpIndex_cd51(
                    args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
                );
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_StoreOp(this, Operation::Cast_StoreOp_const(op), V_Any::new_OpIndex(new_idx)).base
    }

    #[inline]
    pub unsafe fn ReduceOperation_79_d575(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOp_Kind,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceTaggedBitcastContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_OpIndex_19cd(args, args_2, args_3, args_4);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_TaggedBitcastOp(
            this,
            Operation::Cast_TaggedBitcastOp_const(op),
            V_Any::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_2_583a(
        this: *mut Self,
        args: V_CallTarget,
        args_2: Vector_const_OpIndex,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceTailCallContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_CallTarget_8dbf(args, args_2, args_3);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_TailCallOp(this, Operation::Cast_TailCallOp(op), V_Any::new_OpIndex(new_idx)).base
    }

    #[inline]
    pub unsafe fn ReduceOperation_3_ReduceUnreachableContinuation(this: *mut Self) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceUnreachableContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce();
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_UnreachableOp(this, Operation::Cast_UnreachableOp(op), V_Any::new_OpIndex(new_idx))
            .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_64_77bf(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceWordBinopContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_Word32_d345(args, args_2, args_3, args_4);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_WordBinopOp(this, Operation::Cast_WordBinopOp_const(op), V_Any::new_OpIndex(new_idx))
            .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_64_f406(
        this: *mut Self,
        args: V_Word64,
        args_2: V_Word64,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let new_idx: OpIndex =
            UniformReducerAdapter_7556_ReduceWordBinopContinuation::new(this as *mut AssemblerOpInterface_4a7d)
                .Reduce_V_Word64_bde2(args, args_2, args_3, args_4);
        let op: *const Operation = Graph::Get(Assembler_e670::output_graph(Self::Asm(this)), new_idx);
        Self::WrapInTupleIfNeeded_WordBinopOp(this, Operation::Cast_WordBinopOp_const(op), V_Any::new_OpIndex(new_idx))
            .base
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_AllocateOp(this: *mut Self, op: *const AllocateOp, idx: V_Any) -> V_Any {
        if AllocateOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = AllocateOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_BranchOp(this: *mut Self, op: *const BranchOp, idx: V_Any) -> V_Any {
        if BranchOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = BranchOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_ChangeOp(this: *mut Self, op: *const ChangeOp, idx: V_Any) -> V_Any {
        if ChangeOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = ChangeOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_CommentOp(this: *mut Self, op: *const CommentOp, idx: V_Any) -> V_Any {
        if CommentOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = CommentOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_ComparisonOp(this: *mut Self, op: *const ComparisonOp, idx: V_Any) -> V_Any {
        if ComparisonOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = ComparisonOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_ConstantOp(this: *mut Self, op: *const ConstantOp, idx: V_Any) -> V_Any {
        if ConstantOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = ConstantOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_DidntThrowOp(this: *mut Self, op: *const DidntThrowOp, idx: V_Any) -> V_Any {
        if DidntThrowOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = DidntThrowOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_FloatBinopOp(this: *mut Self, op: *const FloatBinopOp, idx: V_Any) -> V_Any {
        if FloatBinopOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = FloatBinopOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_FloatUnaryOp(this: *mut Self, op: *const FloatUnaryOp, idx: V_Any) -> V_Any {
        if FloatUnaryOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = FloatUnaryOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_FrameConstantOp(
        this: *mut Self,
        op: *const FrameConstantOp,
        idx: V_Any,
    ) -> V_Any {
        if FrameConstantOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = FrameConstantOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_FrameStateOp(this: *mut Self, op: *const FrameStateOp, idx: V_Any) -> V_Any {
        if FrameStateOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = FrameStateOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_GotoOp(this: *mut Self, op: *const GotoOp, idx: V_Any) -> V_Any {
        if GotoOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = GotoOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_LoadExternalPointerOp(
        this: *mut Self,
        op: *const LoadExternalPointerOp,
        idx: V_Any,
    ) -> V_Any {
        if LoadExternalPointerOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = LoadExternalPointerOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_LoadOp(this: *mut Self, op: *const LoadOp, idx: V_Any) -> V_Any {
        if LoadOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = LoadOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_LoadRootRegisterOp(
        this: *mut Self,
        op: *const LoadRootRegisterOp,
        idx: V_Any,
    ) -> V_Any {
        if LoadRootRegisterOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = LoadRootRegisterOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_MakeTupleOp(this: *mut Self, op: *const MakeTupleOp, idx: V_Any) -> V_Any {
        if MakeTupleOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = MakeTupleOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_OverflowCheckedBinopOp(
        this: *mut Self,
        op: *const OverflowCheckedBinopOp,
        idx: V_Any,
    ) -> V_Any {
        if OverflowCheckedBinopOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = OverflowCheckedBinopOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_ParameterOp(this: *mut Self, op: *const ParameterOp, idx: V_Any) -> V_Any {
        if ParameterOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = ParameterOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_PendingLoopPhiOp(
        this: *mut Self,
        op: *const PendingLoopPhiOp,
        idx: V_Any,
    ) -> V_Any {
        if PendingLoopPhiOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = PendingLoopPhiOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_PhiOp(this: *mut Self, op: *const PhiOp, idx: V_Any) -> V_Any {
        if PhiOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = PhiOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_ProjectionOp(this: *mut Self, op: *const ProjectionOp, idx: V_Any) -> V_Any {
        if ProjectionOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = ProjectionOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_RttCanonOp(this: *mut Self, op: *const RttCanonOp, idx: V_Any) -> V_Any {
        if RttCanonOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = RttCanonOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_ShiftOp(this: *mut Self, op: *const ShiftOp, idx: V_Any) -> V_Any {
        if ShiftOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = ShiftOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_StoreOp(this: *mut Self, op: *const StoreOp, idx: V_Any) -> V_Any {
        if StoreOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = StoreOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_TaggedBitcastOp(
        this: *mut Self,
        op: *const TaggedBitcastOp,
        idx: V_Any,
    ) -> V_Any {
        if TaggedBitcastOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = TaggedBitcastOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_TailCallOp(this: *mut Self, op: *const TailCallOp, idx: V_Any) -> V_Any {
        if TailCallOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = TailCallOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_UnreachableOp(this: *mut Self, op: *const UnreachableOp, idx: V_Any) -> V_Any {
        if UnreachableOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = UnreachableOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }

    #[inline]
    pub unsafe fn WrapInTupleIfNeeded_WordBinopOp(this: *mut Self, op: *const WordBinopOp, idx: V_Any) -> V_Any {
        if WordBinopOp::outputs_rep(op).size() > 1 {
            rt::large!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor(projections);
            let _projections = rt::guard(projections);
            let reps = WordBinopOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::push_back(
                    projections,
                    AssemblerOpInterface_4a7d::Projection(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        idx,
                        i as u16,
                        *reps.op_index(i as usize),
                    ),
                );
            }
            return AssemblerOpInterface_4a7d::MakeTuple(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                VectorOf_SmallVector_V_Any_8_ref(projections).to_Vector_const_V_Any_V_Any(),
            );
        }
        idx
    }
}

// This reducer takes care of emitting Turboshaft operations. Ideally, the rest
// of the Assembler stack would be generic, and only TSReducerBase (and
// AssemblerOpInterface) would be Turboshaft-specific.
// TODO(dmercadier): this is currently not quite at the very bottom of the stack
// but actually before ReducerBase and ReducerBaseForwarder. This doesn't
// matter, because Emit should be unique on the reducer stack, but still, it
// would be nice to have the TSReducerBase at the very bottom of the stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphEmitter_b11c {
    pub _empty: u8,
}

impl GraphEmitter_b11c {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_e670 { (this as *mut u8).sub(32) as *mut Assembler_e670 }

    // By default, source positions are copied from the origin operation, but
    // reducers can override this method to provide custom source position
    // mapping.
    #[inline]
    pub unsafe fn GetSourcePositionFor(this: *mut Self, index: OpIndex) -> SourcePosition {
        let origin = *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            index,
        );
        if origin.valid() {
            *GrowingOpIndexSidetable_SourcePosition::op_index_const(
                Graph::source_positions_const(Assembler_e670::input_graph(Self::Asm(this))),
                origin,
            )
        } else {
            SourcePosition::Unknown()
        }
    }

    #[inline]
    pub unsafe fn Emit_AllocateOp_ffe1(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut AllocateOp =
            Graph::Add_AllocateOp_6230(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_AllocateOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_BranchOp_de02(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut BranchOp =
            Graph::Add_BranchOp_2bdb(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_BranchOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_CallOp_2001(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV_LazyFrameState,
        args_3: ShadowyOpIndexVectorWrapper,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut CallOp =
            Graph::Add_CallOp_4e46(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4, args_5);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_CallOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_CatchBlockBeginOp(this: *mut Self) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut CatchBlockBeginOp = Graph::Add_CatchBlockBeginOp(Assembler_e670::output_graph(Self::Asm(this)));
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_CatchBlockBeginOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_ChangeOp_dd43(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: FloatRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut ChangeOp = Graph::Add_ChangeOp_5301(
            Assembler_e670::output_graph(Self::Asm(this)),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_ChangeOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_ChangeOp_798a(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: FloatRepresentation,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut ChangeOp = Graph::Add_ChangeOp_b974(
            Assembler_e670::output_graph(Self::Asm(this)),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_ChangeOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_ChangeOp_7221(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut ChangeOp = Graph::Add_ChangeOp_01d1(
            Assembler_e670::output_graph(Self::Asm(this)),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_ChangeOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_CheckExceptionOp_ef81(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: Vector_EffectHandler,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut CheckExceptionOp = Graph::Add_CheckExceptionOp_07ee(
            Assembler_e670::output_graph(Self::Asm(this)),
            args,
            args_2,
            args_3,
            args_4,
        );
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_CheckExceptionOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_CommentOp_const_i8_ptr(this: *mut Self, args: *const i8) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut CommentOp = Graph::Add_CommentOp_const_i8_ptr(Assembler_e670::output_graph(Self::Asm(this)), args);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_CommentOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_ComparisonOp_017c(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ComparisonOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut ComparisonOp =
            Graph::Add_ComparisonOp_afec(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_ComparisonOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_ComparisonOp_e8c3(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ComparisonOp_Kind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut ComparisonOp =
            Graph::Add_ComparisonOp_6c8a(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_ComparisonOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_ComparisonOp_f8fc(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ComparisonOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut ComparisonOp =
            Graph::Add_ComparisonOp_ff6e(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_ComparisonOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_ConstantOp_Kind_usize(this: *mut Self, args: ConstantOp_Kind, args_2: usize) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut ConstantOp =
            Graph::Add_ConstantOp_Kind_usize(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_ConstantOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_ConstantOp_Kind_f91a(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ExternalReference,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut ConstantOp =
            Graph::Add_ConstantOp_Kind_b73d(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_ConstantOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_ConstantOp_Kind_Float32(this: *mut Self, args: ConstantOp_Kind, args_2: Float32) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut ConstantOp =
            Graph::Add_ConstantOp_Kind_Float32(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_ConstantOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_ConstantOp_Kind_Float64(this: *mut Self, args: ConstantOp_Kind, args_2: Float64) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut ConstantOp =
            Graph::Add_ConstantOp_Kind_Float64(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_ConstantOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_ConstantOp_Kind_Tagged_Smi(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Tagged_Smi,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut ConstantOp =
            Graph::Add_ConstantOp_Kind_Tagged_Smi(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_ConstantOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_ConstantOp_Kind_Storage(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ConstantOp_Storage,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut ConstantOp =
            Graph::Add_ConstantOp_Kind_Storage(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_ConstantOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_DidntThrowOp_5459(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: bool,
        args_3: *const Vector_const_RegisterRepresentation,
        args_4: OpEffects,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut DidntThrowOp =
            Graph::Add_DidntThrowOp_b9b1(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_DidntThrowOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_FloatBinopOp_d583(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: FloatBinopOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut FloatBinopOp =
            Graph::Add_FloatBinopOp_e595(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_FloatBinopOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_FloatUnaryOp_b339(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: FloatUnaryOp_Kind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut FloatUnaryOp =
            Graph::Add_FloatUnaryOp_2f8a(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_FloatUnaryOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_FrameConstantOp_Kind(this: *mut Self, args: FrameConstantOp_Kind) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut FrameConstantOp =
            Graph::Add_FrameConstantOp_Kind(Assembler_e670::output_graph(Self::Asm(this)), args);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_FrameConstantOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_FrameStateOp_27d2(
        this: *mut Self,
        args: ShadowyOpIndexVectorWrapper,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut FrameStateOp =
            Graph::Add_FrameStateOp_40c9(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_FrameStateOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_GotoOp_Block_ptr_bool(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut GotoOp =
            Graph::Add_GotoOp_Block_ptr_bool(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_GotoOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_ae0b(this: *mut Self, args: ShadowyOpIndex, args_2: ExternalPointerTag) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut LoadExternalPointerOp =
            Graph::Add_05a2(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_LoadExternalPointerOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_LoadOp_0e8a(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOp_Kind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut LoadOp = Graph::Add_LoadOp_4509(
            Assembler_e670::output_graph(Self::Asm(this)),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_LoadOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_LoadRootRegisterOp(this: *mut Self) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut LoadRootRegisterOp = Graph::Add_LoadRootRegisterOp(Assembler_e670::output_graph(Self::Asm(this)));
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_LoadRootRegisterOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_MakeTupleOp_9d3e(this: *mut Self, args: ShadowyOpIndexVectorWrapper) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut MakeTupleOp = Graph::Add_MakeTupleOp_0bb2(Assembler_e670::output_graph(Self::Asm(this)), args);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_MakeTupleOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_42b4(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OverflowCheckedBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut OverflowCheckedBinopOp =
            Graph::Add_3be6(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_OverflowCheckedBinopOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_ParameterOp_i32_1275(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut ParameterOp =
            Graph::Add_ParameterOp_i32_4e11(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_ParameterOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_PendingLoopPhiOp_354d(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut PendingLoopPhiOp =
            Graph::Add_PendingLoopPhiOp_6376(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_PendingLoopPhiOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_PhiOp_7e00(
        this: *mut Self,
        args: ShadowyOpIndexVectorWrapper,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut PhiOp = Graph::Add_PhiOp_bf7b(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_PhiOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_ProjectionOp_3671(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut ProjectionOp =
            Graph::Add_ProjectionOp_dff8(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_ProjectionOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_RttCanonOp_a3f1(this: *mut Self, args: ShadowyOpIndex, args_2: ModuleTypeIndex) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut RttCanonOp =
            Graph::Add_RttCanonOp_27af(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_RttCanonOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_ShiftOp_4fbf(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut ShiftOp =
            Graph::Add_ShiftOp_383d(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_ShiftOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_StoreOp_dcfb(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: ShadowyOpIndex,
        args_4: LoadOp_Kind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional_AtomicMemoryOrder,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut StoreOp = Graph::Add_StoreOp_8b5d(
            Assembler_e670::output_graph(Self::Asm(this)),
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
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_StoreOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_TaggedBitcastOp_1faa(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOp_Kind,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut TaggedBitcastOp = Graph::Add_TaggedBitcastOp_7361(
            Assembler_e670::output_graph(Self::Asm(this)),
            args,
            args_2,
            args_3,
            args_4,
        );
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_TaggedBitcastOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_TailCallOp_afa2(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndexVectorWrapper,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut TailCallOp =
            Graph::Add_TailCallOp_3127(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_TailCallOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_UnreachableOp(this: *mut Self) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut UnreachableOp = Graph::Add_UnreachableOp(Assembler_e670::output_graph(Self::Asm(this)));
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_UnreachableOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_WordBinopOp_0eaf(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        let op: *mut WordBinopOp =
            Graph::Add_WordBinopOp_8ab2(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4);
        *GrowingOpIndexSidetable_OpIndex::op_index(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable_SourcePosition_OpIndex::empty(Graph::source_positions_const(Assembler_e670::input_graph(
            Self::Asm(this),
        )) as *const GrowingSidetable_SourcePosition_OpIndex)
        {
            *GrowingOpIndexSidetable_SourcePosition::op_index(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::GetSourcePositionFor((Self::Asm(this) as *mut u8).add(32) as *mut Self, result);
        }
        if OperationT_WordBinopOp::IsBlockTerminator() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceAllocate_V_Word64_020c(
        this: *mut Self,
        args: V_Word64,
        mut args_2: AllocationType,
        mut args_3: AllocationAlignment,
    ) -> OpIndex {
        Self::Emit_AllocateOp_ffe1(
            this,
            MakeShadowy_Word64(args),
            *MakeShadowy_AllocationType_ref(&raw mut args_2),
            *MakeShadowy_AllocationAlignment_ref(&raw mut args_3),
        )
    }

    #[inline]
    pub unsafe fn ReduceBranch_V_Word32_f40e(
        this: *mut Self,
        args: V_Word32,
        mut args_2: *mut Block,
        mut args_3: *mut Block,
        mut args_4: BranchHint,
    ) -> OpIndex {
        Self::Emit_BranchOp_de02(
            this,
            MakeShadowy_Word32(args),
            *MakeShadowy_Block_ptr_ref(&raw mut args_2),
            *MakeShadowy_Block_ptr_ref(&raw mut args_3),
            *MakeShadowy_BranchHint_ref(&raw mut args_4),
        )
    }

    #[inline]
    pub unsafe fn ReduceCall_V_CallTarget_2938(
        this: *mut Self,
        args: V_CallTarget,
        mut args_2: OptionalV_LazyFrameState,
        args_3: Vector_const_OpIndex,
        mut args_4: *const TSCallDescriptor,
        mut args_5: OpEffects,
    ) -> OpIndex {
        Self::Emit_CallOp_2001(
            this,
            MakeShadowy_CallTarget(args),
            *MakeShadowy_OptionalV_LazyFrameState_ref(&raw mut args_2),
            MakeShadowy_Vector_const_OpIndex(args_3),
            *MakeShadowy_TSCallDescriptor_ptr_ref(&raw mut args_4),
            *MakeShadowy_OpEffects_ref(&raw mut args_5),
        )
    }

    #[inline]
    pub unsafe fn ReduceCatchBlockBegin(this: *mut Self) -> OpIndex { Self::Emit_CatchBlockBeginOp(this) }

    #[inline]
    pub unsafe fn ReduceChange_V_Float64_Kind_a250(
        this: *mut Self,
        args: V_Float64,
        mut args_2: ChangeOp_Kind,
        mut args_3: ChangeOp_Assumption,
        mut args_4: FloatRepresentation,
        mut args_5: WordRepresentation,
    ) -> OpIndex {
        Self::Emit_ChangeOp_dd43(
            this,
            MakeShadowy_Float64(args),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_2e208(&raw mut args_2),
            *MakeShadowy_Assumption_ref(&raw mut args_3),
            *MakeShadowy_FloatRepresentation_ref(&raw mut args_4),
            *MakeShadowy_WordRepresentation_ref(&raw mut args_5),
        )
    }

    #[inline]
    pub unsafe fn ReduceChange_V_Word32_Kind_8941(
        this: *mut Self,
        args: V_Word32,
        mut args_2: ChangeOp_Kind,
        mut args_3: ChangeOp_Assumption,
        mut args_4: WordRepresentation,
        mut args_5: FloatRepresentation,
    ) -> OpIndex {
        Self::Emit_ChangeOp_798a(
            this,
            MakeShadowy_Word32(args),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_2e208(&raw mut args_2),
            *MakeShadowy_Assumption_ref(&raw mut args_3),
            *MakeShadowy_WordRepresentation_ref(&raw mut args_4),
            *MakeShadowy_FloatRepresentation_ref(&raw mut args_5),
        )
    }

    #[inline]
    pub unsafe fn ReduceChange_V_Word32_Kind_84ee(
        this: *mut Self,
        args: V_Word32,
        mut args_2: ChangeOp_Kind,
        mut args_3: ChangeOp_Assumption,
        mut args_4: WordRepresentation,
        mut args_5: WordRepresentation,
    ) -> OpIndex {
        Self::Emit_ChangeOp_7221(
            this,
            MakeShadowy_Word32(args),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_2e208(&raw mut args_2),
            *MakeShadowy_Assumption_ref(&raw mut args_3),
            *MakeShadowy_WordRepresentation_ref(&raw mut args_4),
            *MakeShadowy_WordRepresentation_ref(&raw mut args_5),
        )
    }

    #[inline]
    pub unsafe fn ReduceChange_V_Word64_Kind_9814(
        this: *mut Self,
        args: V_Word64,
        mut args_2: ChangeOp_Kind,
        mut args_3: ChangeOp_Assumption,
        mut args_4: WordRepresentation,
        mut args_5: FloatRepresentation,
    ) -> OpIndex {
        Self::Emit_ChangeOp_798a(
            this,
            MakeShadowy_Word64(args),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_2e208(&raw mut args_2),
            *MakeShadowy_Assumption_ref(&raw mut args_3),
            *MakeShadowy_WordRepresentation_ref(&raw mut args_4),
            *MakeShadowy_FloatRepresentation_ref(&raw mut args_5),
        )
    }

    #[inline]
    pub unsafe fn ReduceChange_V_Word64_Kind_6219(
        this: *mut Self,
        args: V_Word64,
        mut args_2: ChangeOp_Kind,
        mut args_3: ChangeOp_Assumption,
        mut args_4: WordRepresentation,
        mut args_5: WordRepresentation,
    ) -> OpIndex {
        Self::Emit_ChangeOp_7221(
            this,
            MakeShadowy_Word64(args),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_2e208(&raw mut args_2),
            *MakeShadowy_Assumption_ref(&raw mut args_3),
            *MakeShadowy_WordRepresentation_ref(&raw mut args_4),
            *MakeShadowy_WordRepresentation_ref(&raw mut args_5),
        )
    }

    #[inline]
    pub unsafe fn ReduceCheckException_V_Any_Block_ptr_20d4(
        this: *mut Self,
        args: V_Any,
        mut args_2: *mut Block,
        mut args_3: *mut Block,
        mut args_4: Vector_EffectHandler,
    ) -> OpIndex {
        Self::Emit_CheckExceptionOp_ef81(
            this,
            MakeShadowy_Any(args),
            *MakeShadowy_Block_ptr_ref(&raw mut args_2),
            *MakeShadowy_Block_ptr_ref(&raw mut args_3),
            *MakeShadowy_Vector_EffectHandler_ref(&raw mut args_4),
        )
    }

    #[inline]
    pub unsafe fn ReduceComment_const_i8_ptr(this: *mut Self, mut args: *const i8) -> OpIndex {
        Self::Emit_CommentOp_const_i8_ptr(this, *MakeShadowy_i8_ptr_ref(&raw mut args))
    }

    #[inline]
    pub unsafe fn ReduceComparison_OpIndex_OpIndex_a4de(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        mut args_3: ComparisonOp_Kind,
        mut args_4: RegisterRepresentation,
    ) -> OpIndex {
        Self::Emit_ComparisonOp_e8c3(
            this,
            MakeShadowy(args),
            MakeShadowy(args_2),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_14bbd(&raw mut args_3),
            *MakeShadowy_RegisterRepresentation_ref(&raw mut args_4),
        )
    }

    #[inline]
    pub unsafe fn ReduceComparison_V_Float32_72cd(
        this: *mut Self,
        args: V_Float32,
        args_2: V_Float32,
        mut args_3: ComparisonOp_Kind,
        mut args_4: FloatRepresentation,
    ) -> OpIndex {
        Self::Emit_ComparisonOp_017c(
            this,
            MakeShadowy_Float32(args),
            MakeShadowy_Float32(args_2),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_14bbd(&raw mut args_3),
            *MakeShadowy_FloatRepresentation_ref(&raw mut args_4),
        )
    }

    #[inline]
    pub unsafe fn ReduceComparison_V_Float64_58dc(
        this: *mut Self,
        args: V_Float64,
        args_2: V_Float64,
        mut args_3: ComparisonOp_Kind,
        mut args_4: FloatRepresentation,
    ) -> OpIndex {
        Self::Emit_ComparisonOp_017c(
            this,
            MakeShadowy_Float64(args),
            MakeShadowy_Float64(args_2),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_14bbd(&raw mut args_3),
            *MakeShadowy_FloatRepresentation_ref(&raw mut args_4),
        )
    }

    #[inline]
    pub unsafe fn ReduceComparison_V_Word32_ca69(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        mut args_3: ComparisonOp_Kind,
        mut args_4: WordRepresentation,
    ) -> OpIndex {
        Self::Emit_ComparisonOp_f8fc(
            this,
            MakeShadowy_Word32(args),
            MakeShadowy_Word32(args_2),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_14bbd(&raw mut args_3),
            *MakeShadowy_WordRepresentation_ref(&raw mut args_4),
        )
    }

    #[inline]
    pub unsafe fn ReduceComparison_V_Word64_e6ce(
        this: *mut Self,
        args: V_Word64,
        args_2: V_Word64,
        mut args_3: ComparisonOp_Kind,
        mut args_4: WordRepresentation,
    ) -> OpIndex {
        Self::Emit_ComparisonOp_f8fc(
            this,
            MakeShadowy_Word64(args),
            MakeShadowy_Word64(args_2),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_14bbd(&raw mut args_3),
            *MakeShadowy_WordRepresentation_ref(&raw mut args_4),
        )
    }

    #[inline]
    pub unsafe fn ReduceConstant_Kind_usize(this: *mut Self, mut args: ConstantOp_Kind, mut args_2: usize) -> OpIndex {
        Self::Emit_ConstantOp_Kind_usize(
            this,
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_aa255(&raw mut args),
            *MakeShadowy_usize_ref(&raw mut args_2),
        )
    }

    #[inline]
    pub unsafe fn ReduceConstant_Kind_ExternalReference(
        this: *mut Self,
        mut args: ConstantOp_Kind,
        mut args_2: ExternalReference,
    ) -> OpIndex {
        Self::Emit_ConstantOp_Kind_f91a(
            this,
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_aa255(&raw mut args),
            *MakeShadowy_ExternalReference_ref(&raw mut args_2),
        )
    }

    #[inline]
    pub unsafe fn ReduceConstant_Kind_Float32(
        this: *mut Self,
        mut args: ConstantOp_Kind,
        mut args_2: Float32,
    ) -> OpIndex {
        Self::Emit_ConstantOp_Kind_Float32(
            this,
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_aa255(&raw mut args),
            *MakeShadowy_Float32_ref(&raw mut args_2),
        )
    }

    #[inline]
    pub unsafe fn ReduceConstant_Kind_Float64(
        this: *mut Self,
        mut args: ConstantOp_Kind,
        mut args_2: Float64,
    ) -> OpIndex {
        Self::Emit_ConstantOp_Kind_Float64(
            this,
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_aa255(&raw mut args),
            *MakeShadowy_Float64_ref(&raw mut args_2),
        )
    }

    #[inline]
    pub unsafe fn ReduceConstant_Kind_Tagged_Smi(
        this: *mut Self,
        mut args: ConstantOp_Kind,
        mut args_2: Tagged_Smi,
    ) -> OpIndex {
        Self::Emit_ConstantOp_Kind_Tagged_Smi(
            this,
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_aa255(&raw mut args),
            *MakeShadowy_Tagged_Smi_ref(&raw mut args_2),
        )
    }

    #[inline]
    pub unsafe fn ReduceConstant_Kind_Storage(
        this: *mut Self,
        mut args: ConstantOp_Kind,
        mut args_2: ConstantOp_Storage,
    ) -> OpIndex {
        Self::Emit_ConstantOp_Kind_Storage(
            this,
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_aa255(&raw mut args),
            *MakeShadowy_Storage_ref(&raw mut args_2),
        )
    }

    #[inline]
    pub unsafe fn ReduceDidntThrow_V_Any_bool_5262(
        this: *mut Self,
        args: V_Any,
        mut args_2: bool,
        mut args_3: *const Vector_const_RegisterRepresentation,
        mut args_4: OpEffects,
    ) -> OpIndex {
        Self::Emit_DidntThrowOp_5459(
            this,
            MakeShadowy_Any(args),
            *MakeShadowy_bool_ref(&raw mut args_2),
            *MakeShadowy_1865(&raw mut args_3),
            *MakeShadowy_OpEffects_ref(&raw mut args_4),
        )
    }

    #[inline]
    pub unsafe fn ReduceFloatBinop_V_Float32_bbc2(
        this: *mut Self,
        args: V_Float32,
        args_2: V_Float32,
        mut args_3: FloatBinopOp_Kind,
        mut args_4: FloatRepresentation,
    ) -> OpIndex {
        Self::Emit_FloatBinopOp_d583(
            this,
            MakeShadowy_Float32(args),
            MakeShadowy_Float32(args_2),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_12ca1(&raw mut args_3),
            *MakeShadowy_FloatRepresentation_ref(&raw mut args_4),
        )
    }

    #[inline]
    pub unsafe fn ReduceFloatBinop_V_Float64_d58e(
        this: *mut Self,
        args: V_Float64,
        args_2: V_Float64,
        mut args_3: FloatBinopOp_Kind,
        mut args_4: FloatRepresentation,
    ) -> OpIndex {
        Self::Emit_FloatBinopOp_d583(
            this,
            MakeShadowy_Float64(args),
            MakeShadowy_Float64(args_2),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_12ca1(&raw mut args_3),
            *MakeShadowy_FloatRepresentation_ref(&raw mut args_4),
        )
    }

    #[inline]
    pub unsafe fn ReduceFloatUnary_V_Float_Kind_FloatRepresentation(
        this: *mut Self,
        args: V_Float,
        mut args_2: FloatUnaryOp_Kind,
        mut args_3: FloatRepresentation,
    ) -> OpIndex {
        Self::Emit_FloatUnaryOp_b339(
            this,
            MakeShadowy_Float(args),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_323e1(&raw mut args_2),
            *MakeShadowy_FloatRepresentation_ref(&raw mut args_3),
        )
    }

    #[inline]
    pub unsafe fn ReduceFrameConstant_Kind(this: *mut Self, mut args: FrameConstantOp_Kind) -> OpIndex {
        Self::Emit_FrameConstantOp_Kind(this, *detail_MakeShadowy_Kind_ref_Kind_ref_1163_7c977(&raw mut args))
    }

    #[inline]
    pub unsafe fn ReduceFrameState_d4d0(
        this: *mut Self,
        args: Vector_const_OpIndex,
        mut args_2: bool,
        mut args_3: *const FrameStateData,
    ) -> OpIndex {
        Self::Emit_FrameStateOp_27d2(
            this,
            MakeShadowy_Vector_const_OpIndex(args),
            *MakeShadowy_bool_ref(&raw mut args_2),
            *MakeShadowy_FrameStateData_ptr_ref(&raw mut args_3),
        )
    }

    #[inline]
    pub unsafe fn ReduceGoto_Block_ptr_bool(this: *mut Self, mut args: *mut Block, mut args_2: bool) -> OpIndex {
        Self::Emit_GotoOp_Block_ptr_bool(
            this,
            *MakeShadowy_Block_ptr_ref(&raw mut args),
            *MakeShadowy_bool_ref(&raw mut args_2),
        )
    }

    #[inline]
    pub unsafe fn ReduceLoad_OpIndex_e3be(
        this: *mut Self,
        args: OpIndex,
        mut args_2: OptionalOpIndex,
        mut args_3: LoadOp_Kind,
        mut args_4: MemoryRepresentation,
        mut args_5: RegisterRepresentation,
        mut args_6: i32,
        mut args_7: u8,
    ) -> OpIndex {
        Self::Emit_LoadOp_0e8a(
            this,
            MakeShadowy(args),
            *MakeShadowy_OptionalOpIndex_ref(&raw mut args_2),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_59113(&raw mut args_3),
            *MakeShadowy_MemoryRepresentation_ref(&raw mut args_4),
            *MakeShadowy_RegisterRepresentation_ref(&raw mut args_5),
            *MakeShadowy_i32_ref(&raw mut args_6),
            *MakeShadowy_u8_ref(&raw mut args_7),
        )
    }

    #[inline]
    pub unsafe fn ReduceLoadExternalPointer_V_Word32_ExternalPointerTag(
        this: *mut Self,
        args: V_Word32,
        mut args_2: ExternalPointerTag,
    ) -> OpIndex {
        Self::Emit_ae0b(this, MakeShadowy_Word32(args), *MakeShadowy_ExternalPointerTag_ref(&raw mut args_2))
    }

    #[inline]
    pub unsafe fn ReduceLoadRootRegister(this: *mut Self) -> OpIndex { Self::Emit_LoadRootRegisterOp(this) }

    #[inline]
    pub unsafe fn ReduceMakeTuple_Vector_const_V_Any(this: *mut Self, args: Vector_const_V_Any) -> OpIndex {
        Self::Emit_MakeTupleOp_9d3e(this, MakeShadowy_Any_Vector_const_V_Any(args))
    }

    #[inline]
    pub unsafe fn ReduceOverflowCheckedBinop_V_Word32_dcc7(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        mut args_3: OverflowCheckedBinopOp_Kind,
        mut args_4: WordRepresentation,
    ) -> OpIndex {
        Self::Emit_42b4(
            this,
            MakeShadowy_Word32(args),
            MakeShadowy_Word32(args_2),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_023b8(&raw mut args_3),
            *MakeShadowy_WordRepresentation_ref(&raw mut args_4),
        )
    }

    #[inline]
    pub unsafe fn ReduceParameter_i32_55d0(
        this: *mut Self,
        mut args: i32,
        mut args_2: RegisterRepresentation,
        mut args_3: *const i8,
    ) -> OpIndex {
        Self::Emit_ParameterOp_i32_1275(
            this,
            *MakeShadowy_i32_ref(&raw mut args),
            *MakeShadowy_RegisterRepresentation_ref(&raw mut args_2),
            *MakeShadowy_i8_ptr_ref(&raw mut args_3),
        )
    }

    #[inline]
    pub unsafe fn ReducePendingLoopPhi_OpIndex_RegisterRepresentation(
        this: *mut Self,
        args: OpIndex,
        mut args_2: RegisterRepresentation,
    ) -> OpIndex {
        Self::Emit_PendingLoopPhiOp_354d(
            this,
            MakeShadowy(args),
            *MakeShadowy_RegisterRepresentation_ref(&raw mut args_2),
        )
    }

    #[inline]
    pub unsafe fn ReducePhi_e705(
        this: *mut Self,
        args: Vector_const_OpIndex,
        mut args_2: RegisterRepresentation,
    ) -> OpIndex {
        Self::Emit_PhiOp_7e00(
            this,
            MakeShadowy_Vector_const_OpIndex(args),
            *MakeShadowy_RegisterRepresentation_ref(&raw mut args_2),
        )
    }

    #[inline]
    pub unsafe fn ReduceProjection_V_Any_u16_RegisterRepresentation(
        this: *mut Self,
        args: V_Any,
        mut args_2: u16,
        mut args_3: RegisterRepresentation,
    ) -> OpIndex {
        Self::Emit_ProjectionOp_3671(
            this,
            MakeShadowy_Any(args),
            *MakeShadowy_u16_ref(&raw mut args_2),
            *MakeShadowy_RegisterRepresentation_ref(&raw mut args_3),
        )
    }

    #[inline]
    pub unsafe fn ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
        this: *mut Self,
        args: V_FixedArray,
        mut args_2: ModuleTypeIndex,
    ) -> OpIndex {
        Self::Emit_RttCanonOp_a3f1(
            this,
            MakeShadowy_FixedArray(args),
            *MakeShadowy_ModuleTypeIndex_ref(&raw mut args_2),
        )
    }

    #[inline]
    pub unsafe fn ReduceShift_V_Word_V_Word32_d015(
        this: *mut Self,
        args: V_Word,
        args_2: V_Word32,
        mut args_3: ShiftOp_Kind,
        mut args_4: WordRepresentation,
    ) -> OpIndex {
        Self::Emit_ShiftOp_4fbf(
            this,
            MakeShadowy_Word(args),
            MakeShadowy_Word32(args_2),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_e81d8(&raw mut args_3),
            *MakeShadowy_WordRepresentation_ref(&raw mut args_4),
        )
    }

    #[inline]
    pub unsafe fn ReduceShift_V_Word32_2644(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        mut args_3: ShiftOp_Kind,
        mut args_4: WordRepresentation,
    ) -> OpIndex {
        Self::Emit_ShiftOp_4fbf(
            this,
            MakeShadowy_Word32(args),
            MakeShadowy_Word32(args_2),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_e81d8(&raw mut args_3),
            *MakeShadowy_WordRepresentation_ref(&raw mut args_4),
        )
    }

    #[inline]
    pub unsafe fn ReduceShift_V_Word64_edf4(
        this: *mut Self,
        args: V_Word64,
        args_2: V_Word32,
        mut args_3: ShiftOp_Kind,
        mut args_4: WordRepresentation,
    ) -> OpIndex {
        Self::Emit_ShiftOp_4fbf(
            this,
            MakeShadowy_Word64(args),
            MakeShadowy_Word32(args_2),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_e81d8(&raw mut args_3),
            *MakeShadowy_WordRepresentation_ref(&raw mut args_4),
        )
    }

    #[inline]
    pub unsafe fn ReduceStore_OpIndex_7c0b(
        this: *mut Self,
        args: OpIndex,
        mut args_2: OptionalOpIndex,
        args_3: OpIndex,
        mut args_4: LoadOp_Kind,
        mut args_5: MemoryRepresentation,
        mut args_6: WriteBarrierKind,
        mut args_7: optional_AtomicMemoryOrder,
        mut args_8: i32,
        mut args_9: u8,
        mut args_10: bool,
        mut args_11: TrustedPointerTag,
    ) -> OpIndex {
        Self::Emit_StoreOp_dcfb(
            this,
            MakeShadowy(args),
            *MakeShadowy_OptionalOpIndex_ref(&raw mut args_2),
            MakeShadowy(args_3),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_59113(&raw mut args_4),
            *MakeShadowy_MemoryRepresentation_ref(&raw mut args_5),
            *MakeShadowy_WriteBarrierKind_ref(&raw mut args_6),
            *MakeShadowy_optional_AtomicMemoryOrder_ref(&raw mut args_7),
            *MakeShadowy_i32_ref(&raw mut args_8),
            *MakeShadowy_u8_ref(&raw mut args_9),
            *MakeShadowy_bool_ref(&raw mut args_10),
            *MakeShadowy_TrustedPointerTag_ref(&raw mut args_11),
        )
    }

    #[inline]
    pub unsafe fn ReduceTaggedBitcast_OpIndex_e074(
        this: *mut Self,
        args: OpIndex,
        mut args_2: RegisterRepresentation,
        mut args_3: RegisterRepresentation,
        mut args_4: TaggedBitcastOp_Kind,
    ) -> OpIndex {
        Self::Emit_TaggedBitcastOp_1faa(
            this,
            MakeShadowy(args),
            *MakeShadowy_RegisterRepresentation_ref(&raw mut args_2),
            *MakeShadowy_RegisterRepresentation_ref(&raw mut args_3),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_ff332(&raw mut args_4),
        )
    }

    #[inline]
    pub unsafe fn ReduceTailCall_V_CallTarget_7bfe(
        this: *mut Self,
        args: V_CallTarget,
        args_2: Vector_const_OpIndex,
        mut args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        Self::Emit_TailCallOp_afa2(
            this,
            MakeShadowy_CallTarget(args),
            MakeShadowy_Vector_const_OpIndex(args_2),
            *MakeShadowy_TSCallDescriptor_ptr_ref(&raw mut args_3),
        )
    }

    #[inline]
    pub unsafe fn ReduceUnreachable(this: *mut Self) -> OpIndex { Self::Emit_UnreachableOp(this) }

    #[inline]
    pub unsafe fn ReduceWordBinop_V_Word32_5293(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        mut args_3: WordBinopOp_Kind,
        mut args_4: WordRepresentation,
    ) -> OpIndex {
        Self::Emit_WordBinopOp_0eaf(
            this,
            MakeShadowy_Word32(args),
            MakeShadowy_Word32(args_2),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_7c37c(&raw mut args_3),
            *MakeShadowy_WordRepresentation_ref(&raw mut args_4),
        )
    }

    #[inline]
    pub unsafe fn ReduceWordBinop_V_Word64_c34f(
        this: *mut Self,
        args: V_Word64,
        args_2: V_Word64,
        mut args_3: WordBinopOp_Kind,
        mut args_4: WordRepresentation,
    ) -> OpIndex {
        Self::Emit_WordBinopOp_0eaf(
            this,
            MakeShadowy_Word64(args),
            MakeShadowy_Word64(args_2),
            *detail_MakeShadowy_Kind_ref_Kind_ref_1163_7c37c(&raw mut args_3),
            *MakeShadowy_WordRepresentation_ref(&raw mut args_4),
        )
    }
}

// ReducerBase provides default implementations of Branch-related
// Operations (Goto, Branch, Switch, CheckException), and takes care of updating
// Block predecessors (and calls the Assembler to maintain split-edge form).
// ReducerBase is always added by Assembler at the bottom of the reducer stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerBase_d13f {
    pub _empty: u8,
}

impl ReducerBase_d13f {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_e670 { (this as *mut u8).sub(32) as *mut Assembler_e670 }

    #[inline]
    pub unsafe fn ReducePhi(this: *mut Self, inputs: Vector_const_OpIndex, rep: RegisterRepresentation) -> OpIndex {
        GraphEmitter_b11c::ReducePhi_e705(this as *mut GraphEmitter_b11c, inputs, rep)
    }

    #[inline]
    pub unsafe fn ReducePendingLoopPhi(this: *mut Self, first: OpIndex, rep: RegisterRepresentation) -> OpIndex {
        GraphEmitter_b11c::ReducePendingLoopPhi_OpIndex_RegisterRepresentation(
            this as *mut GraphEmitter_b11c,
            first,
            rep,
        )
    }

    #[inline]
    pub unsafe fn ReduceGoto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V_None_ {
        // Calling Next::Goto will call Emit<Goto>, which will call FinalizeBlock,
        // which will reset {current_block_}. We thus save {current_block_} before
        // calling Next::Goto, as we'll need it for AddPredecessor. Note also that
        // AddPredecessor might introduce some new blocks/operations if it needs to
        // split an edge, which means that it has to run after Next::Goto
        // (otherwise, the current Goto could be inserted in the wrong block).
        let saved_current_block = Assembler_e670::current_block(Self::Asm(this));
        let new_opindex = V_None_::new_OpIndex(GraphEmitter_b11c::ReduceGoto_Block_ptr_bool(
            this as *mut GraphEmitter_b11c,
            destination,
            is_backedge,
        ));
        Assembler_e670::AddPredecessor(Self::Asm(this), saved_current_block, destination, false);
        new_opindex
    }

    #[inline]
    pub unsafe fn ReduceBranch(
        this: *mut Self,
        condition: V_Word32,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) -> V_None_ {
        let saved_current_block = Assembler_e670::current_block(Self::Asm(this));
        let new_opindex = V_None_::new_OpIndex(GraphEmitter_b11c::ReduceBranch_V_Word32_f40e(
            this as *mut GraphEmitter_b11c,
            condition,
            if_true,
            if_false,
            hint,
        ));
        Assembler_e670::AddPredecessor(Self::Asm(this), saved_current_block, if_true, true);
        Assembler_e670::AddPredecessor(Self::Asm(this), saved_current_block, if_false, true);
        new_opindex
    }

    #[inline]
    pub unsafe fn ReduceCatchBlockBegin(this: *mut Self) -> V_Object {
        let current_block = Assembler_e670::current_block(Self::Asm(this));
        if Block::IsBranchTarget(current_block) {
            let check_op: *const CheckExceptionOp =
                Operation::Cast_CheckExceptionOp(Block::turboshaft_LastOperation_Graph_ref_const_70277(
                    Block::LastPredecessor(current_block),
                    Assembler_e670::output_graph(Self::Asm(this)),
                ));
            return V_Object::new_OpIndex(GraphEmitter_b11c::ReduceCatchBlockBegin(this as *mut GraphEmitter_b11c));
        }
        rt::large!(phi_inputs, SmallVector_OpIndex_8);
        SmallVector_OpIndex_8::ctor(phi_inputs);
        let _phi_inputs = rt::guard(phi_inputs);
        {
            rt::large!(range_1, SmallVector_Block_ptr_8);
            Block::Predecessors(range_1, current_block);
            let ___range4 = rt::guard(range_1);
            for predecessor in
                rt::values(SmallVector_Block_ptr_8::begin(range_1), SmallVector_Block_ptr_8::end(range_1))
            {
                let catch_begin = V_Object::new_OpIndex(Block::begin(predecessor));
                SmallVector_OpIndex_8::push_back(phi_inputs, catch_begin.base);
            }
        }
        V_Object::new_OpIndex(AssemblerOpInterface_4a7d::Phi(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            VectorOf_SmallVector_OpIndex_8_ref(phi_inputs).to_Vector_const_OpIndex_OpIndex(),
            RegisterRepresentation::Tagged(),
        ))
    }

    #[inline]
    pub unsafe fn ReduceCall(
        this: *mut Self,
        callee: V_CallTarget,
        frame_state: OptionalV_LazyFrameState,
        arguments: Vector_const_OpIndex,
        descriptor: *const TSCallDescriptor,
        mut effects: OpEffects,
    ) -> V_Any {
        let raw_call = V_Any::new_OpIndex(GraphEmitter_b11c::ReduceCall_V_CallTarget_2938(
            this as *mut GraphEmitter_b11c,
            callee,
            frame_state,
            arguments,
            descriptor,
            effects,
        ));
        let mut has_catch_block: bool = false;
        if *CanThrow::to_bool_ref(&raw const (*descriptor).can_throw)
            || !Assembler_e670::effect_handlers_for_next_call(Self::Asm(this)).empty()
        {
            // TODO(nicohartmann@): Unfortunately, we have many descriptors where
            // effects are not set consistently with {can_throw}. We should fix those
            // and reenable this DCHECK.
            // DCHECK(effects.is_required_when_unused());
            effects = effects.RequiredWhenUnused();
            has_catch_block = Self::CatchIfInCatchScope(this, raw_call.base);
        }
        V_Any::new_OpIndex(GraphEmitter_b11c::ReduceDidntThrow_V_Any_bool_5262(
            this as *mut GraphEmitter_b11c,
            raw_call,
            has_catch_block,
            &raw const (*descriptor).out_reps,
            effects,
        ))
    }

    #[inline]
    pub unsafe fn ReduceCheckException(
        this: *mut Self,
        throwing_operation: V_Any,
        successor: *mut Block,
        catch_block: *mut Block,
        effect_handlers: Vector_EffectHandler,
    ) -> V_None_ {
        let saved_current_block = Assembler_e670::current_block(Self::Asm(this));
        let new_opindex = V_None_::new_OpIndex(GraphEmitter_b11c::ReduceCheckException_V_Any_Block_ptr_20d4(
            this as *mut GraphEmitter_b11c,
            throwing_operation,
            successor,
            catch_block,
            effect_handlers,
        ));
        Assembler_e670::AddPredecessor(Self::Asm(this), saved_current_block, successor, true);
        if !catch_block.is_null() {
            Assembler_e670::AddPredecessor(Self::Asm(this), saved_current_block, catch_block, true);
        }
        for effect_handler in rt::each(effect_handlers.begin(), effect_handlers.end()) {
            if !EffectHandler::is_switch(effect_handler) {
                Assembler_e670::AddPredecessor(Self::Asm(this), saved_current_block, (*effect_handler).block, true);
            }
        }
        new_opindex
    }

    #[inline]
    pub unsafe fn CatchIfInCatchScope(this: *mut Self, throwing_operation: OpIndex) -> bool {
        if !Assembler_e670::current_catch_block(Self::Asm(this)).is_null()
            || !Assembler_e670::effect_handlers_for_next_call(Self::Asm(this)).empty()
        {
            let successor = Assembler_e670::NewBlock(Self::Asm(this));
            Self::ReduceCheckException(
                this,
                V_Any::new_OpIndex(throwing_operation),
                successor,
                Assembler_e670::current_catch_block(Self::Asm(this)),
                Assembler_e670::effect_handlers_for_next_call(Self::Asm(this)),
            );
            Assembler_e670::BindReachable(Self::Asm(this), successor);
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerOpInterface_4a7d {
    pub cached_parameters_: SmallVector_OpIndex_16,
    // [0] contains the stub with exit frame.
    pub cached_centry_stub_constants_: [MaybeHandle_Code; 4],
    pub in_object_initialization_: bool,
    pub matcher_: OperationMatcher,
}

impl AssemblerOpInterface_4a7d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SmallVector_OpIndex_16::dtor(&raw mut (*this).cached_parameters_); }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_e670 { (this as *mut u8).sub(32) as *mut Assembler_e670 }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SmallVector_OpIndex_16::ctor(&raw mut (*this).cached_parameters_);
        rt::construct_array(&raw mut (*this).cached_centry_stub_constants_ as *mut MaybeHandle_Code, 4usize, |e_1| {
            *e_1 = MaybeHandle_Code::new()
        });
        (*this).in_object_initialization_ = false;
        (*this).matcher_ = OperationMatcher::new(Assembler_e670::output_graph(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn matcher(this: *const Self) -> *const OperationMatcher { &raw const (*this).matcher_ }

    #[inline]
    pub unsafe fn Word32Add(this: *mut Self, left: ConstOrV_Word32_u32, right: ConstOrV_Word32_u32) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableWordBinop_V_Word32_ca03(
            this,
            Self::resolve(this, &raw const left),
            Self::resolve(this, &raw const right),
            word_binop_op_kind::kAdd,
            V_Word32::rep,
        ))
    }

    #[inline]
    pub unsafe fn WordPtrAdd(this: *mut Self, left: ConstOrV_Word64_usize, right: ConstOrV_Word64_usize) -> V_Word64 {
        V_Word64::new_OpIndex(Self::ReduceIfReachableWordBinop_V_Word64_4197(
            this,
            Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const left),
            Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const right),
            word_binop_op_kind::kAdd,
            V_Word64::rep,
        ))
    }

    #[inline]
    pub unsafe fn Word32BitwiseAnd(this: *mut Self, left: ConstOrV_Word32_u32, right: ConstOrV_Word32_u32) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableWordBinop_V_Word32_ca03(
            this,
            Self::resolve(this, &raw const left),
            Self::resolve(this, &raw const right),
            word_binop_op_kind::kBitwiseAnd,
            V_Word32::rep,
        ))
    }

    #[inline]
    pub unsafe fn Word32BitwiseOr(this: *mut Self, left: ConstOrV_Word32_u32, right: ConstOrV_Word32_u32) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableWordBinop_V_Word32_ca03(
            this,
            Self::resolve(this, &raw const left),
            Self::resolve(this, &raw const right),
            word_binop_op_kind::kBitwiseOr,
            V_Word32::rep,
        ))
    }

    #[inline]
    pub unsafe fn WordPtrBitwiseOr(
        this: *mut Self,
        left: ConstOrV_Word64_usize,
        right: ConstOrV_Word64_usize,
    ) -> V_Word64 {
        V_Word64::new_OpIndex(Self::ReduceIfReachableWordBinop_V_Word64_4197(
            this,
            Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const left),
            Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const right),
            word_binop_op_kind::kBitwiseOr,
            V_Word64::rep,
        ))
    }

    #[inline]
    pub unsafe fn Word32BitwiseXor(this: *mut Self, left: ConstOrV_Word32_u32, right: ConstOrV_Word32_u32) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableWordBinop_V_Word32_ca03(
            this,
            Self::resolve(this, &raw const left),
            Self::resolve(this, &raw const right),
            word_binop_op_kind::kBitwiseXor,
            V_Word32::rep,
        ))
    }

    #[inline]
    pub unsafe fn Word64BitwiseXor(
        this: *mut Self,
        left: ConstOrV_Word64_usize,
        right: ConstOrV_Word64_usize,
    ) -> V_Word64 {
        V_Word64::new_OpIndex(Self::ReduceIfReachableWordBinop_V_Word64_4197(
            this,
            Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const left),
            Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const right),
            word_binop_op_kind::kBitwiseXor,
            V_Word64::rep,
        ))
    }

    #[inline]
    pub unsafe fn Word64Sub(this: *mut Self, left: ConstOrV_Word64_usize, right: ConstOrV_Word64_usize) -> V_Word64 {
        V_Word64::new_OpIndex(Self::ReduceIfReachableWordBinop_V_Word64_4197(
            this,
            Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const left),
            Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const right),
            word_binop_op_kind::kSub,
            V_Word64::rep,
        ))
    }

    #[inline]
    pub unsafe fn Word32BitwiseNot(this: *mut Self, input: ConstOrV_Word32_u32) -> V_Word32 {
        Self::Word32BitwiseXor(this, input, ConstOrV_Word32_u32::new(u32::MAX))
    }

    #[inline]
    pub unsafe fn Int32AddCheckOverflow(
        this: *mut Self,
        left: ConstOrV_Word32_u32,
        right: ConstOrV_Word32_u32,
    ) -> V_Word32Pair {
        V_Word32Pair::new_OpIndex(Self::ReduceIfReachableOverflowCheckedBinop_V_Word32_7a41(
            this,
            Self::resolve(this, &raw const left),
            Self::resolve(this, &raw const right),
            overflow_checked_binop_op_kind::kSignedAdd,
            V_Word32::rep,
        ))
    }

    #[inline]
    pub unsafe fn Float64Add(this: *mut Self, left: ConstOrV_Float64_f64, right: ConstOrV_Float64_f64) -> V_Float64 {
        V_Float64::new_OpIndex(Self::ReduceIfReachableFloatBinop_V_Float64_d198(
            this,
            Self::resolve_ConstOrV_Float64_f64_ref(this, &raw const left),
            Self::resolve_ConstOrV_Float64_f64_ref(this, &raw const right),
            float_binop_op_kind::kAdd,
            V_Float64::rep,
        ))
    }

    #[inline]
    pub unsafe fn Float32Sub(this: *mut Self, left: ConstOrV_Float32_f32, right: ConstOrV_Float32_f32) -> V_Float32 {
        V_Float32::new_OpIndex(Self::ReduceIfReachableFloatBinop_V_Float32_f444(
            this,
            Self::resolve_ConstOrV_Float32_f32_ref(this, &raw const left),
            Self::resolve_ConstOrV_Float32_f32_ref(this, &raw const right),
            float_binop_op_kind::kSub,
            V_Float32::rep,
        ))
    }

    #[inline]
    pub unsafe fn Float64Sub(this: *mut Self, left: ConstOrV_Float64_f64, right: ConstOrV_Float64_f64) -> V_Float64 {
        V_Float64::new_OpIndex(Self::ReduceIfReachableFloatBinop_V_Float64_d198(
            this,
            Self::resolve_ConstOrV_Float64_f64_ref(this, &raw const left),
            Self::resolve_ConstOrV_Float64_f64_ref(this, &raw const right),
            float_binop_op_kind::kSub,
            V_Float64::rep,
        ))
    }

    #[inline]
    pub unsafe fn Float64Mod(this: *mut Self, left: ConstOrV_Float64_f64, right: ConstOrV_Float64_f64) -> V_Float64 {
        V_Float64::new_OpIndex(Self::ReduceIfReachableFloatBinop_V_Float64_d198(
            this,
            Self::resolve_ConstOrV_Float64_f64_ref(this, &raw const left),
            Self::resolve_ConstOrV_Float64_f64_ref(this, &raw const right),
            float_binop_op_kind::kMod,
            V_Float64::rep,
        ))
    }

    #[inline]
    pub unsafe fn Word32ShiftRightArithmeticShiftOutZeros(
        this: *mut Self,
        left: ConstOrV_Word32_u32,
        right: ConstOrV_Word32_u32,
    ) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableShift_V_Word32_ad39(
            this,
            Self::resolve(this, &raw const left),
            Self::resolve(this, &raw const right),
            shift_op_kind::kShiftRightArithmeticShiftOutZeros,
            V_Word32::rep,
        ))
    }

    #[inline]
    pub unsafe fn Word64ShiftRightArithmetic(
        this: *mut Self,
        left: ConstOrV_Word64_usize,
        right: ConstOrV_Word32_u32,
    ) -> V_Word64 {
        V_Word64::new_OpIndex(Self::ReduceIfReachableShift_V_Word64_4580(
            this,
            Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const left),
            Self::resolve(this, &raw const right),
            shift_op_kind::kShiftRightArithmetic,
            V_Word64::rep,
        ))
    }

    #[inline]
    pub unsafe fn ShiftRightLogical(
        this: *mut Self,
        left: V_Word,
        right: ConstOrV_Word32_u32,
        rep: WordRepresentation,
    ) -> V_Word {
        V_Word::new_OpIndex(Self::ReduceIfReachableShift_V_Word_V_Word32_f4c4(
            this,
            left,
            Self::resolve(this, &raw const right),
            shift_op_kind::kShiftRightLogical,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn Word32ShiftRightLogical(
        this: *mut Self,
        left: ConstOrV_Word32_u32,
        right: ConstOrV_Word32_u32,
    ) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableShift_V_Word32_ad39(
            this,
            Self::resolve(this, &raw const left),
            Self::resolve(this, &raw const right),
            shift_op_kind::kShiftRightLogical,
            V_Word32::rep,
        ))
    }

    #[inline]
    pub unsafe fn Word64ShiftRightLogical(
        this: *mut Self,
        left: ConstOrV_Word64_usize,
        right: ConstOrV_Word32_u32,
    ) -> V_Word64 {
        V_Word64::new_OpIndex(Self::ReduceIfReachableShift_V_Word64_4580(
            this,
            Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const left),
            Self::resolve(this, &raw const right),
            shift_op_kind::kShiftRightLogical,
            V_Word64::rep,
        ))
    }

    #[inline]
    pub unsafe fn ShiftLeft(
        this: *mut Self,
        left: V_Word,
        right: ConstOrV_Word32_u32,
        rep: WordRepresentation,
    ) -> V_Word {
        V_Word::new_OpIndex(Self::ReduceIfReachableShift_V_Word_V_Word32_f4c4(
            this,
            left,
            Self::resolve(this, &raw const right),
            shift_op_kind::kShiftLeft,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn Word32ShiftLeft(this: *mut Self, left: ConstOrV_Word32_u32, right: ConstOrV_Word32_u32) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableShift_V_Word32_ad39(
            this,
            Self::resolve(this, &raw const left),
            Self::resolve(this, &raw const right),
            shift_op_kind::kShiftLeft,
            V_Word32::rep,
        ))
    }

    #[inline]
    pub unsafe fn WordPtrShiftLeft(
        this: *mut Self,
        left: ConstOrV_Word64_usize,
        right: ConstOrV_Word32_u32,
    ) -> V_Word64 {
        V_Word64::new_OpIndex(Self::ReduceIfReachableShift_V_Word64_4580(
            this,
            Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const left),
            Self::resolve(this, &raw const right),
            shift_op_kind::kShiftLeft,
            V_Word64::rep,
        ))
    }

    #[inline]
    pub unsafe fn Equal(this: *mut Self, left: V_Any, right: V_Any, rep: RegisterRepresentation) -> V_Word32 {
        Self::Comparison(this, left.base, right.base, comparison_op_kind::kEqual, rep)
    }

    #[inline]
    pub unsafe fn TaggedEqual(this: *mut Self, left: V_MaybeObject, right: V_MaybeObject) -> V_Word32 {
        Self::Equal(this, V_Any::new_MaybeObject(left), V_Any::new_MaybeObject(right), RegisterRepresentation::Tagged())
    }

    #[inline]
    pub unsafe fn SmiEqual(this: *mut Self, left: ConstOrV_Smi_Tagged_Smi, right: ConstOrV_Smi_Tagged_Smi) -> V_Word32 {
        Self::TaggedEqual(
            this,
            V_MaybeObject::new_Smi(Self::resolve_ConstOrV_Smi_Tagged_Smi_ref(this, &raw const left)),
            V_MaybeObject::new_Smi(Self::resolve_ConstOrV_Smi_Tagged_Smi_ref(this, &raw const right)),
        )
    }

    #[inline]
    pub unsafe fn Word32Equal(this: *mut Self, left: ConstOrV_Word32_u32, right: ConstOrV_Word32_u32) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableComparison_V_Word32_c64f(
            this,
            Self::resolve(this, &raw const left),
            Self::resolve(this, &raw const right),
            comparison_op_kind::kEqual,
            V_Word32::rep,
        ))
    }

    #[inline]
    pub unsafe fn Word64Equal(this: *mut Self, left: ConstOrV_Word64_usize, right: ConstOrV_Word64_usize) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableComparison_V_Word64_a51e(
            this,
            Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const left),
            Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const right),
            comparison_op_kind::kEqual,
            V_Word64::rep,
        ))
    }

    #[inline]
    pub unsafe fn Float32Equal(this: *mut Self, left: ConstOrV_Float32_f32, right: ConstOrV_Float32_f32) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableComparison_V_Float32_40c8(
            this,
            Self::resolve_ConstOrV_Float32_f32_ref(this, &raw const left),
            Self::resolve_ConstOrV_Float32_f32_ref(this, &raw const right),
            comparison_op_kind::kEqual,
            V_Float32::rep,
        ))
    }

    #[inline]
    pub unsafe fn Float64Equal(this: *mut Self, left: ConstOrV_Float64_f64, right: ConstOrV_Float64_f64) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableComparison_V_Float64_1648(
            this,
            Self::resolve_ConstOrV_Float64_f64_ref(this, &raw const left),
            Self::resolve_ConstOrV_Float64_f64_ref(this, &raw const right),
            comparison_op_kind::kEqual,
            V_Float64::rep,
        ))
    }

    #[inline]
    pub unsafe fn Int32LessThan(this: *mut Self, left: ConstOrV_Word32_u32, right: ConstOrV_Word32_u32) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableComparison_V_Word32_c64f(
            this,
            Self::resolve(this, &raw const left),
            Self::resolve(this, &raw const right),
            comparison_op_kind::kSignedLessThan,
            V_Word32::rep,
        ))
    }

    #[inline]
    pub unsafe fn Uint32LessThan(this: *mut Self, left: ConstOrV_Word32_u32, right: ConstOrV_Word32_u32) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableComparison_V_Word32_c64f(
            this,
            Self::resolve(this, &raw const left),
            Self::resolve(this, &raw const right),
            comparison_op_kind::kUnsignedLessThan,
            V_Word32::rep,
        ))
    }

    #[inline]
    pub unsafe fn Float64LessThan(
        this: *mut Self,
        left: ConstOrV_Float64_f64,
        right: ConstOrV_Float64_f64,
    ) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableComparison_V_Float64_1648(
            this,
            Self::resolve_ConstOrV_Float64_f64_ref(this, &raw const left),
            Self::resolve_ConstOrV_Float64_f64_ref(this, &raw const right),
            comparison_op_kind::kSignedLessThan,
            V_Float64::rep,
        ))
    }

    #[inline]
    pub unsafe fn Uint32LessThanOrEqual(
        this: *mut Self,
        left: ConstOrV_Word32_u32,
        right: ConstOrV_Word32_u32,
    ) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableComparison_V_Word32_c64f(
            this,
            Self::resolve(this, &raw const left),
            Self::resolve(this, &raw const right),
            comparison_op_kind::kUnsignedLessThanOrEqual,
            V_Word32::rep,
        ))
    }

    #[inline]
    pub unsafe fn Uint64LessThanOrEqual(
        this: *mut Self,
        left: ConstOrV_Word64_usize,
        right: ConstOrV_Word64_usize,
    ) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableComparison_V_Word64_a51e(
            this,
            Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const left),
            Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const right),
            comparison_op_kind::kUnsignedLessThanOrEqual,
            V_Word64::rep,
        ))
    }

    #[inline]
    pub unsafe fn Float64LessThanOrEqual(
        this: *mut Self,
        left: ConstOrV_Float64_f64,
        right: ConstOrV_Float64_f64,
    ) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableComparison_V_Float64_1648(
            this,
            Self::resolve_ConstOrV_Float64_f64_ref(this, &raw const left),
            Self::resolve_ConstOrV_Float64_f64_ref(this, &raw const right),
            comparison_op_kind::kSignedLessThanOrEqual,
            V_Float64::rep,
        ))
    }

    #[inline]
    pub unsafe fn Comparison(
        this: *mut Self,
        left: OpIndex,
        right: OpIndex,
        kind: ComparisonOp_Kind,
        rep: RegisterRepresentation,
    ) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableComparison_OpIndex_OpIndex_e690(this, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn Float64Abs(this: *mut Self, input: ConstOrV_Float64_f64) -> V_Float64 {
        V_Float64::new_OpIndex(Self::ReduceIfReachableFloatUnary_V_Float64_Kind_d709(
            this,
            Self::resolve_ConstOrV_Float64_f64_ref(this, &raw const input),
            float_unary_op_kind::kAbs,
            V_Float64::rep,
        ))
    }

    #[inline]
    pub unsafe fn Float64RoundDown(this: *mut Self, input: ConstOrV_Float64_f64) -> V_Float64 {
        V_Float64::new_OpIndex(Self::ReduceIfReachableFloatUnary_V_Float64_Kind_d709(
            this,
            Self::resolve_ConstOrV_Float64_f64_ref(this, &raw const input),
            float_unary_op_kind::kRoundDown,
            V_Float64::rep,
        ))
    }

    #[inline]
    pub unsafe fn Float64RoundToZero(this: *mut Self, input: ConstOrV_Float64_f64) -> V_Float64 {
        V_Float64::new_OpIndex(Self::ReduceIfReachableFloatUnary_V_Float64_Kind_d709(
            this,
            Self::resolve_ConstOrV_Float64_f64_ref(this, &raw const input),
            float_unary_op_kind::kRoundToZero,
            V_Float64::rep,
        ))
    }

    #[inline]
    pub unsafe fn TaggedBitcast(
        this: *mut Self,
        input: OpIndex,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOp_Kind,
    ) -> OpIndex {
        Self::ReduceIfReachableTaggedBitcast_OpIndex_121b(this, input, from, to, kind)
    }

    #[inline]
    pub unsafe fn BitcastSmiToWord32(this: *mut Self, input: V_Smi) -> V_Word32 {
        V_Word32::new_OpIndex(Self::TaggedBitcast(
            this,
            input.base,
            V_Smi::rep,
            V_Word32::rep.base,
            tagged_bitcast_op_kind::kSmi,
        ))
    }

    #[inline]
    pub unsafe fn BitcastSmiToWordPtr(this: *mut Self, input: V_Smi) -> V_Word64 {
        V_Word64::new_OpIndex(Self::TaggedBitcast(
            this,
            input.base,
            V_Smi::rep,
            V_Word64::rep.base,
            tagged_bitcast_op_kind::kSmi,
        ))
    }

    #[inline]
    pub unsafe fn BitcastWordPtrToSmi(this: *mut Self, input: V_Word64) -> V_Smi {
        V_Smi::new_OpIndex(Self::TaggedBitcast(
            this,
            input.base,
            V_Word64::rep.base,
            V_Smi::rep,
            tagged_bitcast_op_kind::kSmi,
        ))
    }

    #[inline]
    pub unsafe fn BitcastWord32ToSmi(this: *mut Self, input: V_Word32) -> V_Smi {
        Self::BitcastWordPtrToSmi(this, Self::ChangeUint32ToUintPtr(this, input))
    }

    #[inline]
    pub unsafe fn FloatIs(this: *mut Self, input: V_Float, kind: NumericKind, rep: FloatRepresentation) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableFloatIs_V_Float_2b0a(this, input, kind, rep))
    }

    #[inline]
    pub unsafe fn Float64Is(this: *mut Self, input: V_Float64, kind: NumericKind) -> V_Word32 {
        Self::FloatIs(this, V_Float::new_Float64(input), kind, FloatRepresentation::Float64())
    }

    #[inline]
    pub unsafe fn Float64IsNaN(this: *mut Self, input: V_Float64) -> V_Word32 {
        Self::Float64Is(this, input, numeric_kind::kNaN)
    }

    #[inline]
    pub unsafe fn ConvertUntaggedToJSPrimitive(
        this: *mut Self,
        input: V_Untagged,
        kind: ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
        input_rep: RegisterRepresentation,
        input_interpretation: ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
        minus_zero_mode: CheckForMinusZeroMode,
    ) -> V_JSPrimitive {
        V_JSPrimitive::new_OpIndex(Self::ReduceIfReachableConvertUntaggedToJSPrimitive_V_Untagged_4024(
            this,
            input,
            kind,
            input_rep,
            input_interpretation,
            minus_zero_mode,
        ))
    }

    #[inline]
    pub unsafe fn ConvertInt32ToNumber(this: *mut Self, input: V_Word32) -> V_Number {
        V_Number::Cast_JSPrimitive(Self::ConvertUntaggedToJSPrimitive(
            this,
            V_Untagged::new_Word32(input),
            convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber,
            RegisterRepresentation::Word32(),
            convert_untagged_to_js_primitive_op_input_interpretation::kSigned,
            check_for_minus_zero_mode::kDontCheckForMinusZero,
        ))
    }

    #[inline]
    pub unsafe fn Word32Constant_u32(this: *mut Self, value: u32) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableConstant_Kind_usize(
            this,
            constant_op_kind::kWord32,
            value as usize,
        ))
    }

    #[inline]
    pub unsafe fn Word32Constant(this: *mut Self, value: i32) -> V_Word32 {
        Self::Word32Constant_u32(this, value as u32)
    }

    #[inline]
    pub unsafe fn Word64Constant(this: *mut Self, value: usize) -> V_Word64 {
        V_Word64::new_OpIndex(Self::ReduceIfReachableConstant_Kind_usize(this, constant_op_kind::kWord64, value))
    }

    #[inline]
    pub unsafe fn WordPtrConstant(this: *mut Self, value: usize) -> V_Word64 {
        V_Word64::Cast_Word(Self::WordConstant(this, value, WordRepresentation::WordPtr()))
    }

    #[inline]
    pub unsafe fn WordConstant(this: *mut Self, value: usize, rep: WordRepresentation) -> V_Word {
        match rep.value() {
            0 => return V_Word::new_Word32(Self::Word32Constant_u32(this, value as u32)),
            1 => return V_Word::new_Word64(Self::Word64Constant(this, value)),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn IntPtrConstant(this: *mut Self, value: isize) -> V_Word64 {
        Self::UintPtrConstant(this, value as usize)
    }

    #[inline]
    pub unsafe fn UintPtrConstant(this: *mut Self, value: usize) -> V_Word64 { Self::WordPtrConstant(this, value) }

    #[inline]
    pub unsafe fn SmiConstant(this: *mut Self, value: Tagged_Smi) -> V_Smi {
        V_Smi::Cast(Self::ReduceIfReachableConstant_Kind_Tagged_Smi(this, constant_op_kind::kSmi, value))
    }

    #[inline]
    pub unsafe fn Float32Constant_Float32(this: *mut Self, value: Float32) -> V_Float32 {
        V_Float32::new_OpIndex(Self::ReduceIfReachableConstant_Kind_Float32(this, constant_op_kind::kFloat32, value))
    }

    #[inline]
    pub unsafe fn Float32Constant(this: *mut Self, value: f32) -> V_Float32 {
        // Passing the NaN Hole as input is allowed, but there is no guarantee that
        // it will remain a hole (it will remain NaN though).
        if isnan(value) {
            Self::Float32Constant_Float32(this, Float32::FromBits(bit_cast_u32_f32(&raw const value)))
        } else {
            Self::Float32Constant_Float32(this, Float32::new_f32(value))
        }
    }

    #[inline]
    pub unsafe fn Float64Constant_Float64(this: *mut Self, value: Float64) -> V_Float64 {
        V_Float64::new_OpIndex(Self::ReduceIfReachableConstant_Kind_Float64(this, constant_op_kind::kFloat64, value))
    }

    #[inline]
    pub unsafe fn Float64Constant(this: *mut Self, value: f64) -> V_Float64 {
        // Passing the NaN Hole as input is allowed, but there is no guarantee that
        // it will remain a hole (it will remain NaN though).
        if isnan_f64(value) {
            Self::Float64Constant_Float64(this, Float64::FromBits(bit_cast_usize_f64(&raw const value)))
        } else {
            Self::Float64Constant_Float64(this, Float64::new_f64(value))
        }
    }

    // TODO(nicohartmann): Maybe we should replace all uses of `HeapConstant` with
    // `HeapConstant[No|Maybe]?Hole` version.
    #[inline]
    pub unsafe fn HeapConstant_Code(this: *mut Self, value: Handle_Code) -> V_Code {
        Self::CanonicalizeEmbeddedBuiltinsConstantIfNeeded(this, Handle_HeapObject::new_Code(value));
        V_Code::new_OpIndex(Self::ReduceIfReachableConstant_Kind_Storage(
            this,
            constant_op_kind::kHeapObject,
            ConstantOp_Storage::new_Handle_HeapObject(Handle_HeapObject::new_Code(value)),
        ))
    }

    #[inline]
    pub unsafe fn HeapConstant_False(this: *mut Self, value: Handle_False) -> V_False {
        Self::CanonicalizeEmbeddedBuiltinsConstantIfNeeded(this, Handle_HeapObject::new_False(value));
        V_False::new_OpIndex(Self::ReduceIfReachableConstant_Kind_Storage(
            this,
            constant_op_kind::kHeapObject,
            ConstantOp_Storage::new_Handle_HeapObject(Handle_HeapObject::new_False(value)),
        ))
    }

    #[inline]
    pub unsafe fn HeapConstant_Map(this: *mut Self, value: Handle_Map) -> V_Map {
        Self::CanonicalizeEmbeddedBuiltinsConstantIfNeeded(this, Handle_HeapObject::new_Map(value));
        V_Map::new_OpIndex(Self::ReduceIfReachableConstant_Kind_Storage(
            this,
            constant_op_kind::kHeapObject,
            ConstantOp_Storage::new_Handle_HeapObject(Handle_HeapObject::new_Map(value)),
        ))
    }

    #[inline]
    pub unsafe fn HeapConstant_True(this: *mut Self, value: Handle_True) -> V_True {
        Self::CanonicalizeEmbeddedBuiltinsConstantIfNeeded(this, Handle_HeapObject::new_True(value));
        V_True::new_OpIndex(Self::ReduceIfReachableConstant_Kind_Storage(
            this,
            constant_op_kind::kHeapObject,
            ConstantOp_Storage::new_Handle_HeapObject(Handle_HeapObject::new_True(value)),
        ))
    }

    #[inline]
    pub unsafe fn HeapConstant_Undefined(this: *mut Self, value: Handle_Undefined) -> V_Undefined {
        Self::CanonicalizeEmbeddedBuiltinsConstantIfNeeded(this, Handle_HeapObject::new_Undefined(value));
        V_Undefined::new_OpIndex(Self::ReduceIfReachableConstant_Kind_Storage(
            this,
            constant_op_kind::kHeapObject,
            ConstantOp_Storage::new_Handle_HeapObject(Handle_HeapObject::new_Undefined(value)),
        ))
    }

    #[inline]
    pub unsafe fn HeapConstantMaybeHole_Map(this: *mut Self, value: Handle_Map) -> V_Map {
        Self::HeapConstant_Map(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            value,
        )
    }

    #[inline]
    pub unsafe fn HeapConstantMaybeHole_Undefined(this: *mut Self, value: Handle_Undefined) -> V_Undefined {
        Self::HeapConstant_Undefined(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            value,
        )
    }

    #[inline]
    pub unsafe fn ExternalConstant(this: *mut Self, value: ExternalReference) -> OpIndex {
        Self::ReduceIfReachableConstant_Kind_ExternalReference(this, constant_op_kind::kExternal, value)
    }

    #[inline]
    pub unsafe fn NoContextConstant(this: *mut Self) -> V_Context {
        V_Context::Cast_Smi(Self::SmiConstant(this, Smi::FromInt(Context::kNoContext)))
    }

    // TODO(nicohartmann@): Might want to get rid of the isolate when supporting
    // Wasm.
    #[inline]
    pub unsafe fn CEntryStubConstant(
        this: *mut Self,
        isolate: *mut Isolate,
        result_size: i32,
        argv_mode: ArgvMode,
        builtin_exit_frame: bool,
    ) -> V_Code {
        if argv_mode != argv_mode::kStack {
            return Self::HeapConstant_Code(
                this,
                CodeFactory::CEntry(isolate, result_size, argv_mode, builtin_exit_frame, false),
            );
        }
        let index: i32 = if builtin_exit_frame { 0 } else { result_size };
        if (*(&raw mut (*this).cached_centry_stub_constants_ as *mut MaybeHandle_Code).offset(index as isize))
            .base
            .is_null()
        {
            *(&raw mut (*this).cached_centry_stub_constants_ as *mut MaybeHandle_Code).offset(index as isize) =
                MaybeHandle_Code::new_Code(CodeFactory::CEntry(
                    isolate,
                    result_size,
                    argv_mode,
                    builtin_exit_frame,
                    false,
                ));
        }
        Self::HeapConstant_Code(
            this,
            (*(&raw mut (*this).cached_centry_stub_constants_ as *mut MaybeHandle_Code).offset(index as isize))
                .ToHandleChecked(),
        )
    }

    #[inline]
    pub unsafe fn BitcastFloat64ToWord64(this: *mut Self, input: ConstOrV_Float64_f64) -> V_Word64 {
        V_Word64::new_OpIndex(Self::ReduceIfReachableChange_V_Float64_Kind_73f6(
            this,
            Self::resolve_ConstOrV_Float64_f64_ref(this, &raw const input),
            change_op_kind::kBitcast,
            change_op_assumption::kNoAssumption,
            V_Float64::rep,
            V_Word64::rep,
        ))
    }

    #[inline]
    pub unsafe fn ChangeUint32ToUint64(this: *mut Self, input: ConstOrV_Word32_u32) -> V_Word64 {
        V_Word64::new_OpIndex(Self::ReduceIfReachableChange_V_Word32_Kind_1742(
            this,
            Self::resolve(this, &raw const input),
            change_op_kind::kZeroExtend,
            change_op_assumption::kNoAssumption,
            V_Word32::rep,
            V_Word64::rep,
        ))
    }

    #[inline]
    pub unsafe fn ChangeInt32ToInt64(this: *mut Self, input: ConstOrV_Word32_u32) -> V_Word64 {
        V_Word64::new_OpIndex(Self::ReduceIfReachableChange_V_Word32_Kind_1742(
            this,
            Self::resolve(this, &raw const input),
            change_op_kind::kSignExtend,
            change_op_assumption::kNoAssumption,
            V_Word32::rep,
            V_Word64::rep,
        ))
    }

    #[inline]
    pub unsafe fn ChangeInt32ToFloat64(this: *mut Self, input: ConstOrV_Word32_u32) -> V_Float64 {
        V_Float64::new_OpIndex(Self::ReduceIfReachableChange_V_Word32_Kind_e779(
            this,
            Self::resolve(this, &raw const input),
            change_op_kind::kSignedToFloat,
            change_op_assumption::kNoAssumption,
            V_Word32::rep,
            V_Float64::rep,
        ))
    }

    #[inline]
    pub unsafe fn ChangeInt64ToFloat64(this: *mut Self, input: ConstOrV_Word64_usize) -> V_Float64 {
        V_Float64::new_OpIndex(Self::ReduceIfReachableChange_V_Word64_Kind_2c75(
            this,
            Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const input),
            change_op_kind::kSignedToFloat,
            change_op_assumption::kNoAssumption,
            V_Word64::rep,
            V_Float64::rep,
        ))
    }

    #[inline]
    pub unsafe fn ChangeUint32ToFloat64(this: *mut Self, input: ConstOrV_Word32_u32) -> V_Float64 {
        V_Float64::new_OpIndex(Self::ReduceIfReachableChange_V_Word32_Kind_e779(
            this,
            Self::resolve(this, &raw const input),
            change_op_kind::kUnsignedToFloat,
            change_op_assumption::kNoAssumption,
            V_Word32::rep,
            V_Float64::rep,
        ))
    }

    #[inline]
    pub unsafe fn JSTruncateFloat64ToWord32(this: *mut Self, input: ConstOrV_Float64_f64) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableChange_V_Float64_Kind_73f6(
            this,
            Self::resolve_ConstOrV_Float64_f64_ref(this, &raw const input),
            change_op_kind::kJSFloatTruncate,
            change_op_assumption::kNoAssumption,
            V_Float64::rep,
            V_Word32::rep,
        ))
    }

    #[inline]
    pub unsafe fn TruncateWord64ToWord32(this: *mut Self, input: ConstOrV_Word64_usize) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableChange_V_Word64_Kind_30db(
            this,
            Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const input),
            change_op_kind::kTruncate,
            change_op_assumption::kNoAssumption,
            V_Word64::rep,
            V_Word32::rep,
        ))
    }

    #[inline]
    pub unsafe fn ChangeInt32ToIntPtr(this: *mut Self, input: ConstOrV_Word32_u32) -> V_Word64 {
        Self::ChangeInt32ToInt64(this, input)
    }

    #[inline]
    pub unsafe fn ChangeUint32ToUintPtr(this: *mut Self, input: V_Word32) -> V_Word64 {
        Self::ChangeUint32ToUint64(this, ConstOrV_Word32_u32::new_Word32(input))
    }

    #[inline]
    pub unsafe fn IsSmi(this: *mut Self, object: V_Object) -> V_Word32 {
        Self::Word32Equal(
            this,
            ConstOrV_Word32_u32::new_Word32(Self::Word32BitwiseAnd(
                this,
                ConstOrV_Word32_u32::new_Word32(V_Word32::Cast_Object(object)),
                ConstOrV_Word32_u32::new(kSmiTagMask as u32),
            )),
            ConstOrV_Word32_u32::new(kSmiTag as u32),
        )
    }

    #[inline]
    pub unsafe fn TruncateFloat64ToInt32OverflowUndefined(this: *mut Self, input: ConstOrV_Float64_f64) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableChange_V_Float64_Kind_73f6(
            this,
            Self::resolve_ConstOrV_Float64_f64_ref(this, &raw const input),
            change_op_kind::kSignedFloatTruncateOverflowToMin,
            change_op_assumption::kNoOverflow,
            V_Float64::rep,
            V_Word32::rep,
        ))
    }

    #[inline]
    pub unsafe fn Float64ExtractLowWord32(this: *mut Self, input: ConstOrV_Float64_f64) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableChange_V_Float64_Kind_73f6(
            this,
            Self::resolve_ConstOrV_Float64_f64_ref(this, &raw const input),
            change_op_kind::kExtractLowHalf,
            change_op_assumption::kNoAssumption,
            V_Float64::rep,
            V_Word32::rep,
        ))
    }

    #[inline]
    pub unsafe fn Float64ExtractHighWord32(this: *mut Self, input: ConstOrV_Float64_f64) -> V_Word32 {
        V_Word32::new_OpIndex(Self::ReduceIfReachableChange_V_Float64_Kind_73f6(
            this,
            Self::resolve_ConstOrV_Float64_f64_ref(this, &raw const input),
            change_op_kind::kExtractHighHalf,
            change_op_assumption::kNoAssumption,
            V_Float64::rep,
            V_Word32::rep,
        ))
    }

    #[inline]
    pub unsafe fn TagSmi(this: *mut Self, input: ConstOrV_Word32_u32) -> V_Smi {
        let kSmiShiftBits: i32 = kSmiShiftSize + kSmiTagSize;
        // Do shift on 32bit values if Smis are stored in the lower word.
        let shifted = Self::Word32ShiftLeft(
            this,
            ConstOrV_Word32_u32::new_Word32(Self::resolve(this, &raw const input)),
            ConstOrV_Word32_u32::new(kSmiShiftBits as u32),
        );
        Self::BitcastWord32ToSmi(this, shifted)
    }

    #[inline]
    pub unsafe fn UntagSmi(this: *mut Self, input: V_Smi) -> V_Word32 {
        let kSmiShiftBits: i32 = kSmiShiftSize + kSmiTagSize;
        Self::Word32ShiftRightArithmeticShiftOutZeros(
            this,
            ConstOrV_Word32_u32::new_Word32(Self::BitcastSmiToWord32(this, input)),
            ConstOrV_Word32_u32::new(kSmiShiftBits as u32),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_c3da5(
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        kind: LoadOp_Kind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        offset: i32,
        element_size_log2: u8,
    ) -> OpIndex {
        Self::ReduceIfReachableLoad_OpIndex_f8ea(
            this,
            base,
            index,
            kind,
            loaded_rep,
            result_rep,
            offset,
            element_size_log2,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_67247(
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        kind: LoadOp_Kind,
        loaded_rep: MemoryRepresentation,
        offset: i32,
        element_size_log2: u8,
    ) -> OpIndex {
        Self::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_c3da5(
            this,
            base,
            index,
            kind,
            loaded_rep,
            loaded_rep.ToRegisterRepresentation(),
            offset,
            element_size_log2,
        )
    }

    #[inline]
    pub unsafe fn Load(
        this: *mut Self,
        base: OpIndex,
        kind: LoadOp_Kind,
        loaded_rep: MemoryRepresentation,
        offset: i32,
    ) -> OpIndex {
        Self::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_67247(
            this,
            base,
            OptionalOpIndex::new_OpIndex(OpIndex::Invalid()),
            kind,
            loaded_rep,
            offset,
            0,
        )
    }

    #[inline]
    pub unsafe fn LoadOffHeap(this: *mut Self, address: OpIndex, offset: i32, rep: MemoryRepresentation) -> OpIndex {
        Self::Load(this, address, LoadOp_Kind::RawAligned(), rep, offset)
    }

    #[inline]
    pub unsafe fn LoadOffHeap_OptionalOpIndex(
        this: *mut Self,
        address: OpIndex,
        index: OptionalOpIndex,
        offset: i32,
        rep: MemoryRepresentation,
    ) -> OpIndex {
        Self::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_67247(
            this,
            address,
            index,
            LoadOp_Kind::RawAligned(),
            rep,
            offset,
            rep.SizeInBytesLog2(),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_c5c16(
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        value: OpIndex,
        kind: LoadOp_Kind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional_AtomicMemoryOrder,
        offset: i32,
        element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) {
        Self::ReduceIfReachableStore_OpIndex_524e(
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
    pub unsafe fn turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_16b22(
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        value: OpIndex,
        kind: LoadOp_Kind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        offset: i32,
        element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) {
        Self::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_c5c16(
            this,
            base,
            index,
            value,
            kind,
            stored_rep,
            write_barrier,
            optional_AtomicMemoryOrder::new_nullopt_t(nullopt),
            offset,
            element_size_log2,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        );
    }

    #[inline]
    pub unsafe fn Store(
        this: *mut Self,
        base: OpIndex,
        value: OpIndex,
        kind: LoadOp_Kind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        offset: i32,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) {
        Self::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_16b22(
            this,
            base,
            OptionalOpIndex::new_OpIndex(OpIndex::Invalid()),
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
    pub unsafe fn Initialize_SeqTwoByteString(
        this: *mut Self,
        object: *mut Uninitialized_SeqTwoByteString,
        value: OpIndex,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        offset: i32,
    ) {
        Self::Store(
            this,
            Uninitialized_SeqTwoByteString::object(object).base,
            value,
            LoadOp_Kind::Aligned(kTaggedBase),
            stored_rep,
            write_barrier,
            offset,
            true,
            kTrustedPointerNullTag,
        );
    }

    #[inline]
    pub unsafe fn LoadField_Map(this: *mut Self, object: V_Object, access: *const FieldAccess) -> V_Map {
        Self::LoadFieldImpl_Map(this, object.base, access)
    }

    #[inline]
    pub unsafe fn LoadField_Word32(this: *mut Self, object: V_Object, access: *const FieldAccess) -> V_Word32 {
        Self::LoadFieldImpl_Word32(this, object.base, access)
    }

    #[inline]
    pub unsafe fn LoadField_HeapNumber_HeapNumber_Float64(
        this: *mut Self,
        object: V_HeapNumber,
        field: *const FieldAccessTS_HeapNumber_Float64,
    ) -> V_Float64 {
        Self::LoadFieldImpl_Float64(this, object.base, field as *const FieldAccess)
    }

    #[inline]
    pub unsafe fn LoadField_Oddball_b630(
        this: *mut Self,
        object: V_Oddball,
        field: *const FieldAccessTS_Union_HeapNumber_Oddball_Float64,
    ) -> V_Float64 {
        Self::LoadFieldImpl_Float64(this, object.base, field as *const FieldAccess)
    }

    #[inline]
    pub unsafe fn LoadFieldImpl_Map(this: *mut Self, object: OpIndex, access: *const FieldAccess) -> V_Map {
        let mut machine_type = (*access).machine_type;
        if machine_type.IsMapWord() {
            machine_type = MachineType::TaggedPointer();
        }
        let mut rep = MemoryRepresentation::FromMachineType(machine_type);
        let is_external_pointer_handle = Type::Is(&raw const (*access).type_, Type::ExternalPointer());
        if is_external_pointer_handle {
            // Fields in the external pointer table contain a 32-bit handle, not a
            // 64-bit raw pointer.
            rep = MemoryRepresentation::Uint32();
        }
        let mut kind = LoadOp_Kind::Aligned((*access).base_is_tagged);
        if (*access).is_immutable {
            kind = kind.Immutable();
        }
        if *SharedFlag::to_bool_ref(&raw const (*access).shared_base) {
            kind = kind.SharedBase();
        }
        let mut value = V_Map::new_OpIndex(Self::Load(this, object, kind, rep, (*access).offset));
        if is_external_pointer_handle {
            value = V_Map::CastIfNeeded_Word64(Self::LoadExternalPointer(
                this,
                V_Word32::CastIfNeeded_Map(value),
                (*access).external_pointer_tag,
            ));
        }
        if (*access).is_bounded_size_access {
            value = V_Map::CastIfNeeded_Word(Self::ShiftRightLogical(
                this,
                V_Word::new_Word64(V_Word64::CastIfNeeded_Map(value)),
                ConstOrV_Word32_u32::new(kBoundedSizeShift as u32),
                WordRepresentation::WordPtr(),
            ));
        }
        value
    }

    #[inline]
    pub unsafe fn LoadFieldImpl_Float64(this: *mut Self, object: OpIndex, access: *const FieldAccess) -> V_Float64 {
        let mut machine_type = (*access).machine_type;
        if machine_type.IsMapWord() {
            machine_type = MachineType::TaggedPointer();
        }
        let mut rep = MemoryRepresentation::FromMachineType(machine_type);
        let is_external_pointer_handle = Type::Is(&raw const (*access).type_, Type::ExternalPointer());
        if is_external_pointer_handle {
            // Fields in the external pointer table contain a 32-bit handle, not a
            // 64-bit raw pointer.
            rep = MemoryRepresentation::Uint32();
        }
        let mut kind = LoadOp_Kind::Aligned((*access).base_is_tagged);
        if (*access).is_immutable {
            kind = kind.Immutable();
        }
        if *SharedFlag::to_bool_ref(&raw const (*access).shared_base) {
            kind = kind.SharedBase();
        }
        let mut value = V_Float64::new_OpIndex(Self::Load(this, object, kind, rep, (*access).offset));
        if is_external_pointer_handle {
            value = V_Float64::CastIfNeeded_Word64(Self::LoadExternalPointer(
                this,
                V_Word32::CastIfNeeded_Float64(value),
                (*access).external_pointer_tag,
            ));
        }
        if (*access).is_bounded_size_access {
            value = V_Float64::CastIfNeeded_Word(Self::ShiftRightLogical(
                this,
                V_Word::new_Word64(V_Word64::CastIfNeeded_Float64(value)),
                ConstOrV_Word32_u32::new(kBoundedSizeShift as u32),
                WordRepresentation::WordPtr(),
            ));
        }
        value
    }

    #[inline]
    pub unsafe fn LoadFieldImpl_Word32(this: *mut Self, object: OpIndex, access: *const FieldAccess) -> V_Word32 {
        let mut machine_type = (*access).machine_type;
        if machine_type.IsMapWord() {
            machine_type = MachineType::TaggedPointer();
        }
        let mut rep = MemoryRepresentation::FromMachineType(machine_type);
        let is_external_pointer_handle = Type::Is(&raw const (*access).type_, Type::ExternalPointer());
        if is_external_pointer_handle {
            // Fields in the external pointer table contain a 32-bit handle, not a
            // 64-bit raw pointer.
            rep = MemoryRepresentation::Uint32();
        }
        let mut kind = LoadOp_Kind::Aligned((*access).base_is_tagged);
        if (*access).is_immutable {
            kind = kind.Immutable();
        }
        if *SharedFlag::to_bool_ref(&raw const (*access).shared_base) {
            kind = kind.SharedBase();
        }
        let mut value = V_Word32::new_OpIndex(Self::Load(this, object, kind, rep, (*access).offset));
        if is_external_pointer_handle {
            value = V_Word32::CastIfNeeded_Word64(Self::LoadExternalPointer(
                this,
                V_Word32::CastIfNeeded_Word32(value),
                (*access).external_pointer_tag,
            ));
        }
        if (*access).is_bounded_size_access {
            value = V_Word32::CastIfNeeded_Word(Self::ShiftRightLogical(
                this,
                V_Word::new_Word64(V_Word64::CastIfNeeded_Word32(value)),
                ConstOrV_Word32_u32::new(kBoundedSizeShift as u32),
                WordRepresentation::WordPtr(),
            ));
        }
        value
    }

    // Helpers to read the most common fields.
    // TODO(nicohartmann@): Strengthen this to `V<HeapObject>`.
    #[inline]
    pub unsafe fn LoadMapField(this: *mut Self, object: V_Object, shared_base: SharedFlag) -> V_Map {
        Self::LoadField_Map(this, object, &AccessBuilder::ForMap(kMapWriteBarrier, shared_base))
    }

    #[inline]
    pub unsafe fn LoadInstanceTypeField(this: *mut Self, map: V_Map) -> V_Word32 {
        Self::LoadField_Word32(this, V_Object::new_Map(map), &AccessBuilder::ForMapInstanceType())
    }

    #[inline]
    pub unsafe fn LoadHeapNumberValue(this: *mut Self, heap_number: V_HeapNumber) -> V_Float64 {
        Self::LoadField_HeapNumber_HeapNumber_Float64(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            heap_number,
            &AccessBuilderTS::ForHeapNumberValue(),
        )
    }

    #[inline]
    pub unsafe fn InitializeField_SeqTwoByteString_Name_Word32(
        this: *mut Self,
        object: *mut Uninitialized_SeqTwoByteString,
        access: *const FieldAccessTS_Name_Word32,
        value: ConstOrV_Word32_u32,
    ) {
        Self::StoreFieldImpl_SeqTwoByteString(
            this,
            Uninitialized_SeqTwoByteString::object(object),
            access as *const FieldAccess,
            V_Any::new_Word32(Self::resolve(this, &raw const value)),
            true,
        );
    }

    #[inline]
    pub unsafe fn InitializeField_SeqTwoByteString_Object_Map(
        this: *mut Self,
        object: *mut Uninitialized_SeqTwoByteString,
        access: *const FieldAccessTS_Object_Map,
        value: V_Map,
    ) {
        Self::StoreFieldImpl_SeqTwoByteString(
            this,
            Uninitialized_SeqTwoByteString::object(object),
            access as *const FieldAccess,
            V_Any::new_Map(Self::resolve_Map(this, value)),
            true,
        );
    }

    #[inline]
    pub unsafe fn InitializeField_SeqTwoByteString_String__Word32(
        this: *mut Self,
        object: *mut Uninitialized_SeqTwoByteString,
        access: *const FieldAccessTS_String__Word32,
        value: ConstOrV_Word32_u32,
    ) {
        Self::StoreFieldImpl_SeqTwoByteString(
            this,
            Uninitialized_SeqTwoByteString::object(object),
            access as *const FieldAccess,
            V_Any::new_Word32(Self::resolve(this, &raw const value)),
            true,
        );
    }

    // TODO(nicohartmann): Remove `InitializeField` once fully transitioned to
    // `FieldAccess`.
    #[inline]
    pub unsafe fn InitializeField_FreshlyAllocatedBigInt(
        this: *mut Self,
        object: *mut Uninitialized_FreshlyAllocatedBigInt,
        access: *const FieldAccess,
        value: V_Any,
    ) {
        Self::StoreFieldImpl_FreshlyAllocatedBigInt(
            this,
            Uninitialized_FreshlyAllocatedBigInt::object(object),
            access,
            value,
            true,
        );
    }

    #[inline]
    pub unsafe fn InitializeField_HeapNumber(
        this: *mut Self,
        object: *mut Uninitialized_HeapNumber,
        access: *const FieldAccess,
        value: V_Any,
    ) {
        Self::StoreFieldImpl_HeapNumber(this, Uninitialized_HeapNumber::object(object), access, value, true);
    }

    #[inline]
    pub unsafe fn StoreFieldImpl_FreshlyAllocatedBigInt(
        this: *mut Self,
        object: V_FreshlyAllocatedBigInt,
        access: *const FieldAccess,
        mut value: V_Any,
        maybe_initializing_or_transitioning: bool,
    ) {
        if (*access).is_bounded_size_access {
            value = V_Any::new_Word(Self::ShiftLeft(
                this,
                V_Word::new_Word64(V_Word64::Cast_Any(value)),
                ConstOrV_Word32_u32::new(kBoundedSizeShift as u32),
                WordRepresentation::WordPtr(),
            ));
        }
        let kind = LoadOp_Kind::Aligned((*access).base_is_tagged);
        let mut machine_type = (*access).machine_type;
        if machine_type.IsMapWord() {
            machine_type = MachineType::TaggedPointer();
        }
        let rep = MemoryRepresentation::FromMachineType(machine_type);
        Self::Store(
            this,
            object.base,
            value.base,
            kind,
            rep,
            (*access).write_barrier_kind,
            (*access).offset,
            maybe_initializing_or_transitioning,
            kTrustedPointerNullTag,
        );
    }

    #[inline]
    pub unsafe fn StoreFieldImpl_HeapNumber(
        this: *mut Self,
        object: V_HeapNumber,
        access: *const FieldAccess,
        mut value: V_Any,
        maybe_initializing_or_transitioning: bool,
    ) {
        if (*access).is_bounded_size_access {
            value = V_Any::new_Word(Self::ShiftLeft(
                this,
                V_Word::new_Word64(V_Word64::Cast_Any(value)),
                ConstOrV_Word32_u32::new(kBoundedSizeShift as u32),
                WordRepresentation::WordPtr(),
            ));
        }
        let kind = LoadOp_Kind::Aligned((*access).base_is_tagged);
        let mut machine_type = (*access).machine_type;
        if machine_type.IsMapWord() {
            machine_type = MachineType::TaggedPointer();
        }
        let rep = MemoryRepresentation::FromMachineType(machine_type);
        Self::Store(
            this,
            object.base,
            value.base,
            kind,
            rep,
            (*access).write_barrier_kind,
            (*access).offset,
            maybe_initializing_or_transitioning,
            kTrustedPointerNullTag,
        );
    }

    #[inline]
    pub unsafe fn StoreFieldImpl_SeqTwoByteString(
        this: *mut Self,
        object: V_SeqTwoByteString,
        access: *const FieldAccess,
        mut value: V_Any,
        maybe_initializing_or_transitioning: bool,
    ) {
        if (*access).is_bounded_size_access {
            value = V_Any::new_Word(Self::ShiftLeft(
                this,
                V_Word::new_Word64(V_Word64::Cast_Any(value)),
                ConstOrV_Word32_u32::new(kBoundedSizeShift as u32),
                WordRepresentation::WordPtr(),
            ));
        }
        let kind = LoadOp_Kind::Aligned((*access).base_is_tagged);
        let mut machine_type = (*access).machine_type;
        if machine_type.IsMapWord() {
            machine_type = MachineType::TaggedPointer();
        }
        let rep = MemoryRepresentation::FromMachineType(machine_type);
        Self::Store(
            this,
            object.base,
            value.base,
            kind,
            rep,
            (*access).write_barrier_kind,
            (*access).offset,
            maybe_initializing_or_transitioning,
            kTrustedPointerNullTag,
        );
    }

    #[inline]
    pub unsafe fn InitializeElement_SeqTwoByteString_Word32(
        this: *mut Self,
        object: *mut Uninitialized_SeqTwoByteString,
        access: *const ElementAccessTS_SeqTwoByteString_Word32,
        index: ConstOrV_Word64_usize,
        value: V_Word32,
    ) {
        Self::StoreElement_SeqTwoByteString(
            this,
            Uninitialized_SeqTwoByteString::object(object),
            access as *const ElementAccess,
            index,
            V_Any::new_Word32(value),
            (*access).is_array_buffer_load,
            true,
        );
    }

    #[inline]
    pub unsafe fn Allocate_FreshlyAllocatedBigInt(
        this: *mut Self,
        size: ConstOrV_Word64_usize,
        type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> Uninitialized_FreshlyAllocatedBigInt {
        (*this).in_object_initialization_ = true;
        Uninitialized_FreshlyAllocatedBigInt::new(V_FreshlyAllocatedBigInt::new_OpIndex(
            Self::ReduceIfReachableAllocate_V_Word64_79c6(
                this,
                Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const size),
                type_,
                alignment,
            ),
        ))
    }

    #[inline]
    pub unsafe fn Allocate_HeapNumber(
        this: *mut Self,
        size: ConstOrV_Word64_usize,
        type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> Uninitialized_HeapNumber {
        (*this).in_object_initialization_ = true;
        Uninitialized_HeapNumber::new(V_HeapNumber::new_OpIndex(Self::ReduceIfReachableAllocate_V_Word64_79c6(
            this,
            Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const size),
            type_,
            alignment,
        )))
    }

    #[inline]
    pub unsafe fn Allocate_SeqTwoByteString(
        this: *mut Self,
        size: ConstOrV_Word64_usize,
        type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> Uninitialized_SeqTwoByteString {
        (*this).in_object_initialization_ = true;
        Uninitialized_SeqTwoByteString::new(V_SeqTwoByteString::new_OpIndex(
            Self::ReduceIfReachableAllocate_V_Word64_79c6(
                this,
                Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const size),
                type_,
                alignment,
            ),
        ))
    }

    #[inline]
    pub unsafe fn FinishInitialization_FreshlyAllocatedBigInt(
        this: *mut Self,
        uninitialized: *mut Uninitialized_FreshlyAllocatedBigInt,
    ) -> V_FreshlyAllocatedBigInt {
        (*this).in_object_initialization_ = false;
        Uninitialized_FreshlyAllocatedBigInt::ReleaseObject(uninitialized)
    }

    #[inline]
    pub unsafe fn FinishInitialization_HeapNumber(
        this: *mut Self,
        uninitialized: *mut Uninitialized_HeapNumber,
    ) -> V_HeapNumber {
        (*this).in_object_initialization_ = false;
        Uninitialized_HeapNumber::ReleaseObject(uninitialized)
    }

    #[inline]
    pub unsafe fn FinishInitialization_SeqTwoByteString(
        this: *mut Self,
        uninitialized: *mut Uninitialized_SeqTwoByteString,
    ) -> V_SeqTwoByteString {
        (*this).in_object_initialization_ = false;
        Uninitialized_SeqTwoByteString::ReleaseObject(uninitialized)
    }

    #[inline]
    pub unsafe fn AllocateHeapNumberWithValue(
        this: *mut Self,
        value: V_Float64,
        factory: *mut Factory,
    ) -> V_HeapNumber {
        let mut result = Self::Allocate_HeapNumber(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            ConstOrV_Word64_usize::new_Word64(Self::IntPtrConstant(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                size_of::<HeapNumber>() as isize,
            )),
            allocation_type::kYoung,
            kTaggedAligned,
        );
        Self::InitializeField_HeapNumber(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &raw mut result,
            &AccessBuilder::ForMap(kMapWriteBarrier, SharedFlag::base_new_bool_ref_758fd(false)),
            V_Any::new_Map(Self::HeapConstant_Map(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                FactoryBase_Factory::heap_number_map(factory as *mut FactoryBase_Factory),
            )),
        );
        Self::InitializeField_HeapNumber(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &raw mut result,
            &AccessBuilder::ForHeapNumberValue(),
            V_Any::new_Float64(value),
        );
        Self::FinishInitialization_HeapNumber(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &raw mut result,
        )
    }

    #[inline]
    pub unsafe fn LoadExternalPointer(this: *mut Self, handle: V_Word32, tag: ExternalPointerTag) -> V_Word64 {
        V_Word64::new_OpIndex(Self::ReduceIfReachableLoadExternalPointer_V_Word32_ExternalPointerTag(this, handle, tag))
    }

    #[inline]
    pub unsafe fn ParentFramePointer(this: *mut Self) -> V_Word64 {
        V_Word64::new_OpIndex(Self::ReduceIfReachableFrameConstant_Kind(
            this,
            frame_constant_op_kind::kParentFramePointer,
        ))
    }

    #[inline]
    pub unsafe fn LoadRootRegister(this: *mut Self) -> OpIndex { Self::ReduceIfReachableLoadRootRegister(this) }

    #[inline]
    pub unsafe fn Unreachable(this: *mut Self) -> V_None_ {
        Self::ReduceIfReachableUnreachable(this);
        V_None_::Invalid()
    }

    #[inline]
    pub unsafe fn Parameter(
        this: *mut Self,
        index: i32,
        rep: RegisterRepresentation,
        debug_name: *const i8,
    ) -> OpIndex {
        // Parameter indices might be negative.
        let cache_location: i32 = index.wrapping_sub(kMinParameterIndex);
        if cache_location as usize >= SmallVector_OpIndex_16::size(&raw const (*this).cached_parameters_) {
            SmallVector_OpIndex_16::resize_OpIndex_ref(
                &raw mut (*this).cached_parameters_,
                cache_location.wrapping_add(1) as usize,
                &OpIndex::new(),
            );
        }
        let cached_param: *mut OpIndex =
            SmallVector_OpIndex_16::op_index(&raw mut (*this).cached_parameters_, cache_location as usize);
        if !(*cached_param).valid() {
            // Note: When in unreachable code, this will return OpIndex::Invalid, so
            // the cached state is unchanged.
            *cached_param = Self::ReduceIfReachableParameter_i32_8f0d(this, index, rep, debug_name);
        }
        *cached_param
    }

    #[inline]
    pub unsafe fn Parameter_BytecodeArray(this: *mut Self, index: i32, debug_name: *const i8) -> V_BytecodeArray {
        V_BytecodeArray::new_OpIndex(Self::Parameter(this, index, V_BytecodeArray::rep, debug_name))
    }

    #[inline]
    pub unsafe fn Parameter_Object(this: *mut Self, index: i32, debug_name: *const i8) -> V_Object {
        V_Object::new_OpIndex(Self::Parameter(this, index, V_Object::rep, debug_name))
    }

    #[inline]
    pub unsafe fn Parameter_Word64(this: *mut Self, index: i32, debug_name: *const i8) -> V_Word64 {
        V_Word64::new_OpIndex(Self::Parameter(this, index, V_Word64::rep.base, debug_name))
    }

    #[inline]
    pub unsafe fn Call_AnyOrNone(
        this: *mut Self,
        callee: V_CallTarget,
        frame_state: OptionalV_LazyFrameState,
        arguments: Vector_const_OpIndex,
        descriptor: *const TSCallDescriptor,
        effects: OpEffects,
    ) -> V_AnyOrNone {
        V_AnyOrNone::new_OpIndex(Self::ReduceIfReachableCall_V_CallTarget_d7c8(
            this,
            callee,
            frame_state,
            arguments,
            descriptor,
            effects,
        ))
    }

    #[inline]
    pub unsafe fn CallBuiltin_NonNumberToNumeric(
        this: *mut Self,
        frame_state: OptionalV_LazyFrameState,
        context: V_Context,
        args: *const builtin_NonNumberToNumeric_Arguments,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V_Numeric {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V_Numeric::Invalid();
        }
        let compiling_builtins: bool =
            PipelineData::pipeline_kind(Assembler_e670::data(Self::Asm(this))) == turboshaft_pipeline_kind::kTSABuiltin;
        rt::large!(arguments, SmallVector_OpIndex_8);
        CallDescriptorBuilder::turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_af725(arguments, args);
        let _arguments = rt::guard(arguments);
        SmallVector_OpIndex_8::push_back(arguments, context.base);
        let isolate = PipelineData::isolate(Assembler_e670::data(Self::Asm(this)));
        V_Numeric::CastIfNeeded_Any(Self::CallBuiltinImpl(
            this,
            isolate,
            builtin_NonNumberToNumeric::kFunction,
            frame_state,
            VectorOf_SmallVector_OpIndex_8_ref(arguments).to_Vector_const_OpIndex_OpIndex(),
            builtin_Descriptor_NonNumberToNumeric::Create(
                stub_call_mode::kCallCodeObject,
                Graph::graph_zone(Assembler_e670::output_graph(Self::Asm(this))),
                lazy_deopt_on_throw,
                !compiling_builtins,
            ),
            builtin_NonNumberToNumeric::kEffects,
        ))
    }

    #[inline]
    pub unsafe fn CallRuntimeImpl_BigIntUnaryOp(
        this: *mut Self,
        frame_state: OptionalV_LazyFrameState,
        context: V_Context,
        args: *const runtime_BigIntUnaryOp_Arguments,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V_BigInt {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V_BigInt::Invalid();
        }
        let result_size = (*Runtime::FunctionForId(runtime_BigIntUnaryOp::kFunction)).result_size as i32;
        let compiling_builtins: bool =
            PipelineData::pipeline_kind(Assembler_e670::data(Self::Asm(this))) == turboshaft_pipeline_kind::kTSABuiltin;
        rt::large!(arguments, SmallVector_OpIndex_8);
        CallDescriptorBuilder::turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_a8d28(arguments, args);
        let _arguments = rt::guard(arguments);
        let actual_argument_count = SmallVector_OpIndex_8::size(arguments);
        SmallVector_OpIndex_8::push_back(
            arguments,
            Self::ExternalConstant(this, ExternalReference::Create(runtime_BigIntUnaryOp::kFunction)),
        );
        SmallVector_OpIndex_8::push_back(arguments, Self::Word32Constant(this, actual_argument_count as i32).base);
        SmallVector_OpIndex_8::push_back(arguments, context.base);
        let isolate = PipelineData::isolate(Assembler_e670::data(Self::Asm(this)));
        let desc = runtime_Descriptor_BigIntUnaryOp::Create(
            actual_argument_count,
            Graph::graph_zone(Assembler_e670::output_graph(Self::Asm(this))),
            lazy_deopt_on_throw,
            !compiling_builtins,
        );
        V_BigInt::CastIfNeeded_AnyOrNone(Self::Call_AnyOrNone(
            this,
            V_CallTarget::new_Code(Self::CEntryStubConstant(this, isolate, result_size, argv_mode::kStack, false)),
            frame_state,
            VectorOf_SmallVector_OpIndex_8_ref(arguments).to_Vector_const_OpIndex_OpIndex(),
            desc,
            runtime_Descriptor_BigIntUnaryOp::kEffects,
        ))
    }

    #[inline]
    pub unsafe fn CallRuntimeImpl_ReThrow(
        this: *mut Self,
        frame_state: OptionalV_LazyFrameState,
        context: V_Context,
        args: *const runtime_ReThrow_Arguments,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V_Any {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V_Any::Invalid();
        }
        let result_size = (*Runtime::FunctionForId(runtime_ReThrow::kFunction)).result_size as i32;
        let compiling_builtins: bool =
            PipelineData::pipeline_kind(Assembler_e670::data(Self::Asm(this))) == turboshaft_pipeline_kind::kTSABuiltin;
        rt::large!(arguments, SmallVector_OpIndex_8);
        CallDescriptorBuilder::turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_ac1a4(arguments, args);
        let _arguments = rt::guard(arguments);
        let actual_argument_count = SmallVector_OpIndex_8::size(arguments);
        SmallVector_OpIndex_8::push_back(
            arguments,
            Self::ExternalConstant(this, ExternalReference::Create(runtime_ReThrow::kFunction)),
        );
        SmallVector_OpIndex_8::push_back(arguments, Self::Word32Constant(this, actual_argument_count as i32).base);
        SmallVector_OpIndex_8::push_back(arguments, context.base);
        let isolate = PipelineData::isolate(Assembler_e670::data(Self::Asm(this)));
        let desc = runtime_Descriptor_ReThrow::Create(
            actual_argument_count,
            Graph::graph_zone(Assembler_e670::output_graph(Self::Asm(this))),
            lazy_deopt_on_throw,
            !compiling_builtins,
        );
        V_Any::CastIfNeeded_AnyOrNone(Self::Call_AnyOrNone(
            this,
            V_CallTarget::new_Code(Self::CEntryStubConstant(this, isolate, result_size, argv_mode::kStack, false)),
            frame_state,
            VectorOf_SmallVector_OpIndex_8_ref(arguments).to_Vector_const_OpIndex_OpIndex(),
            desc,
            runtime_Descriptor_ReThrow::kEffects,
        ))
    }

    #[inline]
    pub unsafe fn CallRuntime_BigIntUnaryOp(
        this: *mut Self,
        context: V_Context,
        args: *const runtime_BigIntUnaryOp_Arguments,
    ) -> V_BigInt {
        Self::CallRuntimeImpl_BigIntUnaryOp(
            this,
            OptionalV_LazyFrameState::Nullopt(),
            context,
            args,
            LazyDeoptOnThrow::new(false),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_ReThrow(
        this: *mut Self,
        context: V_Context,
        args: *const runtime_ReThrow_Arguments,
    ) -> V_Any {
        Self::CallRuntimeImpl_ReThrow(
            this,
            OptionalV_LazyFrameState::Nullopt(),
            context,
            args,
            LazyDeoptOnThrow::new(false),
        )
    }

    #[inline]
    pub unsafe fn CallBuiltinImpl(
        this: *mut Self,
        isolate: *mut Isolate,
        builtin: Builtin,
        frame_state: OptionalV_LazyFrameState,
        arguments: Vector_const_OpIndex,
        desc: *const TSCallDescriptor,
        effects: OpEffects,
    ) -> V_Any {
        let callable = Builtins::CallableFor(isolate, builtin);
        V_Any::new_AnyOrNone(Self::Call_AnyOrNone(
            this,
            V_CallTarget::new_Code(Self::HeapConstant_Code(this, callable.code())),
            frame_state,
            arguments,
            desc,
            effects,
        ))
    }

    #[inline]
    pub unsafe fn TailCall(
        this: *mut Self,
        callee: V_CallTarget,
        arguments: Vector_const_OpIndex,
        descriptor: *const TSCallDescriptor,
    ) {
        Self::ReduceIfReachableTailCall_V_CallTarget_b9a3(this, callee, arguments, descriptor);
    }

    #[inline]
    pub unsafe fn FrameState_AnyFrameState(
        this: *mut Self,
        inputs: Vector_const_OpIndex,
        inlined: bool,
        data: *const FrameStateData,
    ) -> V_AnyFrameState {
        V_AnyFrameState::Cast(Self::ReduceIfReachableFrameState_d130(this, inputs, inlined, data))
    }

    #[inline]
    pub unsafe fn Phi(this: *mut Self, inputs: Vector_const_OpIndex, rep: RegisterRepresentation) -> OpIndex {
        Self::ReduceIfReachablePhi_24b6(this, inputs, rep)
    }

    #[inline]
    pub unsafe fn Phi_BigInt(this: *mut Self, inputs: *const Vector_V_BigInt) -> V_BigInt {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V_BigInt::new_OpIndex(OpIndex::Invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        V_BigInt::new_OpIndex(Self::Phi(
            this,
            VectorOf_OpIndex_OpIndex_ptr(inputs_begin, (*inputs).length() as usize).to_Vector_const_OpIndex_OpIndex(),
            V_BigInt::rep,
        ))
    }

    #[inline]
    pub unsafe fn Phi_Boolean(this: *mut Self, inputs: *const Vector_V_Boolean) -> V_Boolean {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V_Boolean::new_OpIndex(OpIndex::Invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        V_Boolean::new_OpIndex(Self::Phi(
            this,
            VectorOf_OpIndex_OpIndex_ptr(inputs_begin, (*inputs).length() as usize).to_Vector_const_OpIndex_OpIndex(),
            V_Boolean::rep,
        ))
    }

    #[inline]
    pub unsafe fn Phi_Object(this: *mut Self, inputs: *const Vector_V_Object) -> V_Object {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V_Object::new_OpIndex(OpIndex::Invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        V_Object::new_OpIndex(Self::Phi(
            this,
            VectorOf_OpIndex_OpIndex_ptr(inputs_begin, (*inputs).length() as usize).to_Vector_const_OpIndex_OpIndex(),
            V_Object::rep,
        ))
    }

    #[inline]
    pub unsafe fn Phi_String_(this: *mut Self, inputs: *const Vector_V_String_) -> V_String_ {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V_String_::new_OpIndex(OpIndex::Invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        V_String_::new_OpIndex(Self::Phi(
            this,
            VectorOf_OpIndex_OpIndex_ptr(inputs_begin, (*inputs).length() as usize).to_Vector_const_OpIndex_OpIndex(),
            V_String_::rep,
        ))
    }

    #[inline]
    pub unsafe fn Phi_Union_HeapNumber_Undefined(
        this: *mut Self,
        inputs: *const Vector_V_Union_HeapNumber_Undefined,
    ) -> V_Union_HeapNumber_Undefined {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V_Union_HeapNumber_Undefined::new_OpIndex(OpIndex::Invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        V_Union_HeapNumber_Undefined::new_OpIndex(Self::Phi(
            this,
            VectorOf_OpIndex_OpIndex_ptr(inputs_begin, (*inputs).length() as usize).to_Vector_const_OpIndex_OpIndex(),
            V_Union_HeapNumber_Undefined::rep,
        ))
    }

    #[inline]
    pub unsafe fn Phi_Number(this: *mut Self, inputs: *const Vector_V_Number) -> V_Number {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V_Number::new_OpIndex(OpIndex::Invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        V_Number::new_OpIndex(Self::Phi(
            this,
            VectorOf_OpIndex_OpIndex_ptr(inputs_begin, (*inputs).length() as usize).to_Vector_const_OpIndex_OpIndex(),
            V_Number::rep,
        ))
    }

    #[inline]
    pub unsafe fn Phi_Float64(this: *mut Self, inputs: *const Vector_V_Float64) -> V_Float64 {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V_Float64::new_OpIndex(OpIndex::Invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        V_Float64::new_OpIndex(Self::Phi(
            this,
            VectorOf_OpIndex_OpIndex_ptr(inputs_begin, (*inputs).length() as usize).to_Vector_const_OpIndex_OpIndex(),
            V_Float64::rep.base,
        ))
    }

    #[inline]
    pub unsafe fn Phi_Word32(this: *mut Self, inputs: *const Vector_V_Word32) -> V_Word32 {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V_Word32::new_OpIndex(OpIndex::Invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        V_Word32::new_OpIndex(Self::Phi(
            this,
            VectorOf_OpIndex_OpIndex_ptr(inputs_begin, (*inputs).length() as usize).to_Vector_const_OpIndex_OpIndex(),
            V_Word32::rep.base,
        ))
    }

    #[inline]
    pub unsafe fn PendingLoopPhi(this: *mut Self, first: OpIndex, rep: RegisterRepresentation) -> OpIndex {
        Self::ReduceIfReachablePendingLoopPhi_OpIndex_RegisterRepresentation(this, first, rep)
    }

    #[inline]
    pub unsafe fn MakeTuple(this: *mut Self, indices: Vector_const_V_Any) -> V_Any {
        V_Any::new_OpIndex(Self::ReduceIfReachableMakeTuple_Vector_const_V_Any(this, indices))
    }

    #[inline]
    pub unsafe fn Projection(this: *mut Self, tuple: V_Any, index: u16, rep: RegisterRepresentation) -> V_Any {
        V_Any::new_OpIndex(Self::ReduceIfReachableProjection_V_Any_u16_RegisterRepresentation(this, tuple, index, rep))
    }

    #[inline]
    pub unsafe fn Projection_0_Word32_Word32(this: *mut Self, tuple: V_Word32Pair) -> V_Word32 {
        V_Word32::CastIfNeeded_Any(Self::Projection(this, V_Any::new_Word32Pair(tuple), 0, V_Word32::rep.base))
    }

    #[inline]
    pub unsafe fn Projection_1_Word32_Word32(this: *mut Self, tuple: V_Word32Pair) -> V_Word32 {
        V_Word32::CastIfNeeded_Any(Self::Projection(this, V_Any::new_Word32Pair(tuple), 1, V_Word32::rep.base))
    }

    // CatchBlockBegin should always be the 1st operation of a catch handler, and
    // returns the value of the exception that was caught. Because of split-edge
    // form, catch handlers cannot have multiple predecessors (since their
    // predecessors always end with CheckException, which has 2 successors). As
    // such, when multiple CheckException go to the same catch handler,
    // Assembler::AddPredecessor and Assembler::SplitEdge take care of introducing
    // additional intermediate catch handlers, which are then wired to the
    // original catch handler. When calling `__ CatchBlockBegin` at the begining
    // of the original catch handler, a Phi of the CatchBlockBegin of the
    // predecessors is emitted instead. Here is an example:
    //
    // Initial graph:
    //
    //                   + B1 ----------------+
    //                   | ...                |
    //                   | 1: CallOp(...)     |
    //                   | 2: CheckException  |
    //                   +--------------------+
    //                     /              \
    //                    /                \
    //                   /                  \
    //     + B2 ----------------+        + B3 ----------------+
    //     | 3: DidntThrow(1)   |        | 4: CatchBlockBegin |
    //     |  ...               |        | 5: SomeOp(4)       |
    //     |  ...               |        | ...                |
    //     +--------------------+        +--------------------+
    //                   \                  /
    //                    \                /
    //                     \              /
    //                   + B4 ----------------+
    //                   | 6: Phi(3, 4)       |
    //                   |  ...               |
    //                   +--------------------+
    //
    //
    // Let's say that we lower the CallOp to 2 throwing calls. We'll thus get:
    //
    //
    //                             + B1 ----------------+
    //                             | ...                |
    //                             | 1: CallOp(...)     |
    //                             | 2: CheckException  |
    //                             +--------------------+
    //                               /              \
    //                              /                \
    //                             /                  \
    //               + B2 ----------------+        + B4 ----------------+
    //               | 3: DidntThrow(1)   |        | 7: CatchBlockBegin |
    //               | 4: CallOp(...)     |        | 8: Goto(B6)        |
    //               | 5: CheckException  |        +--------------------+
    //               +--------------------+                        \
    //                   /              \                           \
    //                  /                \                           \
    //                 /                  \                           \
    //     + B3 ----------------+        + B5 ----------------+       |
    //     | 6: DidntThrow(4)   |        | 9: CatchBlockBegin |       |
    //     |  ...               |        | 10: Goto(B6)       |       |
    //     |  ...               |        +--------------------+       |
    //     +--------------------+                   \                 |
    //                    \                          \                |
    //                     \                          \               |
    //                      \                      + B6 ----------------+
    //                       \                     | 11: Phi(7, 9)      |
    //                        \                    | 12: SomeOp(11)     |
    //                         \                   | ...                |
    //                          \                  +--------------------+
    //                           \                     /
    //                            \                   /
    //                             \                 /
    //                           + B7 ----------------+
    //                           | 6: Phi(6, 11)      |
    //                           |  ...               |
    //                           +--------------------+
    //
    // Note B6 in the output graph corresponds to B3 in the input graph and that
    // `11: Phi(7, 9)` was emitted when calling `CatchBlockBegin` in order to map
    // `4: CatchBlockBegin` from the input graph.
    //
    // Besides AddPredecessor and SplitEdge in Assembler, most of the machinery to
    // make this work is in ReducerBase (in particular,
    // `REDUCE(CatchBlockBegin)`, `REDUCE(Call)`, `REDUCE(CheckException)` and
    // `CatchIfInCatchScope`).
    #[inline]
    pub unsafe fn CatchBlockBegin(this: *mut Self) -> V_Object {
        V_Object::new_OpIndex(Self::ReduceIfReachableCatchBlockBegin(this))
    }

    #[inline]
    pub unsafe fn Goto(this: *mut Self, destination: *mut Block) {
        let is_backedge = Block::IsBound(destination);
        Self::Goto_bool(this, destination, is_backedge);
    }

    #[inline]
    pub unsafe fn Goto_bool(this: *mut Self, destination: *mut Block, is_backedge: bool) {
        Self::ReduceIfReachableGoto_Block_ptr_bool(this, destination, is_backedge);
    }

    #[inline]
    pub unsafe fn Branch_V_Word32(
        this: *mut Self,
        condition: V_Word32,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) {
        Self::ReduceIfReachableBranch_V_Word32_297b(this, condition, if_true, if_false, hint);
    }

    #[inline]
    pub unsafe fn Branch(this: *mut Self, condition: ConditionWithHint, if_true: *mut Block, if_false: *mut Block) {
        Self::Branch_V_Word32(this, condition.condition(), if_true, if_false, condition.hint());
    }

    // Return `true` if the control flow after the conditional jump is reachable.
    #[inline]
    pub unsafe fn GotoIf(
        this: *mut Self,
        condition: V_Word32,
        if_true: *mut Block,
        hint: BranchHint,
    ) -> ConditionalGotoStatus {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            // What we return here should not matter.
            return kBranch;
        }
        let if_false = Assembler_e670::NewBlock(Self::Asm(this));
        Self::BranchAndBind(this, condition, if_true, if_false, hint, if_false)
    }

    // Return `true` if the control flow after the conditional jump is reachable.
    #[inline]
    pub unsafe fn GotoIfNot(
        this: *mut Self,
        condition: V_Word32,
        if_false: *mut Block,
        hint: BranchHint,
    ) -> ConditionalGotoStatus {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            // What we return here should not matter.
            return kBranch;
        }
        let if_true = Assembler_e670::NewBlock(Self::Asm(this));
        Self::BranchAndBind(this, condition, if_true, if_false, hint, if_true)
    }

    #[inline]
    pub unsafe fn Comment(this: *mut Self, message: *const i8) {
        Self::ReduceIfReachableComment_const_i8_ptr(this, message);
    }

    #[inline]
    pub unsafe fn Comment_string_ref(this: *mut Self, message: *const string) {
        let length: usize = string::length(message).wrapping_add(1);
        let zone_buffer = Zone::AllocateArray_i8_i8_array(
            ZoneWithName_compilation_zone::op_arrow(PipelineData::compilation_zone(Assembler_e670::data(Self::Asm(
                this,
            )))),
            length,
        );
        MemCopy(zone_buffer as *mut rt::c_void, string::c_str(message) as *const rt::c_void, length);
        Self::Comment(this, zone_buffer);
    }

    #[inline]
    pub unsafe fn CodeComment(this: *mut Self, message: CodeAssembler_MessageWithSourceLocation) {
        if !FlagValues::code_comments.to_bool() {
            return;
        }
        rt::large!(s, ostringstream);
        ostringstream::ctor(s);
        let _s = rt::guard(s);
        {
            let unused_tmp_array_for_use_macro: [Use; 1] =
                [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(s as *mut ostream, message.message))];
        }
        if message.loc.to_bool() {
            {
                rt::temp!(t_1, string);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(s as *mut ostream, c" - ".as_ptr()),
                    {
                        SourceLocation::ToString(t_1.p(), &raw const message.loc);
                        t_1.live()
                    },
                )
            };
        }
        {
            rt::temp!(t_2, string);
            ostringstream::str_(t_2.p(), s);
            Self::Comment_string_ref(this, t_2.live());
        }
    }

    #[inline]
    pub unsafe fn LoadRoot_20(this: *mut Self) -> V_Map {
        let isolate = PipelineData::isolate(Assembler_e670::data(Self::Asm(this)));
        if RootsTable::IsImmortalImmovable(20) {
            if !isolate.is_null() {
                let root = Isolate::root_handle(isolate, 20);
                let is_smi = IsSmi_Tagged_Object(root.op_deref());
                // For Root types that could be a smi, emit a smi constant if the actual
                // value can be stored in a smi.
                rt::check!(!is_smi, V8_Fatal, c"!is_smi");
                return Self::HeapConstantMaybeHole_Map(
                    this,
                    Cast_Map_Object_Handle(root, SourceLocation::CurrentIfDebug()),
                );
            }
            V_Map::new_OpIndex(Self::Load(
                this,
                Self::LoadRootRegister(this),
                LoadOp_Kind::RawAligned().Immutable(),
                MemoryRepresentation::AnyUncompressedTagged(),
                IsolateData::root_slot_offset(20),
            ))
        } else {
            V_Map::new_OpIndex(Self::Load(
                this,
                Self::LoadRootRegister(this),
                LoadOp_Kind::RawAligned(),
                MemoryRepresentation::AnyUncompressedTagged(),
                IsolateData::root_slot_offset(20),
            ))
        }
    }

    #[inline]
    pub unsafe fn LoadRoot_127(this: *mut Self) -> V_Map {
        let isolate = PipelineData::isolate(Assembler_e670::data(Self::Asm(this)));
        if RootsTable::IsImmortalImmovable(127) {
            if !isolate.is_null() {
                let root = Isolate::root_handle(isolate, 127);
                let is_smi = IsSmi_Tagged_Object(root.op_deref());
                // For Root types that could be a smi, emit a smi constant if the actual
                // value can be stored in a smi.
                rt::check!(!is_smi, V8_Fatal, c"!is_smi");
                return Self::HeapConstantMaybeHole_Map(
                    this,
                    Cast_Map_Object_Handle(root, SourceLocation::CurrentIfDebug()),
                );
            }
            V_Map::new_OpIndex(Self::Load(
                this,
                Self::LoadRootRegister(this),
                LoadOp_Kind::RawAligned().Immutable(),
                MemoryRepresentation::AnyUncompressedTagged(),
                IsolateData::root_slot_offset(127),
            ))
        } else {
            V_Map::new_OpIndex(Self::Load(
                this,
                Self::LoadRootRegister(this),
                LoadOp_Kind::RawAligned(),
                MemoryRepresentation::AnyUncompressedTagged(),
                IsolateData::root_slot_offset(127),
            ))
        }
    }

    #[inline]
    pub unsafe fn LoadRoot_0(this: *mut Self) -> V_Undefined {
        let isolate = PipelineData::isolate(Assembler_e670::data(Self::Asm(this)));
        if RootsTable::IsImmortalImmovable(0) {
            if !isolate.is_null() {
                let root = Isolate::root_handle(isolate, 0);
                let is_smi = IsSmi_Tagged_Object(root.op_deref());
                // For Root types that could be a smi, emit a smi constant if the actual
                // value can be stored in a smi.
                rt::check!(!is_smi, V8_Fatal, c"!is_smi");
                return Self::HeapConstantMaybeHole_Undefined(
                    this,
                    Cast_Undefined_Object_Handle(root, SourceLocation::CurrentIfDebug()),
                );
            }
            V_Undefined::new_OpIndex(Self::Load(
                this,
                Self::LoadRootRegister(this),
                LoadOp_Kind::RawAligned().Immutable(),
                MemoryRepresentation::AnyUncompressedTagged(),
                IsolateData::root_slot_offset(0),
            ))
        } else {
            V_Undefined::new_OpIndex(Self::Load(
                this,
                Self::LoadRootRegister(this),
                LoadOp_Kind::RawAligned(),
                MemoryRepresentation::AnyUncompressedTagged(),
                IsolateData::root_slot_offset(0),
            ))
        }
    }

    #[inline]
    pub unsafe fn HeapNumberMapConstant(this: *mut Self) -> V_Map { Self::LoadRoot_20(this) }

    #[inline]
    pub unsafe fn SeqTwoByteStringMapConstant(this: *mut Self) -> V_Map { Self::LoadRoot_127(this) }

    #[inline]
    pub unsafe fn UndefinedConstant(this: *mut Self) -> V_Undefined { Self::LoadRoot_0(this) }

    #[inline]
    pub unsafe fn IsHeapNumberMap(this: *mut Self, value: V_Object) -> V_Word32 {
        Self::TaggedEqual(
            this,
            V_MaybeObject::new_Object(value),
            V_MaybeObject::new_Map(Self::HeapNumberMapConstant(this)),
        )
    }

    #[inline]
    pub unsafe fn IsUndefined(this: *mut Self, value: V_Object) -> V_Word32 {
        Self::TaggedEqual(
            this,
            V_MaybeObject::new_Object(value),
            V_MaybeObject::new_Undefined(Self::UndefinedConstant(this)),
        )
    }

    #[inline]
    pub unsafe fn resolve_BigInt(this: *mut Self, v: V_BigInt) -> V_BigInt { v }

    #[inline]
    pub unsafe fn resolve_Boolean(this: *mut Self, v: V_Boolean) -> V_Boolean { v }

    #[inline]
    pub unsafe fn resolve_HeapObject(this: *mut Self, v: V_HeapObject) -> V_HeapObject { v }

    #[inline]
    pub unsafe fn resolve_Map(this: *mut Self, v: V_Map) -> V_Map { v }

    #[inline]
    pub unsafe fn resolve_Object(this: *mut Self, v: V_Object) -> V_Object { v }

    #[inline]
    pub unsafe fn resolve_String_(this: *mut Self, v: V_String_) -> V_String_ { v }

    #[inline]
    pub unsafe fn resolve_Union_HeapNumber_Undefined(
        this: *mut Self,
        v: V_Union_HeapNumber_Undefined,
    ) -> V_Union_HeapNumber_Undefined {
        v
    }

    #[inline]
    pub unsafe fn resolve_Number(this: *mut Self, v: V_Number) -> V_Number { v }

    #[inline]
    pub unsafe fn resolve(this: *mut Self, v: *const ConstOrV_Word32_u32) -> V_Word32 {
        if (*v).is_constant() {
            Self::Word32Constant_u32(this, ConstOrV_Word32_u32::constant_value(v))
        } else {
            (*v).value()
        }
    }

    #[inline]
    pub unsafe fn resolve_ConstOrV_Word64_usize_ref(this: *mut Self, v: *const ConstOrV_Word64_usize) -> V_Word64 {
        if ConstOrV_Word64_usize::is_constant(v) {
            Self::Word64Constant(this, ConstOrV_Word64_usize::constant_value(v))
        } else {
            ConstOrV_Word64_usize::value(v)
        }
    }

    #[inline]
    pub unsafe fn resolve_ConstOrV_Float32_f32_ref(this: *mut Self, v: *const ConstOrV_Float32_f32) -> V_Float32 {
        if (*v).is_constant() {
            Self::Float32Constant(this, ConstOrV_Float32_f32::constant_value(v))
        } else {
            (*v).value()
        }
    }

    #[inline]
    pub unsafe fn resolve_ConstOrV_Float64_f64_ref(this: *mut Self, v: *const ConstOrV_Float64_f64) -> V_Float64 {
        if ConstOrV_Float64_f64::is_constant(v) {
            Self::Float64Constant(this, ConstOrV_Float64_f64::constant_value(v))
        } else {
            ConstOrV_Float64_f64::value(v)
        }
    }

    #[inline]
    pub unsafe fn resolve_ConstOrV_Smi_Tagged_Smi_ref(this: *mut Self, v: *const ConstOrV_Smi_Tagged_Smi) -> V_Smi {
        if ConstOrV_Smi_Tagged_Smi::is_constant(v) {
            Self::SmiConstant(this, ConstOrV_Smi_Tagged_Smi::constant_value(v))
        } else {
            ConstOrV_Smi_Tagged_Smi::value(v)
        }
    }

    #[inline]
    pub unsafe fn CanonicalizeEmbeddedBuiltinsConstantIfNeeded(this: *mut Self, object: Handle_HeapObject) {
        let isolate = PipelineData::isolate(Assembler_e670::data(Self::Asm(this)));
        if isolate.is_null() {
            return;
        }
        if !Isolate::IsGeneratingEmbeddedBuiltins(isolate) {
            return;
        }
        CanonicalizeEmbeddedBuiltinsConstantIfNeededImpl(isolate, object);
    }

    // These methods are used by the assembler macros (BIND, BIND_LOOP, GOTO,
    // GOTO_IF).
    #[inline]
    pub unsafe fn ControlFlowHelper_Bind_Label(
        this: *mut Self,
        label: *mut Label,
        bind_location: SourceLocation,
    ) -> tuple_bool {
        // LoopLabels need to be bound with `BIND_LOOP` instead of `BIND`.
        LabelBase_0::Bind_c5f3(label as *mut LabelBase_0, Self::Asm(this), bind_location)
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_Bind_Label_BigInt(
        this: *mut Self,
        label: *mut Label_BigInt,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_BigInt {
        // LoopLabels need to be bound with `BIND_LOOP` instead of `BIND`.
        LabelBase_0_BigInt::Bind_5757(label as *mut LabelBase_0_BigInt, Self::Asm(this), bind_location)
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_Bind_Label_Boolean(
        this: *mut Self,
        label: *mut Label_Boolean,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_Boolean {
        // LoopLabels need to be bound with `BIND_LOOP` instead of `BIND`.
        LabelBase_0_Boolean::Bind_f993(label as *mut LabelBase_0_Boolean, Self::Asm(this), bind_location)
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_Bind_Label_Object(
        this: *mut Self,
        label: *mut Label_Object,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_Object {
        // LoopLabels need to be bound with `BIND_LOOP` instead of `BIND`.
        LabelBase_0_Object::Bind_330b(label as *mut LabelBase_0_Object, Self::Asm(this), bind_location)
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_Bind_Label_String_(
        this: *mut Self,
        label: *mut Label_String_,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_String_ {
        // LoopLabels need to be bound with `BIND_LOOP` instead of `BIND`.
        LabelBase_0_String_::Bind_c60a(label as *mut LabelBase_0_String_, Self::Asm(this), bind_location)
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_Bind_Label_Union_HeapNumber_Undefined(
        this: *mut Self,
        label: *mut Label_Union_HeapNumber_Undefined,
        bind_location: SourceLocation,
    ) -> tuple_bool_bb91 {
        // LoopLabels need to be bound with `BIND_LOOP` instead of `BIND`.
        LabelBase_0_Union_HeapNumber_Undefined::Bind_5180(
            label as *mut LabelBase_0_Union_HeapNumber_Undefined,
            Self::Asm(this),
            bind_location,
        )
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_Bind_Label_Number(
        this: *mut Self,
        label: *mut Label_Number,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_Number {
        // LoopLabels need to be bound with `BIND_LOOP` instead of `BIND`.
        LabelBase_0_Number::Bind_66db(label as *mut LabelBase_0_Number, Self::Asm(this), bind_location)
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_Bind_Label_Float64(
        this: *mut Self,
        label: *mut Label_Float64,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_Float64 {
        // LoopLabels need to be bound with `BIND_LOOP` instead of `BIND`.
        LabelBase_0_Float64::Bind_bfa0(label as *mut LabelBase_0_Float64, Self::Asm(this), bind_location)
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_Bind_Label_Word32(
        this: *mut Self,
        label: *mut Label_Word32,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_Word32 {
        // LoopLabels need to be bound with `BIND_LOOP` instead of `BIND`.
        LabelBase_0_Word32::Bind_49cc(label as *mut LabelBase_0_Word32, Self::Asm(this), bind_location)
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_EndLoop_LoopLabel(this: *mut Self, label: *mut LoopLabel) {
        LoopLabel::EndLoop_0aa3(label, Self::Asm(this));
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_While(
        ret: *mut tuple_bool_LoopLabel_Label,
        this: *mut Self,
        cond_builder: *mut __Cr_function_fn_f9fd1,
    ) {
        rt::large!(loop_header, LoopLabel);
        LoopLabel::ctor_f3b8(loop_header, this, SourceLocation::CurrentIfDebug());
        let _loop_header = rt::guard(loop_header);
        rt::large!(loop_exit, Label);
        Label::ctor_f7af(loop_exit, this, LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
        let _loop_exit = rt::guard(loop_exit);
        Self::ControlFlowHelper_Goto_LoopLabel(this, loop_header, rt::zeroed!(tuple));
        let mut parts = LoopLabel::BindLoop_622d(loop_header, Self::Asm(this), SourceLocation::CurrentIfDebug());
        let bound: *mut bool = get_0_bool_1102(&raw mut parts);
        let cond = __Cr_function_fn_f9fd1::call(cond_builder);
        Self::ControlFlowHelper_GotoIfNot_Label(
            this,
            ConditionWithHint::new(cond, branch_hint::kNone),
            loop_exit,
            rt::zeroed!(tuple),
        );
        make_tuple_bool_ref_LoopLabel_Label(ret, *bound, loop_header, loop_exit);
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_EndWhileLoop_LoopLabel_Label(
        this: *mut Self,
        header_label: *mut LoopLabel,
        exit_label: *mut Label,
    ) {
        Self::ControlFlowHelper_Goto_LoopLabel(this, header_label, rt::zeroed!(tuple));
        Self::ControlFlowHelper_EndLoop_LoopLabel(this, header_label);
        Self::ControlFlowHelper_Bind_Label(this, exit_label, SourceLocation::CurrentIfDebug());
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_Goto_Label(this: *mut Self, label: *mut Label, values: tuple) {
        let resolved_values = ResolveAll_431d(Self::Asm(this), values);
        LabelBase_0::Goto_63a3(label as *mut LabelBase_0, Self::Asm(this), &raw const resolved_values);
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_Goto_Label_BigInt(
        this: *mut Self,
        label: *mut Label_BigInt,
        values: *const tuple_V_BigInt,
    ) {
        let resolved_values = ResolveAll_31b9(Self::Asm(this), values);
        LabelBase_0_BigInt::Goto_7ce5(label as *mut LabelBase_0_BigInt, Self::Asm(this), &raw const resolved_values);
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_Goto_Label_Boolean(
        this: *mut Self,
        label: *mut Label_Boolean,
        values: *const tuple_V_Boolean,
    ) {
        let resolved_values = ResolveAll_506a(Self::Asm(this), values);
        LabelBase_0_Boolean::Goto_478d(label as *mut LabelBase_0_Boolean, Self::Asm(this), &raw const resolved_values);
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_Goto_Label_Object(
        this: *mut Self,
        label: *mut Label_Object,
        values: *const tuple_V_Object,
    ) {
        let resolved_values = ResolveAll_b3c6(Self::Asm(this), values);
        LabelBase_0_Object::Goto_a955(label as *mut LabelBase_0_Object, Self::Asm(this), &raw const resolved_values);
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_Goto_Label_String_(
        this: *mut Self,
        label: *mut Label_String_,
        values: *const tuple_V_String_,
    ) {
        let resolved_values = ResolveAll_c8e1(Self::Asm(this), values);
        LabelBase_0_String_::Goto_9fdd(label as *mut LabelBase_0_String_, Self::Asm(this), &raw const resolved_values);
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_Goto_Label_Union_HeapNumber_Undefined(
        this: *mut Self,
        label: *mut Label_Union_HeapNumber_Undefined,
        values: *const tuple_V_Union_HeapNumber_Undefined,
    ) {
        let resolved_values = ResolveAll_e7d1(Self::Asm(this), values);
        LabelBase_0_Union_HeapNumber_Undefined::Goto_9629(
            label as *mut LabelBase_0_Union_HeapNumber_Undefined,
            Self::Asm(this),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_Goto_Label_Number(
        this: *mut Self,
        label: *mut Label_Number,
        values: *const tuple_V_Number,
    ) {
        let resolved_values = ResolveAll_2120(Self::Asm(this), values);
        LabelBase_0_Number::Goto_9686(label as *mut LabelBase_0_Number, Self::Asm(this), &raw const resolved_values);
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_Goto_Label_Float64(
        this: *mut Self,
        label: *mut Label_Float64,
        values: *const tuple_ConstOrV_Float64_f64,
    ) {
        let resolved_values = ResolveAll_be5b(Self::Asm(this), values);
        LabelBase_0_Float64::Goto_3358(label as *mut LabelBase_0_Float64, Self::Asm(this), &raw const resolved_values);
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_Goto_Label_Word32(
        this: *mut Self,
        label: *mut Label_Word32,
        values: *const tuple_ConstOrV_Word32_u32,
    ) {
        let resolved_values = ResolveAll_cd98(Self::Asm(this), values);
        LabelBase_0_Word32::Goto_49d4(label as *mut LabelBase_0_Word32, Self::Asm(this), &raw const resolved_values);
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_Goto_LoopLabel(this: *mut Self, label: *mut LoopLabel, values: tuple) {
        let resolved_values = ResolveAll_431d(Self::Asm(this), values);
        LoopLabel::Goto_5ed7(label, Self::Asm(this), &raw const resolved_values);
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_GotoIf_Label(
        this: *mut Self,
        condition: ConditionWithHint,
        label: *mut Label,
        values: tuple,
    ) {
        let resolved_values = ResolveAll_431d(Self::Asm(this), values);
        LabelBase_0::GotoIf_7a01(
            label as *mut LabelBase_0,
            Self::Asm(this),
            condition.condition().base,
            condition.hint(),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_GotoIf_Label_BigInt(
        this: *mut Self,
        condition: ConditionWithHint,
        label: *mut Label_BigInt,
        values: *const tuple_V_BigInt,
    ) {
        let resolved_values = ResolveAll_31b9(Self::Asm(this), values);
        LabelBase_0_BigInt::GotoIf_c64b(
            label as *mut LabelBase_0_BigInt,
            Self::Asm(this),
            condition.condition().base,
            condition.hint(),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_GotoIf_Label_String_(
        this: *mut Self,
        condition: ConditionWithHint,
        label: *mut Label_String_,
        values: *const tuple_V_String_,
    ) {
        let resolved_values = ResolveAll_c8e1(Self::Asm(this), values);
        LabelBase_0_String_::GotoIf_260b(
            label as *mut LabelBase_0_String_,
            Self::Asm(this),
            condition.condition().base,
            condition.hint(),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_GotoIf_Label_Union_HeapNumber_Undefined(
        this: *mut Self,
        condition: ConditionWithHint,
        label: *mut Label_Union_HeapNumber_Undefined,
        values: *const tuple_V_Union_HeapNumber_Undefined,
    ) {
        let resolved_values = ResolveAll_e7d1(Self::Asm(this), values);
        LabelBase_0_Union_HeapNumber_Undefined::GotoIf_7e3c(
            label as *mut LabelBase_0_Union_HeapNumber_Undefined,
            Self::Asm(this),
            condition.condition().base,
            condition.hint(),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_GotoIf_Label_Number(
        this: *mut Self,
        condition: ConditionWithHint,
        label: *mut Label_Number,
        values: *const tuple_V_Number,
    ) {
        let resolved_values = ResolveAll_2120(Self::Asm(this), values);
        LabelBase_0_Number::GotoIf_5ea8(
            label as *mut LabelBase_0_Number,
            Self::Asm(this),
            condition.condition().base,
            condition.hint(),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_GotoIf_Label_Float64(
        this: *mut Self,
        condition: ConditionWithHint,
        label: *mut Label_Float64,
        values: *const tuple_ConstOrV_Float64_f64,
    ) {
        let resolved_values = ResolveAll_be5b(Self::Asm(this), values);
        LabelBase_0_Float64::GotoIf_4196(
            label as *mut LabelBase_0_Float64,
            Self::Asm(this),
            condition.condition().base,
            condition.hint(),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_GotoIf_Label_Word32(
        this: *mut Self,
        condition: ConditionWithHint,
        label: *mut Label_Word32,
        values: *const tuple_ConstOrV_Word32_u32,
    ) {
        let resolved_values = ResolveAll_cd98(Self::Asm(this), values);
        LabelBase_0_Word32::GotoIf_6809(
            label as *mut LabelBase_0_Word32,
            Self::Asm(this),
            condition.condition().base,
            condition.hint(),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_GotoIfNot_Label(
        this: *mut Self,
        condition: ConditionWithHint,
        label: *mut Label,
        values: tuple,
    ) {
        let resolved_values = ResolveAll_431d(Self::Asm(this), values);
        LabelBase_0::GotoIfNot_53f3(
            label as *mut LabelBase_0,
            Self::Asm(this),
            condition.condition().base,
            condition.hint(),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_GotoIfNot_Label_Float64(
        this: *mut Self,
        condition: ConditionWithHint,
        label: *mut Label_Float64,
        values: *const tuple_ConstOrV_Float64_f64,
    ) {
        let resolved_values = ResolveAll_be5b(Self::Asm(this), values);
        LabelBase_0_Float64::GotoIfNot_0a9d(
            label as *mut LabelBase_0_Float64,
            Self::Asm(this),
            condition.condition().base,
            condition.hint(),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_GotoIfNot_Label_Word32(
        this: *mut Self,
        condition: ConditionWithHint,
        label: *mut Label_Word32,
        values: *const tuple_ConstOrV_Word32_u32,
    ) {
        let resolved_values = ResolveAll_cd98(Self::Asm(this), values);
        LabelBase_0_Word32::GotoIfNot_7ab0(
            label as *mut LabelBase_0_Word32,
            Self::Asm(this),
            condition.condition().base,
            condition.hint(),
            &raw const resolved_values,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerOpInterface_4a7d_ControlFlowHelper_IfState {
    pub else_block: *mut Block,
    pub end_block: *mut Block,
}

impl AssemblerOpInterface_4a7d {
    #[inline]
    pub unsafe fn ControlFlowHelper_BindIf(
        this: *mut Self,
        condition: ConditionWithHint,
        state: *mut AssemblerOpInterface_4a7d_ControlFlowHelper_IfState,
    ) -> bool {
        let then_block = Assembler_e670::NewBlock(Self::Asm(this));
        (*state).else_block = Assembler_e670::NewBlock(Self::Asm(this));
        (*state).end_block = Assembler_e670::NewBlock(Self::Asm(this));
        Self::Branch(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            condition,
            then_block,
            (*state).else_block,
        );
        Assembler_e670::Bind(Self::Asm(this), then_block, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_BindIfNot(
        this: *mut Self,
        condition: ConditionWithHint,
        state: *mut AssemblerOpInterface_4a7d_ControlFlowHelper_IfState,
    ) -> bool {
        let then_block = Assembler_e670::NewBlock(Self::Asm(this));
        (*state).else_block = Assembler_e670::NewBlock(Self::Asm(this));
        (*state).end_block = Assembler_e670::NewBlock(Self::Asm(this));
        Self::Branch(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            condition,
            (*state).else_block,
            then_block,
        );
        Assembler_e670::Bind(Self::Asm(this), then_block, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_BindElse(
        this: *mut Self,
        state: *mut AssemblerOpInterface_4a7d_ControlFlowHelper_IfState,
    ) -> bool {
        let else_block = (*state).else_block;
        (*state).else_block = std::ptr::null_mut::<Block>();
        Assembler_e670::Bind(Self::Asm(this), else_block, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_FinishIfBlock(
        this: *mut Self,
        state: *mut AssemblerOpInterface_4a7d_ControlFlowHelper_IfState,
    ) {
        if Assembler_e670::current_block(Self::Asm(this)).is_null() {
            return;
        }
        Self::Goto(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            (*state).end_block,
        );
    }

    #[inline]
    pub unsafe fn ControlFlowHelper_EndIf(
        this: *mut Self,
        state: *mut AssemblerOpInterface_4a7d_ControlFlowHelper_IfState,
    ) {
        if !(*state).else_block.is_null() {
            if Assembler_e670::Bind(Self::Asm(this), (*state).else_block, SourceLocation::CurrentIfDebug()) {
                Self::Goto(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    (*state).end_block,
                );
            }
        }
        Assembler_e670::Bind(Self::Asm(this), (*state).end_block, SourceLocation::CurrentIfDebug());
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableAllocate_V_Word64_79c6(
        this: *mut Self,
        args: V_Word64,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceAllocate_V_Word64_bca9(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableBranch_V_Word32_297b(
        this: *mut Self,
        args: V_Word32,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceBranch_V_Word32_b463(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableCall_V_CallTarget_d7c8(
        this: *mut Self,
        args: V_CallTarget,
        args_2: OptionalV_LazyFrameState,
        args_3: Vector_const_OpIndex,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceCall_V_CallTarget_2af9(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableCatchBlockBegin(this: *mut Self) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        EmitProjectionReducer_5904::ReduceCatchBlockBegin(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableChange_V_Float64_Kind_73f6(
        this: *mut Self,
        args: V_Float64,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: FloatRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceChange_V_Float64_Kind_0893(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableChange_V_Word32_Kind_e779(
        this: *mut Self,
        args: V_Word32,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: FloatRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceChange_V_Word32_Kind_a6cc(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableChange_V_Word32_Kind_1742(
        this: *mut Self,
        args: V_Word32,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceChange_V_Word32_Kind_a5f3(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableChange_V_Word64_Kind_2c75(
        this: *mut Self,
        args: V_Word64,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: FloatRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceChange_V_Word64_Kind_6413(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableChange_V_Word64_Kind_30db(
        this: *mut Self,
        args: V_Word64,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceChange_V_Word64_Kind_45ba(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableComment_const_i8_ptr(this: *mut Self, args: *const i8) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceComment_const_i8_ptr(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableComparison_OpIndex_OpIndex_e690(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOp_Kind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceComparison_OpIndex_OpIndex_9af4(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableComparison_V_Float32_40c8(
        this: *mut Self,
        args: V_Float32,
        args_2: V_Float32,
        args_3: ComparisonOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceComparison_V_Float32_038a(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableComparison_V_Float64_1648(
        this: *mut Self,
        args: V_Float64,
        args_2: V_Float64,
        args_3: ComparisonOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceComparison_V_Float64_054e(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableComparison_V_Word32_c64f(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: ComparisonOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceComparison_V_Word32_1e4c(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableComparison_V_Word64_a51e(
        this: *mut Self,
        args: V_Word64,
        args_2: V_Word64,
        args_3: ComparisonOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceComparison_V_Word64_b134(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableConstant_Kind_usize(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: usize,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceConstant_Kind_usize(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableConstant_Kind_ExternalReference(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ExternalReference,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceConstant_Kind_ExternalReference(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableConstant_Kind_Float32(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Float32,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceConstant_Kind_Float32(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableConstant_Kind_Float64(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Float64,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceConstant_Kind_Float64(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableConstant_Kind_Tagged_Smi(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Tagged_Smi,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceConstant_Kind_Tagged_Smi(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableConstant_Kind_Storage(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ConstantOp_Storage,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceConstant_Kind_Storage(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableConvertUntaggedToJSPrimitive_V_Untagged_4024(
        this: *mut Self,
        args: V_Untagged,
        args_2: ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        MachineLoweringReducer_43c5::ReduceConvertUntaggedToJSPrimitive(
            (Self::Asm(this) as *mut u8).add(32) as *mut MachineLoweringReducer_43c5,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableFloatBinop_V_Float32_f444(
        this: *mut Self,
        args: V_Float32,
        args_2: V_Float32,
        args_3: FloatBinopOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceFloatBinop_V_Float32_a56b(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableFloatBinop_V_Float64_d198(
        this: *mut Self,
        args: V_Float64,
        args_2: V_Float64,
        args_3: FloatBinopOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceFloatBinop_V_Float64_de51(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableFloatIs_V_Float_2b0a(
        this: *mut Self,
        args: V_Float,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        MachineLoweringReducer_43c5::ReduceFloatIs(
            (Self::Asm(this) as *mut u8).add(32) as *mut MachineLoweringReducer_43c5,
            args,
            args_2,
            args_3,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableFloatUnary_V_Float64_Kind_d709(
        this: *mut Self,
        args: V_Float64,
        args_2: FloatUnaryOp_Kind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        MachineLoweringReducer_43c5::ReduceFloatUnary(
            (Self::Asm(this) as *mut u8).add(32) as *mut MachineLoweringReducer_43c5,
            V_Float::new_Float64(args),
            args_2,
            args_3,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableFrameConstant_Kind(this: *mut Self, args: FrameConstantOp_Kind) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceFrameConstant_Kind(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableFrameState_d130(
        this: *mut Self,
        args: Vector_const_OpIndex,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceFrameState_45c7(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableGoto_Block_ptr_bool(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        VariableReducer_9797::ReduceGoto(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base,
            args,
            args_2,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableLoad_OpIndex_f8ea(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOp_Kind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceLoad_OpIndex_03bb(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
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
    pub unsafe fn ReduceIfReachableLoadExternalPointer_V_Word32_ExternalPointerTag(
        this: *mut Self,
        args: V_Word32,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceLoadExternalPointer_V_Word32_ExternalPointerTag(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableLoadRootRegister(this: *mut Self) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceLoadRootRegister(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableMakeTuple_Vector_const_V_Any(this: *mut Self, args: Vector_const_V_Any) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceMakeTuple_Vector_const_V_Any(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableOverflowCheckedBinop_V_Word32_7a41(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: OverflowCheckedBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceOverflowCheckedBinop_V_Word32_818d(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableParameter_i32_8f0d(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceParameter_i32_9c5f(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachablePendingLoopPhi_OpIndex_RegisterRepresentation(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReducePendingLoopPhi_OpIndex_RegisterRepresentation(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachablePhi_24b6(
        this: *mut Self,
        args: Vector_const_OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        RequiredOptimizationReducer_6e09::ReducePhi(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base,
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableProjection_V_Any_u16_RegisterRepresentation(
        this: *mut Self,
        args: V_Any,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        Assembler_e670::ReduceProjection(Self::Asm(this), args, args_2, args_3).base
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableShift_V_Word_V_Word32_f4c4(
        this: *mut Self,
        args: V_Word,
        args_2: V_Word32,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceShift_V_Word_V_Word32_de17(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableShift_V_Word32_ad39(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceShift_V_Word32_f5a7(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableShift_V_Word64_4580(
        this: *mut Self,
        args: V_Word64,
        args_2: V_Word32,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceShift_V_Word64_0400(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableStore_OpIndex_524e(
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
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceStore_OpIndex_496a(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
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
    pub unsafe fn ReduceIfReachableTaggedBitcast_OpIndex_121b(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOp_Kind,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceTaggedBitcast_OpIndex_aad7(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableTailCall_V_CallTarget_b9a3(
        this: *mut Self,
        args: V_CallTarget,
        args_2: Vector_const_OpIndex,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceTailCall_V_CallTarget_9069(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableUnreachable(this: *mut Self) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceUnreachable(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableWordBinop_V_Word32_ca03(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceWordBinop_V_Word32_c84a(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableWordBinop_V_Word64_4197(
        this: *mut Self,
        args: V_Word64,
        args_2: V_Word64,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::ReduceWordBinop_V_Word64_b15e(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    // StoreArrayBufferElement and StoreNonArrayBufferElement should be called
    // instead of StoreElement.
    #[inline]
    pub unsafe fn StoreElement_SeqTwoByteString(
        this: *mut Self,
        object: V_SeqTwoByteString,
        access: *const ElementAccess,
        index: ConstOrV_Word64_usize,
        value: V_Any,
        is_array_buffer: bool,
        maybe_initializing_or_transitioning: bool,
    ) {
        let mut kind = LoadOp_Kind::Aligned((*access).base_is_tagged);
        if is_array_buffer {
            kind = LoadOp_Kind::NotLoadEliminable(&raw mut kind);
        }
        let rep = MemoryRepresentation::FromMachineType((*access).machine_type);
        Self::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_16b22(
            this,
            object.base,
            OptionalOpIndex::new_OpIndex(Self::resolve_ConstOrV_Word64_usize_ref(this, &raw const index).base),
            value.base,
            kind,
            rep,
            (*access).write_barrier_kind,
            (*access).header_size,
            rep.SizeInBytesLog2(),
            maybe_initializing_or_transitioning,
            kTrustedPointerNullTag,
        );
    }

    // BranchAndBind should be called from GotoIf/GotoIfNot. It will insert a
    // Branch, bind {to_bind} (which should correspond to the implicit new block
    // following the GotoIf/GotoIfNot) and return a ConditionalGotoStatus
    // representing whether the destinations of the Branch are reachable or not.
    #[inline]
    pub unsafe fn BranchAndBind(
        this: *mut Self,
        condition: V_Word32,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
        to_bind: *mut Block,
    ) -> ConditionalGotoStatus {
        let other: *mut Block = if to_bind == if_true { if_false } else { if_true };
        let to_bind_last_pred = Block::LastPredecessor(to_bind);
        let other_last_pred = Block::LastPredecessor(other);
        Self::Branch_V_Word32(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            condition,
            if_true,
            if_false,
            hint,
        );
        let to_bind_reachable: bool = to_bind_last_pred != Block::LastPredecessor(to_bind);
        let other_reachable: bool = other_last_pred != Block::LastPredecessor(other);
        let status = (other_reachable as i32 | ((to_bind_reachable as i32) << 1)) as ConditionalGotoStatus;
        let bind_status = Assembler_e670::Bind(Self::Asm(this), to_bind, SourceLocation::CurrentIfDebug());
        status
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Assembler_e670 {
    pub base_AssemblerData: AssemblerData,
    pub base_NumberBuiltinsReducer_5626: NumberBuiltinsReducer_5626,
    pub current_block_: *mut Block,
    pub current_catch_block_: *mut Block,
    // `current_block_` is nullptr after emitting a block terminator and before
    // Binding the next block. During this time, emitting an operation doesn't do
    // anything (because in which block would it be emitted?). However, we also
    // want to prevent silently skipping operations because of a missing Bind.
    // Consider for instance a lowering that would do:
    //
    //     __ Add(x, y)
    //     __ Goto(B)
    //     __ Add(i, j)
    //
    // The 2nd Add is unreachable, but this has to be a mistake, since we exitted
    // the current block before emitting it, and forgot to Bind a new block.
    // On the other hand, consider this:
    //
    //     __ Add(x, y)
    //     __ Goto(B1)
    //     __ Bind(B2)
    //     __ Add(i, j)
    //
    // It's possible that B2 is not reachable, in which case `Bind(B2)` will set
    // the current_block to nullptr.
    // Similarly, consider:
    //
    //    __ Add(x, y)
    //    __ DeoptimizeIf(cond)
    //    __ Add(i, j)
    //
    // It's possible that a reducer lowers the `DeoptimizeIf` to an unconditional
    // `Deoptimize`.
    //
    // The 1st case should produce an error (because a Bind was forgotten), but
    // the 2nd and 3rd case should not.
    //
    // The way we achieve this is with the following `conceptually_in_a_block_`
    // boolean:
    //   - when Binding a block (successfully or not), we set
    //   `conceptually_in_a_block_` to true.
    //   - when exiting a block (= emitting a block terminator), we set
    //   `conceptually_in_a_block_` to false.
    //   - after the AssemblerOpInterface lowers a non-block-terminator which
    //   makes the current_block_ become nullptr (= the last operation of its
    //   lowering became a block terminator), we set `conceptually_in_a_block_` to
    //   true (overriding the "false" that was set when emitting the block
    //   terminator).
    //
    // Note that there is one category of errors that this doesn't prevent: if a
    // lowering of a non-block terminator creates new control flow and forgets a
    // final Bind, we'll set `conceptually_in_a_block_` to true and assume that
    // this lowering unconditionally exits the control flow. However, it's hard to
    // distinguish between lowerings that voluntarily end with block terminators,
    // and those who forgot a Bind.
    pub conceptually_in_a_block_: bool,
    // TODO(dmercadier,tebbi): remove {current_operation_origin_} and pass instead
    // additional parameters to ReduceXXX methods.
    pub current_operation_origin_: V_AnyOrNone,
    pub effect_handlers_for_next_call_: Vector_EffectHandler,
}

impl Assembler_e670 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        NumberBuiltinsReducer_5626::dtor(&raw mut (*this).base_NumberBuiltinsReducer_5626);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        *(this as *mut AssemblerData) = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        (*this).base_NumberBuiltinsReducer_5626 = rt::zeroed!(NumberBuiltinsReducer_5626);
        NumberBuiltinsReducer_5626::ctor(&raw mut (*this).base_NumberBuiltinsReducer_5626);
        (*this).current_block_ = std::ptr::null_mut::<Block>();
        (*this).current_catch_block_ = std::ptr::null_mut::<Block>();
        (*this).conceptually_in_a_block_ = false;
        (*this).current_operation_origin_ = V_AnyOrNone::Invalid();
        (*this).effect_handlers_for_next_call_ = Vector_EffectHandler::new();
        SupportedOperations::Initialize();
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut PipelineData { (*this).base_AssemblerData.data }

    #[inline]
    pub unsafe fn phase_zone(this: *mut Self) -> *mut Zone { (*this).base_AssemblerData.phase_zone }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).base_AssemblerData.input_graph }

    #[inline]
    pub unsafe fn output_graph(this: *const Self) -> *mut Graph { (*this).base_AssemblerData.output_graph }

    #[inline]
    pub unsafe fn NewLoopHeader(this: *mut Self) -> *mut Block {
        Graph::NewLoopHeader(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline]
    pub unsafe fn NewBlock(this: *mut Self) -> *mut Block {
        Graph::NewBlock(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline(always)]
    pub unsafe fn Bind(this: *mut Self, block: *mut Block, bind_location: SourceLocation) -> bool {
        if Block::IsLoop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::BindReachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and SplitEdge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter_b11c::Emit_GotoOp_Block_ptr_bool(
                (this as *mut u8).add(32) as *mut GraphEmitter_b11c,
                block,
                false,
            );
        }
        if !Graph::Add(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block_ = block;
        VariableReducer_9797::Bind(
            &raw mut (*this).base_NumberBuiltinsReducer_5626 as *mut VariableReducer_9797,
            block,
        );
        true
    }

    #[inline(always)]
    pub unsafe fn BindReachable(this: *mut Self, block: *mut Block) {
        let bound = Self::Bind(this, block, SourceLocation::CurrentIfDebug());
    }

    // Every loop should be finalized once, after it is certain that no backedge
    // can be added anymore.
    #[inline]
    pub unsafe fn FinalizeLoop(this: *mut Self, loop_header: *mut Block) {
        if Block::IsLoop(loop_header) && Block::PredecessorCount(loop_header) == 1 {
            Graph::TurnLoopIntoMerge(Self::output_graph(this), loop_header);
        }
    }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut Block { (*this).current_block_ }

    #[inline]
    pub unsafe fn generating_unreachable_operations(this: *const Self) -> bool { Self::current_block(this).is_null() }

    #[inline]
    pub unsafe fn current_operation_origin(this: *const Self) -> V_AnyOrNone { (*this).current_operation_origin_ }

    #[inline]
    pub unsafe fn Get(this: *const Self, op_idx: OpIndex) -> *const Operation {
        Graph::Get(Self::output_graph(this), op_idx)
    }

    #[inline]
    pub unsafe fn current_catch_block(this: *const Self) -> *mut Block { (*this).current_catch_block_ }

    #[inline]
    pub unsafe fn effect_handlers_for_next_call(this: *const Self) -> Vector_EffectHandler {
        (*this).effect_handlers_for_next_call_
    }

    // ReduceProjection eliminates projections to tuples and returns the
    // corresponding tuple input instead. We do this at the top of the stack to
    // avoid passing this Projection around needlessly. This is in particular
    // important to ValueNumberingReducer, which assumes that it's at the bottom
    // of the stack, and that the BaseReducer will actually emit an Operation. If
    // we put this projection-to-tuple-simplification in the BaseReducer, then
    // this assumption of the ValueNumberingReducer will break.
    #[inline]
    pub unsafe fn ReduceProjection(this: *mut Self, tuple: V_Any, index: u16, rep: RegisterRepresentation) -> V_Any {
        let tuple_op: *const MakeTupleOp = (*AssemblerOpInterface_4a7d::matcher(
            &raw const (*NumberBuiltinsReducer_5626::Asm(&raw mut (*this).base_NumberBuiltinsReducer_5626))
                .base_NumberBuiltinsReducer_5626
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        ))
        .TryCast_MakeTupleOp(V_AnyOrNone::new_Any(tuple));
        if !tuple_op.is_null() {
            return OperationT_MakeTupleOp::input(tuple_op as *const OperationT_MakeTupleOp, index as usize);
        }
        V_Any::new_OpIndex(UniformReducerAdapter_7556::ReduceProjection_V_Any_u16_RegisterRepresentation(
            &raw mut (*this).base_NumberBuiltinsReducer_5626 as *mut UniformReducerAdapter_7556,
            tuple,
            index,
            rep,
        ))
    }

    // Adds {source} to the predecessors of {destination}.
    #[inline]
    pub unsafe fn AddPredecessor(this: *mut Self, source: *mut Block, destination: *mut Block, branch: bool) {
        if Block::LastPredecessor(destination).is_null() {
            if branch && Block::IsLoop(destination) {
                // We always split Branch edges that go to loop headers.
                Self::SplitEdge(this, source, destination);
            } else {
                Block::AddPredecessor(destination, source);
                if branch {
                    Block::SetKind(destination, block_kind::kBranchTarget);
                }
            }
            return;
        } else if Block::IsBranchTarget(destination) {
            let pred = Block::LastPredecessor(destination);
            Block::ResetLastPredecessor(destination);
            Block::SetKind(destination, block_kind::kMerge);
            // We have to split `pred` first to preserve order of predecessors.
            Self::SplitEdge(this, pred, destination);
            if branch {
                // A branch always goes to a BranchTarget. We thus split the edge: we'll
                // insert a new Block, to which {source} will branch, and which will
                // "Goto" to {destination}.
                Self::SplitEdge(this, source, destination);
            } else {
                // {destination} is a Merge, and {source} just does a Goto; nothing
                // special to do.
                Block::AddPredecessor(destination, source);
            }
            return;
        }
        if Block::IsLoop(destination) && !Block::IsBound(destination) {
            // We are trying to add an additional forward edge to this loop, which is
            // not allowed (all loops in Turboshaft should have exactly one incoming
            // forward edge). Instead, we'll create a new predecessor for the loop,
            // where all previous and future forward predecessors will be routed to.
            let single_predecessor: *mut Block = if !Block::single_loop_predecessor(destination).is_null() {
                Block::single_loop_predecessor(destination)
            } else {
                Self::CreateSinglePredecessorForLoop(this, destination)
            };
            Self::AddLoopPredecessor(this, single_predecessor, source);
            return;
        }
        if branch {
            // A branch always goes to a BranchTarget. We thus split the edge: we'll
            // insert a new Block, to which {source} will branch, and which will
            // "Goto" to {destination}.
            Self::SplitEdge(this, source, destination);
        } else {
            // {destination} is a Merge, and {source} just does a Goto; nothing
            // special to do.
            Block::AddPredecessor(destination, source);
        }
    }

    #[inline]
    pub unsafe fn FinalizeBlock(this: *mut Self) {
        Graph::Finalize(Self::output_graph(this), (*this).current_block_);
        (*this).current_block_ = std::ptr::null_mut::<Block>();
    }

    #[inline]
    pub unsafe fn CreateSinglePredecessorForLoop(this: *mut Self, loop_header: *mut Block) -> *mut Block {
        let old_predecessor = Block::LastPredecessor(loop_header);
        // Because we always split edges going to loop headers, we know that
        // {predecessor} ends with a Goto.
        let old_predecessor_goto: *mut GotoOp = Operation::Cast_GotoOp(
            Block::turboshaft_LastOperation_Graph_ref_const_70277(old_predecessor, Self::output_graph(this)),
        );
        let single_loop_predecessor = Self::NewBlock(this);
        Block::SetKind(single_loop_predecessor, block_kind::kMerge);
        Block::SetOrigin(single_loop_predecessor, Block::OriginForLoopHeader(loop_header));
        // Re-routing the final Goto of {old_predecessor} to go to
        // {single_predecessor} instead of {loop_header}.
        Block::AddPredecessor(single_loop_predecessor, old_predecessor);
        (*old_predecessor_goto).destination = single_loop_predecessor;
        // Resetting the predecessors of {loop_header}: it will now have a single
        // predecessor, {old_predecessor}, which isn't bound yet. (and which will be
        // bound automatically in Bind)
        Block::ResetAllPredecessors(loop_header);
        Block::AddPredecessor(loop_header, single_loop_predecessor);
        Block::SetSingleLoopPredecessor(loop_header, single_loop_predecessor);
        single_loop_predecessor
    }

    #[inline]
    pub unsafe fn AddLoopPredecessor(this: *mut Self, single_predecessor: *mut Block, new_predecessor: *mut Block) {
        let new_predecessor_goto: *mut GotoOp = Operation::Cast_GotoOp(
            Block::turboshaft_LastOperation_Graph_ref_const_70277(new_predecessor, Self::output_graph(this)),
        );
        (*new_predecessor_goto).destination = single_predecessor;
        Block::AddPredecessor(single_predecessor, new_predecessor);
    }

    // Insert a new Block between {source} and {destination}, in order to maintain
    // the split-edge form.
    #[inline]
    pub unsafe fn SplitEdge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::NewBlock(this);
        Block::SetKind(intermediate_block, block_kind::kBranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::AddPredecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op: *mut Operation =
            Graph::Get(Self::output_graph(this), Graph::PreviousIndex(Self::output_graph(this), Block::end(source)));
        match (*op).opcode {
            opcode::kBranch => {
                let branch: *mut BranchOp = Operation::Cast_BranchOp(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            opcode::kCheckException => {
                let catch_exception_op: *mut CheckExceptionOp = Operation::Cast_CheckExceptionOp(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::BindReachable(this, intermediate_block);
                    Block::SetOrigin(intermediate_block, Block::OriginForBlockEnd(source));
                    AssemblerOpInterface_4a7d::CatchBlockBegin(
                        &raw mut (*this).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    );
                    AssemblerOpInterface_4a7d::Goto(
                        &raw mut (*this).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                        destination,
                    );
                    return;
                } else {
                    let handler = find_if_EffectHandler_ptr_Lambda(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        Assembler_e670_SplitEdge_Lambda { destination },
                    );
                    (*handler).block = intermediate_block;
                    Self::BindReachable(this, intermediate_block);
                    Block::SetOrigin(intermediate_block, Block::OriginForBlockEnd(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterface_4a7d::CatchBlockBegin(
                        &raw mut (*this).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    );
                    AssemblerOpInterface_4a7d::Goto(
                        &raw mut (*this).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                        destination,
                    );
                    return;
                }
            }
            opcode::kSwitch => {
                let switch_op: *mut SwitchOp = Operation::Cast_SwitchOp(op);
                let mut found: bool = false;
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
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        Self::BindReachable(this, intermediate_block);
        Block::SetOrigin(intermediate_block, Block::OriginForBlockEnd(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterface_4a7d::Goto(
            &raw mut (*this).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            destination,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Assembler_e670_SplitEdge_Lambda {
    pub destination: *mut Block,
}

impl Assembler_e670_SplitEdge_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, handler: *const EffectHandler) -> bool {
        (*handler).block == (*this).destination
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CatchScopeImpl_3e2b {
    pub assembler_: *mut Assembler_e670,
    pub previous_catch_block_: *mut Block,
}

impl rt::Destroy for CatchScopeImpl_3e2b {
    #[inline(always)]
    unsafe fn destroy(this: *mut CatchScopeImpl_3e2b) { CatchScopeImpl_3e2b::dtor(this) }
}

impl CatchScopeImpl_3e2b {
    #[inline]
    pub unsafe fn new(assembler: *mut Assembler_e670, catch_block: *mut Block) -> Self {
        let this = Self { assembler_: assembler, previous_catch_block_: (*assembler).current_catch_block_ };
        (*this.assembler_).current_catch_block_ = catch_block;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).assembler_).current_catch_block_ = (*this).previous_catch_block_; }
}
