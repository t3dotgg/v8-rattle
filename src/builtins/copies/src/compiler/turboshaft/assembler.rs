// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/assembler.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::include::v8_internal::{ExternalPointerTag, kSmiShiftSize, kSmiTag, kSmiTagMask, kSmiTagSize};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::find_if::__Cr_find_if_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_12fd3;
use crate::lib::__functional::function::__Cr_function_fn_f9fd1;
use crate::lib::__math::traits::{isnan, isnan_f64};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::integer_sequence::integer_sequence_usize_0;
use crate::lib::sstream::ostringstream;
use crate::lib::string::basic_string;
use crate::lib::tuple::{
    __Cr_get_T_1086_a7505, __Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_V_Float64, tuple_V_Word32,
    tuple_bool_LoopLabel_Label, tuple_bool_V_BigInt, tuple_bool_V_Boolean, tuple_bool_V_Float64, tuple_bool_V_Number,
    tuple_bool_V_Object, tuple_bool_V_String_, tuple_bool_V_Word32, tuple_bool_bb91, tuple_cat_tuple_bool_ref,
};
use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::{Use, base_bit_cast_T_144_2b5b3};
use crate::src::base::small_vector::{
    SmallVector_V_Any_8, SmallVector_V_BigInt_2, SmallVector_V_Boolean_2, SmallVector_V_Float64_2,
    SmallVector_V_Object_2, SmallVector_V_String__2, SmallVector_V_Word32_2, base_SmallVector_fb147,
    base_kInlineSize_d7631, base_kInlineSize_ff5f3,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{
    Vector_V_Float64, Vector_V_Word32, base_VectorOf_T_256_5c07f, base_VectorOf_T_usize_249_a1b3f, base_Vector_02473,
    base_Vector_d161b,
};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::copies::lib::tuple::{apply_Lambda_42c1, apply_Lambda_e992};
use crate::src::builtins::copies::src::compiler::turboshaft::index::V_Smi_rep_;
use crate::src::builtins::copies::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_7556_ReduceAllocateContinuation, UniformReducerAdapter_7556_ReduceBranchContinuation,
    UniformReducerAdapter_7556_ReduceCallContinuation, UniformReducerAdapter_7556_ReduceChangeContinuation,
    UniformReducerAdapter_7556_ReduceCommentContinuation, UniformReducerAdapter_7556_ReduceComparisonContinuation,
    UniformReducerAdapter_7556_ReduceConstantContinuation, UniformReducerAdapter_7556_ReduceFloatUnaryContinuation,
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
    UniformReducerAdapter_7556_ReduceStoreContinuation, UniformReducerAdapter_7556_ReduceTaggedBitcastContinuation,
    UniformReducerAdapter_7556_ReduceTailCallContinuation, UniformReducerAdapter_7556_ReduceUnreachableContinuation,
};
use crate::src::builtins::number_builtins_reducer::NumberBuiltinsReducer_5626;
use crate::src::codegen::code_factory::CodeFactory;
use crate::src::codegen::external_reference::ExternalReference;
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
use crate::src::compiler::turboshaft::access_builder::{
    AccessBuilderTS, ElementAccessTS_SeqTwoByteString_Word32, FieldAccessTS,
};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, AssemblerOpInterface_ControlFlowHelper_IfState,
    CanonicalizeEmbeddedBuiltinsConstantIfNeededImpl, CatchScopeImpl, ConditionWithHint, ConditionalGotoStatus,
    EmitProjectionReducer_5904, GraphEmitter_b11c, LabelBase_0_Float64, LabelBase_0_Float64_BlockData,
    LabelBase_0_Number, LabelBase_0_Number_BlockData, LabelBase_0_Union_HeapNumber_Undefined,
    LabelBase_0_Union_HeapNumber_Undefined_BlockData, LabelBase_0_Word32, LabelBase_0_Word32_BlockData,
    LabelBase_Likelyness, Label_Number, Label_Union_HeapNumber_Undefined, MakeShadowy, MakeShadowy_Any, MakeShadowy_T,
    MakeShadowy_Vector_const_OpIndex, ReducerBase, ResolveAll, ResolveAll_be5b_Lambda, ResolveAll_cd98_Lambda,
    ScopedVar, Uninitialized, Var, Var_Word64_4820, kBranch, kGotoDestination, kLikely, kUnknown, kUnlikely,
    turboshaft_Assembler_SplitEdge_Lambda_6311_2f01b, turboshaft_LabelBase_BlockData_d9c59,
    turboshaft_LabelBase_BlockData_e18bb, turboshaft_LabelBase_d9fa1, turboshaft_LabelBase_e0b1d,
    turboshaft_Label_12b82, turboshaft_Label_6dde7, turboshaft_LoopLabel_cdac9,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    builtin_Descriptor, builtin_NonNumberToNumeric, builtin_NonNumberToNumeric_Arguments,
};
use crate::src::compiler::turboshaft::call_descriptors_util::CallDescriptorBuilder;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::{Block, Graph, block_kind};
use crate::src::compiler::turboshaft::index::{
    Any, CallTarget, ConstOrV, ConstOrV_Float32_f32, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize,
    Float, FloatWithBits, LazyFrameState, None_, OpIndex, OptionalOpIndex, OptionalV, ShadowyOpIndex,
    ShadowyOpIndexVectorWrapper, UntaggedUnion, V, V_AnyFrameState, V_AnyOrNone, V_HeapObject_rep_, V_Number,
    V_Object_rep_, V_Union_HeapNumber_Undefined, V_Untagged, V_Word64_rep_, Word, Word32Pair, WordWithBits,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, BranchOp, CallOp, CatchBlockBeginOp, ChangeOp, ChangeOp_Assumption, ChangeOp_Kind, CheckExceptionOp,
    CommentOp, ComparisonOp, ComparisonOp_Kind, ConstantOp, ConstantOp_Kind, ConstantOp_Storage,
    ConvertUntaggedToJSPrimitiveOp_InputInterpretation, ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind, DidntThrowOp,
    EffectHandler, FloatBinopOp, FloatBinopOp_Kind, FloatUnaryOp, FloatUnaryOp_Kind, FrameConstantOp,
    FrameConstantOp_Kind, FrameStateOp, GotoOp, LoadExternalPointerOp, LoadOp, LoadOp_Kind, LoadRootRegisterOp,
    MakeTupleOp, NumericKind, OpEffects, Operation, OperationT, OverflowCheckedBinopOp, OverflowCheckedBinopOp_Kind,
    ParameterOp, PendingLoopPhiOp, PhiOp, ProjectionOp, RttCanonOp, ShiftOp, ShiftOp_Kind, StoreOp,
    SupportedOperations, SwitchOp, TSCallDescriptor, TaggedBitcastOp, TaggedBitcastOp_Kind, TailCallOp, UnreachableOp,
    WordBinopOp, WordBinopOp_Kind, change_op_assumption, change_op_kind, comparison_op_kind, constant_op_kind,
    convert_untagged_to_js_primitive_op_input_interpretation, convert_untagged_to_js_primitive_op_js_primitive_kind,
    float_binop_op_kind, float_unary_op_kind, frame_constant_op_kind, numeric_kind, opcode, opcode_,
    overflow_checked_binop_op_kind, shift_op_kind, tagged_bitcast_op_kind, word_binop_op_kind,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, turboshaft_pipeline_kind};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    kEffects, runtime_BigIntUnaryOp, runtime_BigIntUnaryOp_Arguments, runtime_Descriptor, runtime_ReThrow,
    runtime_ReThrow_Arguments,
};
use crate::src::compiler::turboshaft::sidetable::{GrowingOpIndexSidetable, GrowingSidetable};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_7556;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::write_barrier_kind::{WriteBarrierKind, kMapWriteBarrier};
use crate::src::copies::lib::tuple::{
    make_tuple_bool_ref_LoopLabel_Label, tuple_cat_tuple_bool_6cdd, tuple_cat_tuple_bool_tuple_V_BigInt,
    tuple_cat_tuple_bool_tuple_V_Boolean, tuple_cat_tuple_bool_tuple_V_Float64, tuple_cat_tuple_bool_tuple_V_Number,
    tuple_cat_tuple_bool_tuple_V_Object, tuple_cat_tuple_bool_tuple_V_String_, tuple_cat_tuple_bool_tuple_V_Word32,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::interpreter::interpreter_generator_tsa::BytecodeHandlerReducer_57de;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqTwoByteString, String_};
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::objects::union::{JSPrimitive, MaybeObject, Numeric};
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::trusted_pointer_tag::{TrustedPointerTag, kTrustedPointerNullTag};
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::memcopy::MemCopy;
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::zone::zone::Zone;
use rt::offset_of;

pub unsafe fn ResolveAll_be5b(
    assembler: *mut Assembler_e670,
    const_or_values: *const __Cr_tuple_39ed7<ConstOrV_Float64_f64>,
) -> tuple_V_Float64 {
    apply_Lambda_42c1(&mut ResolveAll_be5b_Lambda { assembler, _of: std::marker::PhantomData }, const_or_values)
}

pub unsafe fn ResolveAll_cd98(
    assembler: *mut Assembler_e670,
    const_or_values: *const __Cr_tuple_39ed7<ConstOrV_Word32_u32>,
) -> tuple_V_Word32 {
    apply_Lambda_e992(&mut ResolveAll_cd98_Lambda { assembler, _of: std::marker::PhantomData }, const_or_values)
}

impl ResolveAll_be5b_Lambda {
    #[inline]
    pub unsafe fn detail_call_const_ConstOrV_Float64_f64_ConstOrV_Float64_f64_ref_const_368_a17ae(
        this: *const Self,
        args: *const ConstOrV_Float64_f64,
    ) -> tuple_V_Float64 {
        tuple_V_Float64::__Cr_new_T_617_7c417(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(
                &raw mut (*(*this).assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                args,
            ),
        )
    }
}

impl ResolveAll_cd98_Lambda {
    #[inline]
    pub unsafe fn detail_call_const_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ref_const_368_4ab45(
        this: *const Self,
        args: *const ConstOrV_Word32_u32,
    ) -> tuple_V_Word32 {
        tuple_V_Word32::__Cr_new_T_617_7c417(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(
                &raw mut (*(*this).assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                args,
            ),
        )
    }
}

impl turboshaft_LabelBase_d9fa1<false> {
    #[inline]
    pub unsafe fn GotoIf_7a01(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        condition: OpIndex,
        mut hint: BranchHint,
        values: *const __Cr_tuple_ae173,
    ) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        // We give the block likelyness a preference here.
        if (*this).data_.likelyness == kLikely {
            hint = branch_hint::kTrue;
        }
        if (*this).data_.likelyness == kUnlikely {
            hint = branch_hint::kFalse;
        }
        if (AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_GotoIf_V_Word32_Block_ptr_BranchHint_f08a0(&raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, V::<WordWithBits<32>>::new_OpIndex(condition), (*this).data_.block, hint) & kGotoDestination) as i32 != 0 {
            Self::RecordValues(current_block, &raw mut (*this).data_, *values);
        }
    }

    #[inline]
    pub unsafe fn GotoIfNot_53f3(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        condition: OpIndex,
        mut hint: BranchHint,
        values: *const __Cr_tuple_ae173,
    ) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump_ = true;
        let current_block = Assembler_e670::current_block(assembler);
        // We give the block likelyness a preference here.
        if (*this).data_.likelyness == kLikely {
            hint = branch_hint::kFalse;
        }
        if (*this).data_.likelyness == kUnlikely {
            hint = branch_hint::kTrue;
        }
        if (AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_GotoIfNot_V_Word32_Block_ptr_BranchHint_7eb9d(&raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, V::<WordWithBits<32>>::new_OpIndex(condition), (*this).data_.block, hint) & kGotoDestination) as i32 != 0 {
            Self::RecordValues(current_block, &raw mut (*this).data_, *values);
        }
    }
}

impl turboshaft_LabelBase_e0b1d<false, BigInt> {
    #[inline]
    pub unsafe fn Bind_5757(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_BigInt {
        if !Assembler_e670::Bind(assembler, (*this).data_.block, bind_location) {
            return tuple_cat_tuple_bool_tuple_V_BigInt(
                &mut __Cr_tuple_39ed7::<bool>::__Cr_new_T_617_7c417(false),
                &mut __Cr_tuple_39ed7::<V<BigInt>>::__Cr_new_583_fc051(),
            );
        }
        tuple_cat_tuple_bool_tuple_V_BigInt(
            &mut __Cr_tuple_39ed7::<bool>::__Cr_new_T_617_7c417(true),
            &mut Self::MaterializePhis_4e58(this, assembler),
        )
    }

    #[inline]
    pub unsafe fn MaterializePhis_4e58(this: *mut Self, assembler: *mut Assembler_e670) -> __Cr_tuple_39ed7<V<BigInt>> {
        Self::MaterializePhisImpl_20ef(assembler, &raw mut (*this).data_, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline]
    pub unsafe fn MaterializePhisImpl_20ef(
        assembler: *mut Assembler_e670,
        data: *mut turboshaft_LabelBase_BlockData_d9c59<false, BigInt>,
        p3: integer_sequence_usize_0,
    ) -> __Cr_tuple_39ed7<V<BigInt>> {
        let predecessor_count = Block::PredecessorCount((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        // If this block does not have any predecessors, we shouldn't call this.
        // With 1 predecessor, we don't need any Phis.
        if predecessor_count == 1 {
            return __Cr_tuple_39ed7::<V<BigInt>>::__Cr_new_T_617_7c417(*SmallVector_V_BigInt_2::op_index(
                __Cr_get_T_1086_a7505::<SmallVector_V_BigInt_2>(&raw mut (*data).recorded_values),
                0,
            ));
        }
        // Construct Phis.
        __Cr_tuple_39ed7::<V<BigInt>>::__Cr_new_T_617_7c417(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Phi_BigInt_Vector_V_BigInt_ref_4310_2d10e(&raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &base_VectorOf_T_256_5c07f::<V<BigInt>, 2>(__Cr_get_T_1086_a7505::<SmallVector_V_BigInt_2>(&raw mut (*data).recorded_values))))
    }
}

impl turboshaft_LabelBase_e0b1d<false, Boolean> {
    #[inline]
    pub unsafe fn Bind_f993(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_Boolean {
        if !Assembler_e670::Bind(assembler, (*this).data_.block, bind_location) {
            return tuple_cat_tuple_bool_tuple_V_Boolean(
                &mut __Cr_tuple_39ed7::<bool>::__Cr_new_T_617_7c417(false),
                &mut __Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_583_fc051(),
            );
        }
        tuple_cat_tuple_bool_tuple_V_Boolean(
            &mut __Cr_tuple_39ed7::<bool>::__Cr_new_T_617_7c417(true),
            &mut Self::MaterializePhis_f6f4(this, assembler),
        )
    }

    #[inline]
    pub unsafe fn MaterializePhis_f6f4(
        this: *mut Self,
        assembler: *mut Assembler_e670,
    ) -> __Cr_tuple_39ed7<V<Boolean>> {
        Self::MaterializePhisImpl_9860(assembler, &raw mut (*this).data_, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline]
    pub unsafe fn MaterializePhisImpl_9860(
        assembler: *mut Assembler_e670,
        data: *mut turboshaft_LabelBase_BlockData_d9c59<false, Boolean>,
        p3: integer_sequence_usize_0,
    ) -> __Cr_tuple_39ed7<V<Boolean>> {
        let predecessor_count = Block::PredecessorCount((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        // If this block does not have any predecessors, we shouldn't call this.
        // With 1 predecessor, we don't need any Phis.
        if predecessor_count == 1 {
            return __Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_7c417(*SmallVector_V_Boolean_2::op_index(
                __Cr_get_T_1086_a7505::<SmallVector_V_Boolean_2>(&raw mut (*data).recorded_values),
                0,
            ));
        }
        // Construct Phis.
        __Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_7c417(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Phi_Boolean_Vector_V_Boolean_ref_4310_6ba75(&raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &base_VectorOf_T_256_5c07f::<V<Boolean>, 2>(__Cr_get_T_1086_a7505::<SmallVector_V_Boolean_2>(&raw mut (*data).recorded_values))))
    }
}

impl turboshaft_LabelBase_e0b1d<false, Object> {
    #[inline]
    pub unsafe fn Bind_330b(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_Object {
        if !Assembler_e670::Bind(assembler, (*this).data_.block, bind_location) {
            return tuple_cat_tuple_bool_tuple_V_Object(
                &mut __Cr_tuple_39ed7::<bool>::__Cr_new_T_617_7c417(false),
                &mut __Cr_tuple_39ed7::<V<Object>>::__Cr_new_583_fc051(),
            );
        }
        tuple_cat_tuple_bool_tuple_V_Object(
            &mut __Cr_tuple_39ed7::<bool>::__Cr_new_T_617_7c417(true),
            &mut Self::MaterializePhis_1791(this, assembler),
        )
    }

    #[inline]
    pub unsafe fn MaterializePhis_1791(this: *mut Self, assembler: *mut Assembler_e670) -> __Cr_tuple_39ed7<V<Object>> {
        Self::MaterializePhisImpl_f673(assembler, &raw mut (*this).data_, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline]
    pub unsafe fn MaterializePhisImpl_f673(
        assembler: *mut Assembler_e670,
        data: *mut turboshaft_LabelBase_BlockData_d9c59<false, Object>,
        p3: integer_sequence_usize_0,
    ) -> __Cr_tuple_39ed7<V<Object>> {
        let predecessor_count = Block::PredecessorCount((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        // If this block does not have any predecessors, we shouldn't call this.
        // With 1 predecessor, we don't need any Phis.
        if predecessor_count == 1 {
            return __Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(*SmallVector_V_Object_2::op_index(
                __Cr_get_T_1086_a7505::<SmallVector_V_Object_2>(&raw mut (*data).recorded_values),
                0,
            ));
        }
        // Construct Phis.
        __Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Phi_Object_Vector_V_Object_ref_4310_c7fad(&raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &base_VectorOf_T_256_5c07f::<V<Object>, 2>(__Cr_get_T_1086_a7505::<SmallVector_V_Object_2>(&raw mut (*data).recorded_values))))
    }
}

impl turboshaft_LabelBase_e0b1d<false, String_> {
    #[inline]
    pub unsafe fn Bind_c60a(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_String_ {
        if !Assembler_e670::Bind(assembler, (*this).data_.block, bind_location) {
            return tuple_cat_tuple_bool_tuple_V_String_(
                &mut __Cr_tuple_39ed7::<bool>::__Cr_new_T_617_7c417(false),
                &mut __Cr_tuple_39ed7::<V<String_>>::__Cr_new_583_fc051(),
            );
        }
        tuple_cat_tuple_bool_tuple_V_String_(
            &mut __Cr_tuple_39ed7::<bool>::__Cr_new_T_617_7c417(true),
            &mut Self::MaterializePhis_ac4d(this, assembler),
        )
    }

    #[inline]
    pub unsafe fn MaterializePhis_ac4d(
        this: *mut Self,
        assembler: *mut Assembler_e670,
    ) -> __Cr_tuple_39ed7<V<String_>> {
        Self::MaterializePhisImpl_1535(assembler, &raw mut (*this).data_, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline]
    pub unsafe fn MaterializePhisImpl_1535(
        assembler: *mut Assembler_e670,
        data: *mut turboshaft_LabelBase_BlockData_d9c59<false, String_>,
        p3: integer_sequence_usize_0,
    ) -> __Cr_tuple_39ed7<V<String_>> {
        let predecessor_count = Block::PredecessorCount((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        // If this block does not have any predecessors, we shouldn't call this.
        // With 1 predecessor, we don't need any Phis.
        if predecessor_count == 1 {
            return __Cr_tuple_39ed7::<V<String_>>::__Cr_new_T_617_7c417(*SmallVector_V_String__2::op_index(
                __Cr_get_T_1086_a7505::<SmallVector_V_String__2>(&raw mut (*data).recorded_values),
                0,
            ));
        }
        // Construct Phis.
        __Cr_tuple_39ed7::<V<String_>>::__Cr_new_T_617_7c417(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Phi_String__Vector_V_String__ref_4310_41391(&raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &base_VectorOf_T_256_5c07f::<V<String_>, 2>(__Cr_get_T_1086_a7505::<SmallVector_V_String__2>(&raw mut (*data).recorded_values))))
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
                &mut __Cr_tuple_39ed7::<bool>::__Cr_new_T_617_7c417(false),
                &mut __Cr_tuple_39ed7::<V_Union_HeapNumber_Undefined>::__Cr_new_583_fc051(),
            );
        }
        tuple_cat_tuple_bool_6cdd(
            &mut __Cr_tuple_39ed7::<bool>::__Cr_new_T_617_7c417(true),
            &mut Self::MaterializePhis_df7a(this, assembler),
        )
    }

    #[inline]
    pub unsafe fn MaterializePhis_df7a(
        this: *mut Self,
        assembler: *mut Assembler_e670,
    ) -> __Cr_tuple_39ed7<V_Union_HeapNumber_Undefined> {
        Self::MaterializePhisImpl_91c3(assembler, &raw mut (*this).data_, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline]
    pub unsafe fn MaterializePhisImpl_91c3(
        assembler: *mut Assembler_e670,
        data: *mut LabelBase_0_Union_HeapNumber_Undefined_BlockData,
        p3: integer_sequence_usize_0,
    ) -> __Cr_tuple_39ed7<V_Union_HeapNumber_Undefined> {
        let predecessor_count = Block::PredecessorCount((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        // If this block does not have any predecessors, we shouldn't call this.
        // With 1 predecessor, we don't need any Phis.
        if predecessor_count == 1 {
            return __Cr_tuple_39ed7::<V_Union_HeapNumber_Undefined>::__Cr_new_T_617_7c417(*<base_SmallVector_fb147<
                V_Union_HeapNumber_Undefined,
                2,
            >>::op_index(
                __Cr_get_T_1086_a7505::<base_SmallVector_fb147<V_Union_HeapNumber_Undefined, 2>>(
                    &raw mut (*data).recorded_values,
                ),
                0,
            ));
        }
        // Construct Phis.
        __Cr_tuple_39ed7::<V_Union_HeapNumber_Undefined>::__Cr_new_T_617_7c417(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Phi_Union_HeapNumber_Undefined_Vector_V_Union_HeapNumber_Undefined_ref_4310_ec1a5(&raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &base_VectorOf_T_256_5c07f::<V_Union_HeapNumber_Undefined, 2>(__Cr_get_T_1086_a7505::<base_SmallVector_fb147<V_Union_HeapNumber_Undefined, 2>>(&raw mut (*data).recorded_values))))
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
                &mut __Cr_tuple_39ed7::<bool>::__Cr_new_T_617_7c417(false),
                &mut __Cr_tuple_39ed7::<V_Number>::__Cr_new_583_fc051(),
            );
        }
        tuple_cat_tuple_bool_tuple_V_Number(
            &mut __Cr_tuple_39ed7::<bool>::__Cr_new_T_617_7c417(true),
            &mut Self::MaterializePhis_7131(this, assembler),
        )
    }

    #[inline]
    pub unsafe fn MaterializePhis_7131(this: *mut Self, assembler: *mut Assembler_e670) -> __Cr_tuple_39ed7<V_Number> {
        Self::MaterializePhisImpl_f277(assembler, &raw mut (*this).data_, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline]
    pub unsafe fn MaterializePhisImpl_f277(
        assembler: *mut Assembler_e670,
        data: *mut LabelBase_0_Number_BlockData,
        p3: integer_sequence_usize_0,
    ) -> __Cr_tuple_39ed7<V_Number> {
        let predecessor_count = Block::PredecessorCount((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        // If this block does not have any predecessors, we shouldn't call this.
        // With 1 predecessor, we don't need any Phis.
        if predecessor_count == 1 {
            return __Cr_tuple_39ed7::<V_Number>::__Cr_new_T_617_7c417(
                *<base_SmallVector_fb147<V_Number, 2>>::op_index(
                    __Cr_get_T_1086_a7505::<base_SmallVector_fb147<V_Number, 2>>(&raw mut (*data).recorded_values),
                    0,
                ),
            );
        }
        // Construct Phis.
        __Cr_tuple_39ed7::<V_Number>::__Cr_new_T_617_7c417(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Phi_Number_Vector_V_Number_ref_4310_f6177(&raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &base_VectorOf_T_256_5c07f::<V_Number, 2>(__Cr_get_T_1086_a7505::<base_SmallVector_fb147<V_Number, 2>>(&raw mut (*data).recorded_values))))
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
                &mut __Cr_tuple_39ed7::<bool>::__Cr_new_T_617_7c417(false),
                &mut tuple_V_Float64::__Cr_new_583_fc051(),
            );
        }
        tuple_cat_tuple_bool_tuple_V_Float64(
            &mut __Cr_tuple_39ed7::<bool>::__Cr_new_T_617_7c417(true),
            &mut Self::MaterializePhis_a9a4(this, assembler),
        )
    }

    #[inline]
    pub unsafe fn MaterializePhis_a9a4(this: *mut Self, assembler: *mut Assembler_e670) -> tuple_V_Float64 {
        Self::MaterializePhisImpl_cc67(assembler, &raw mut (*this).data_, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline]
    pub unsafe fn MaterializePhisImpl_cc67(
        assembler: *mut Assembler_e670,
        data: *mut LabelBase_0_Float64_BlockData,
        p3: integer_sequence_usize_0,
    ) -> tuple_V_Float64 {
        let predecessor_count = Block::PredecessorCount((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        // If this block does not have any predecessors, we shouldn't call this.
        // With 1 predecessor, we don't need any Phis.
        if predecessor_count == 1 {
            return tuple_V_Float64::__Cr_new_T_617_7c417(*SmallVector_V_Float64_2::op_index(
                __Cr_get_T_1086_a7505::<SmallVector_V_Float64_2>(&raw mut (*data).recorded_values),
                0,
            ));
        }
        // Construct Phis.
        tuple_V_Float64::__Cr_new_T_617_7c417(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Phi_Float64_Vector_V_Float64_ref_4310_6ad07(&raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &base_VectorOf_T_256_5c07f::<V<FloatWithBits<64>>, 2>(__Cr_get_T_1086_a7505::<SmallVector_V_Float64_2>(&raw mut (*data).recorded_values))))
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
                &mut __Cr_tuple_39ed7::<bool>::__Cr_new_T_617_7c417(false),
                &mut tuple_V_Word32::__Cr_new_583_fc051(),
            );
        }
        tuple_cat_tuple_bool_tuple_V_Word32(
            &mut __Cr_tuple_39ed7::<bool>::__Cr_new_T_617_7c417(true),
            &mut Self::MaterializePhis_3f15(this, assembler),
        )
    }

    #[inline]
    pub unsafe fn MaterializePhis_3f15(this: *mut Self, assembler: *mut Assembler_e670) -> tuple_V_Word32 {
        Self::MaterializePhisImpl_fa04(assembler, &raw mut (*this).data_, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline]
    pub unsafe fn MaterializePhisImpl_fa04(
        assembler: *mut Assembler_e670,
        data: *mut LabelBase_0_Word32_BlockData,
        p3: integer_sequence_usize_0,
    ) -> tuple_V_Word32 {
        let predecessor_count = Block::PredecessorCount((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        // If this block does not have any predecessors, we shouldn't call this.
        // With 1 predecessor, we don't need any Phis.
        if predecessor_count == 1 {
            return tuple_V_Word32::__Cr_new_T_617_7c417(*SmallVector_V_Word32_2::op_index(
                __Cr_get_T_1086_a7505::<SmallVector_V_Word32_2>(&raw mut (*data).recorded_values),
                0,
            ));
        }
        // Construct Phis.
        tuple_V_Word32::__Cr_new_T_617_7c417(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Phi_Word32_Vector_V_Word32_ref_4310_f5d42(&raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &base_VectorOf_T_256_5c07f::<V<WordWithBits<32>>, 2>(__Cr_get_T_1086_a7505::<SmallVector_V_Word32_2>(&raw mut (*data).recorded_values))))
    }
}

impl turboshaft_Label_12b82 {
    #[inline]
    pub unsafe fn ctor_622b(
        this: *mut Self,
        reducer: *mut FeedbackCollectorReducer_35d3,
        likelyness: LabelBase_Likelyness,
        l: SourceLocation,
    ) {
        turboshaft_LabelBase_d9fa1::<false>::ctor_Block_ptr(
            this as *mut turboshaft_LabelBase_d9fa1<false>,
            Assembler_e670::NewBlock(FeedbackCollectorReducer_35d3::Asm(reducer)),
            likelyness,
            l,
        );
    }

    #[inline]
    pub unsafe fn ctor_f7af(
        this: *mut Self,
        reducer: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        likelyness: LabelBase_Likelyness,
        l: SourceLocation,
    ) {
        turboshaft_LabelBase_d9fa1::<false>::ctor_Block_ptr(
            this as *mut turboshaft_LabelBase_d9fa1<false>,
            Assembler_e670::NewBlock(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::Asm(reducer)),
            likelyness,
            l,
        );
    }

    #[inline]
    pub unsafe fn ctor_af04(
        this: *mut Self,
        reducer: *mut MachineLoweringReducer<VariableReducer<EmitProjectionReducer_5904>>,
        likelyness: LabelBase_Likelyness,
        l: SourceLocation,
    ) {
        turboshaft_LabelBase_d9fa1::<false>::ctor_Block_ptr(
            this as *mut turboshaft_LabelBase_d9fa1<false>,
            Assembler_e670::NewBlock(MachineLoweringReducer::<VariableReducer<EmitProjectionReducer_5904>>::Asm::<
                Assembler_e670,
            >(reducer)),
            likelyness,
            l,
        );
    }
}

impl turboshaft_LoopLabel_cdac9 {
    #[inline]
    pub unsafe fn ctor_f3b8(
        this: *mut Self,
        reducer: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        def_location: SourceLocation,
    ) {
        turboshaft_LabelBase_d9fa1::<true>::ctor_Block_ptr(
            this as *mut turboshaft_LabelBase_d9fa1<true>,
            Assembler_e670::NewBlock(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::Asm(reducer)),
            kUnknown,
            def_location,
        );
        turboshaft_LabelBase_BlockData_e18bb::<true>::ctor_Block_ptr(
            &raw mut (*this).loop_header_data_,
            Assembler_e670::NewLoopHeader(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::Asm(reducer)),
            kUnknown,
            def_location,
        );
        (*this).pending_loop_phis_ = __Cr_optional_15d95::<__Cr_tuple_ae173>::__Cr_new_0c043();
    }

    #[inline]
    pub unsafe fn Goto_5ed7(this: *mut Self, assembler: *mut Assembler_e670, values: *const __Cr_tuple_ae173) {
        if Assembler_e670::generating_unreachable_operations(assembler) {
            return;
        }
        if !Block::IsBound((*this).loop_header_data_.block) {
            // If the loop header is not bound yet, we have the forward edge to the
            // loop.
            let current_block = Assembler_e670::current_block(assembler);
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Goto_Block_ptr_e4b3f(
                &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                (*this).loop_header_data_.block,
            );
            turboshaft_LabelBase_d9fa1::<true>::RecordValues(
                current_block,
                &raw mut (*this).loop_header_data_,
                *values,
            );
        } else {
            // We have a jump back to the loop header and wire it to the single
            // backedge block.
            turboshaft_LabelBase_d9fa1::<true>::Goto_Assembler_e670_ref(
                this as *mut turboshaft_LabelBase_d9fa1<true>,
                assembler,
                values,
            );
        }
    }

    #[inline]
    pub unsafe fn BindLoop_622d(
        this: *mut Self,
        assembler: *mut Assembler_e670,
        bind_location: SourceLocation,
    ) -> __Cr_tuple_39ed7<bool> {
        if !Assembler_e670::Bind(assembler, (*this).loop_header_data_.block, bind_location) {
            return tuple_cat_tuple_bool_ref(
                &mut __Cr_tuple_39ed7::<bool>::__Cr_new_T_617_7c417(false),
                rt::zeroed!(__Cr_tuple_ae173),
            );
        }
        let mut pending_loop_phis =
            Self::MaterializeLoopPhis::<Assembler_e670>(assembler, &raw mut (*this).loop_header_data_);
        __Cr_optional_15d95::<__Cr_tuple_ae173>::op_assign_tuple_ref_0(
            &raw mut (*this).pending_loop_phis_,
            &raw mut pending_loop_phis,
        );
        tuple_cat_tuple_bool_ref(&mut __Cr_tuple_39ed7::<bool>::__Cr_new_T_617_7c417(true), pending_loop_phis)
    }

    #[inline]
    pub unsafe fn EndLoop_0aa3(this: *mut Self, assembler: *mut Assembler_e670) {
        // First, we need to bind the backedge block.
        let mut bind_result = turboshaft_LabelBase_d9fa1::<true>::Bind_Assembler_e670_ref(
            this as *mut turboshaft_LabelBase_d9fa1<true>,
            assembler,
            SourceLocation::CurrentIfDebug(),
        );
        // `Bind` returns a tuple with a `bool` as first entry that indicates
        // whether the block was bound. The rest of the tuple contains the phi
        // values. Check if this block was bound (aka is reachable).
        if *__Cr_get_T_1086_a7505::<bool>(&raw mut bind_result) {
            // The block is bound.
            // Now we build a jump from this block to the loop header.
            // Remove the "bound"-flag from the beginning of the tuple.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Goto_Block_ptr_e4b3f(
                &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                (*this).loop_header_data_.block,
            );
            // Finalize Phis in the loop header.
        }
        Assembler_e670::FinalizeLoop(assembler, (*this).loop_header_data_.block);
    }
}

impl Var<HeapObject, Assembler_e670> {
    #[inline]
    pub unsafe fn new_72b9(reducer: *mut BuiltinsReducer_3ab1) -> Self {
        Self::turboshaft_new_Assembler_e670_ref_d866c(BuiltinsReducer_3ab1::Asm(reducer))
    }

    #[inline]
    pub unsafe fn ctor_5951(this: *mut Self, reducer: *mut BuiltinsReducer_3ab1, initial_value: V<HeapObject>) {
        *this = Self::new_72b9(reducer);
        VariableReducer::<EmitProjectionReducer_5904>::turboshaft_SetVariable_Variable_OpIndex_ac55c(
            &raw mut (*(*this).assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base,
            (*this).base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::resolve_T::<HeapObject>(
                &raw mut (*(*this).assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                initial_value,
            )
            .base,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_new_Assembler_e670_ref_d866c(assembler: *mut Assembler_e670) -> Self {
        Self {
            base: VariableReducer::<EmitProjectionReducer_5904>::NewVariable(
                &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base,
                (*V_HeapObject_rep_.p()).base,
            ),
            assembler_: assembler,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_to_V_Object_Object_const_1055_dfc3c(this: *const Self) -> V<Object> {
        V::<Object>::new_T::<HeapObject>(Self::turboshaft_Get_const_5ddd3(this))
    }
}

impl Var<Object, Assembler_e670> {
    #[inline]
    pub unsafe fn new_c550(reducer: *mut BytecodeHandlerReducer_57de) -> Self {
        Self::turboshaft_new_Assembler_e670_ref_ea662(BytecodeHandlerReducer_57de::Asm(reducer))
    }

    #[inline]
    pub unsafe fn turboshaft_new_Assembler_e670_ref_ea662(assembler: *mut Assembler_e670) -> Self {
        Self {
            base: VariableReducer::<EmitProjectionReducer_5904>::NewVariable(
                &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base,
                (*V_Object_rep_.p()).base,
            ),
            assembler_: assembler,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_to_V_Object_Object_const_1055_56a4e(this: *const Self) -> V<Object> {
        Self::turboshaft_Get_const_5ddd3(this)
    }
}

impl Var<Smi, Assembler_e670> {
    #[inline]
    pub unsafe fn new_843e(reducer: *mut FeedbackCollectorReducer_35d3) -> Self {
        Self::turboshaft_new_Assembler_e670_ref_882a5(FeedbackCollectorReducer_35d3::Asm(reducer))
    }

    #[inline]
    pub unsafe fn turboshaft_new_Assembler_e670_ref_882a5(assembler: *mut Assembler_e670) -> Self {
        Self {
            base: VariableReducer::<EmitProjectionReducer_5904>::NewVariable(
                &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base,
                (*V_Smi_rep_.p()).base,
            ),
            assembler_: assembler,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Set_ConstOrV_Smi_Tagged_Smi(this: *mut Self, new_value: ConstOrV<Smi, Tagged_Smi>) {
        VariableReducer::<EmitProjectionReducer_5904>::turboshaft_SetVariable_Variable_OpIndex_ac55c(&raw mut (*(*this).assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base, (*this).base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_resolve_ConstOrV_Smi_Tagged_Smi_ref_8017e(&raw mut (*(*this).assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw const new_value).base);
    }

    #[inline]
    pub unsafe fn op_assign_ConstOrV_Smi_Tagged_Smi(this: *mut Self, new_value: ConstOrV<Smi, Tagged_Smi>) {
        Self::Set_ConstOrV_Smi_Tagged_Smi(this, new_value);
    }

    #[inline]
    pub unsafe fn to_V_Smi_Smi(this: *const Self) -> V<Smi> { Self::turboshaft_Get_const_5ddd3(this) }
}

impl Var_Word64_4820 {
    #[inline]
    pub unsafe fn new_d7c2(reducer: *mut BytecodeHandlerReducer_57de) -> Self {
        Self::turboshaft_new_Assembler_e670_ref_17a8e(BytecodeHandlerReducer_57de::Asm(reducer))
    }

    #[inline]
    pub unsafe fn turboshaft_new_Assembler_e670_ref_17a8e(assembler: *mut Assembler_e670) -> Self {
        Self {
            base: VariableReducer::<EmitProjectionReducer_5904>::NewVariable(
                &raw mut (*assembler).base_NumberBuiltinsReducer_5626.base.base.base.base,
                (*V_Word64_rep_.p()).base.base,
            ),
            assembler_: assembler,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Set_ConstOrV_Word64_usize_181be(this: *mut Self, new_value: ConstOrV_Word64_usize) {
        VariableReducer::<EmitProjectionReducer_5904>::turboshaft_SetVariable_Variable_OpIndex_ac55c(
            &raw mut (*(*this).assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base,
            (*this).base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_resolve_ConstOrV_Word64_usize_ref_94cc0(
                &raw mut (*(*this).assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                &raw const new_value,
            )
            .base,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_op_assign_ConstOrV_Word64_usize_1664f(this: *mut Self, new_value: ConstOrV_Word64_usize) {
        Self::turboshaft_Set_ConstOrV_Word64_usize_181be(this, new_value);
    }

    #[inline]
    pub unsafe fn turboshaft_to_V_Word64_Word64_const_1055_98130(this: *const Self) -> V<WordWithBits<64>> {
        Self::turboshaft_Get_const_5ddd3(this)
    }

    #[inline]
    pub unsafe fn turboshaft_to_OptionalOpIndex_const_0e566(this: *const Self) -> OptionalOpIndex {
        OptionalOpIndex::new_OpIndex(Self::turboshaft_Get_const_5ddd3(this).base)
    }
}

impl rt::Destroy for ScopedVar<HeapObject, Assembler_e670> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedVar<HeapObject, Assembler_e670>) {
        ScopedVar::<HeapObject, Assembler_e670>::turboshaft_dtor_63622(this)
    }
}

impl ScopedVar<HeapObject, Assembler_e670> {
    #[inline]
    pub unsafe fn ctor_BuiltinsReducer_3ab1_ptr(this: *mut Self, p1: *mut BuiltinsReducer_3ab1, p2: V<HeapObject>) {
        Var::<HeapObject, Assembler_e670>::ctor_5951(this as *mut Var<HeapObject, Assembler_e670>, p1, p2);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_63622(this: *mut Self) {
        // Explicitly mark the variable as invalid to avoid the creation of
        // unnecessary loop phis.
        VariableReducer::<EmitProjectionReducer_5904>::turboshaft_SetVariable_Variable_OpIndex_ac55c(
            &raw mut (*(*this).base.assembler_).base_NumberBuiltinsReducer_5626.base.base.base.base,
            (*this).base.base,
            OpIndex::Invalid(),
        );
    }
}

impl EmitProjectionReducer_5904 {
    #[inline]
    pub unsafe fn turboshaft_ctor_77079(this: *mut Self) {
        UniformReducerAdapter_7556::turboshaft_ctor_c0387(this as *mut UniformReducerAdapter_7556);
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceCatchBlockBegin_9d245(this: *mut Self) -> V<Object> {
        // CatchBlockBegin have a single output, so they never have projections,
        // but additionally split-edge can transform CatchBlockBeginOp into PhiOp,
        // which means that there is no guarantee here that Next::CatchBlockBegin is
        // indeed a CatchBlockBegin (which means that the .Cast<> of the generic
        // ReduceOperation could fail on CatchBlockBegin).
        ReducerBase::<GraphEmitter_b11c>::turboshaft_ReduceCatchBlockBegin_3f61a(
            this as *mut ReducerBase<GraphEmitter_b11c>,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_184_d4ef(
        this: *mut Self,
        args: V<WordWithBits<64>>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceAllocateContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_V_Word64_5805(args, args_2, args_3);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_AllocateOp_AllocateOp_ref_V_Any_1148_6d588(
            this,
            Operation::Cast_const::<AllocateOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_5_f119(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceBranchContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_V_Word32_e88b(args, args_2, args_3, args_4)
        .base;
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_BranchOp_BranchOp_ref_V_Any_1148_4f98b(
            this,
            Operation::Cast_const::<BranchOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_102_cda1(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: base_Vector_d161b<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceCallContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_V_CallTarget_2a11(args, args_2, args_3, args_4, args_5)
        .base;
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        // Operations that can throw are lowered to an Op+DidntThrow, and what we
        // get from Next::Reduce is the DidntThrow.
        Self::turboshaft_WrapInTupleIfNeeded_DidntThrowOp_DidntThrowOp_ref_V_Any_1148_d82f2(
            this,
            Operation::Cast_const::<DidntThrowOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_76_4413(
        this: *mut Self,
        args: V<FloatWithBits<64>>,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: FloatRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceChangeContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_V_Float64_Kind_7281(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_ChangeOp_ChangeOp_ref_V_Any_1148_04f26(
            this,
            Operation::Cast_const::<ChangeOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_112_ac63(this: *mut Self, args: *const i8) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceCommentContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_const_i8_ptr(args);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_CommentOp_CommentOp_ref_V_Any_1148_d5a23(
            this,
            Operation::Cast_const::<CommentOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_75_d069(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOp_Kind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceComparisonContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_OpIndex_OpIndex_19f2(args, args_2, args_3, args_4);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_ComparisonOp_ComparisonOp_ref_V_Any_1148_b369f(
            this,
            Operation::Cast_const::<ComparisonOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_c21e(this: *mut Self, args: ConstantOp_Kind, args_2: usize) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceConstantContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_Kind_usize(args, args_2);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_ConstantOp_ConstantOp_ref_V_Any_1148_13423(
            this,
            Operation::Cast_const::<ConstantOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_42e9(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ExternalReference,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceConstantContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_Kind_ExternalReference(args, args_2);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_ConstantOp_ConstantOp_ref_V_Any_1148_13423(
            this,
            Operation::Cast_const::<ConstantOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_7a2d(this: *mut Self, args: ConstantOp_Kind, args_2: Float32) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceConstantContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_Kind_Float32(args, args_2);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_ConstantOp_ConstantOp_ref_V_Any_1148_13423(
            this,
            Operation::Cast_const::<ConstantOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_8715(this: *mut Self, args: ConstantOp_Kind, args_2: Float64) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceConstantContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_Kind_Float64(args, args_2);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_ConstantOp_ConstantOp_ref_V_Any_1148_13423(
            this,
            Operation::Cast_const::<ConstantOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_6d67(this: *mut Self, args: ConstantOp_Kind, args_2: Tagged_Smi) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceConstantContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_Kind_Tagged_Smi(args, args_2);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_ConstantOp_ConstantOp_ref_V_Any_1148_13423(
            this,
            Operation::Cast_const::<ConstantOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_67c1(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ConstantOp_Storage,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceConstantContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_Kind_Storage(args, args_2);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_ConstantOp_ConstantOp_ref_V_Any_1148_13423(
            this,
            Operation::Cast_const::<ConstantOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_73_ba3c(
        this: *mut Self,
        args: V<Float>,
        args_2: FloatUnaryOp_Kind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceFloatUnaryContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_V_Float_Kind_FloatRepresentation(args, args_2, args_3);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_FloatUnaryOp_FloatUnaryOp_ref_V_Any_1148_813e7(
            this,
            Operation::Cast_const::<FloatUnaryOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_92_0bde(this: *mut Self, args: FrameConstantOp_Kind) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceFrameConstantContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_Kind(args);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_FrameConstantOp_FrameConstantOp_ref_V_Any_1148_d0c6b(
            this,
            Operation::Cast_const::<FrameConstantOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_101_3f56(
        this: *mut Self,
        args: base_Vector_d161b<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceFrameStateContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_7506(args, args_2, args_3);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_FrameStateOp_FrameStateOp_ref_V_Any_1148_0b061(
            this,
            Operation::Cast_const::<FrameStateOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_1_c90d(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceGotoContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_Block_ptr_bool(args, args_2)
        .base;
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_GotoOp_GotoOp_ref_V_Any_1148_478fd(
            this,
            Operation::Cast_const::<GotoOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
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
        let new_idx = UniformReducerAdapter_7556_ReduceLoadContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_OpIndex_2039(args, args_2, args_3, args_4, args_5, args_6, args_7);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_LoadOp_LoadOp_ref_V_Any_1148_38f85(
            this,
            Operation::Cast_const::<LoadOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_187_437a(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceLoadExternalPointerContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_V_Word32_ExternalPointerTag(args, args_2);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_LoadExternalPointerOp_LoadExternalPointerOp_ref_V_Any_1148_d1050(
            this,
            Operation::Cast_const::<LoadExternalPointerOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_83_ed7c(this: *mut Self) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceLoadRootRegisterContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce();
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_LoadRootRegisterOp_LoadRootRegisterOp_ref_V_Any_1148_daa31(
            this,
            Operation::Cast_const::<LoadRootRegisterOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_105_c879(this: *mut Self, args: base_Vector_d161b<V<Any>>) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceMakeTupleContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_Vector_const_V_Any(args);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_MakeTupleOp_MakeTupleOp_ref_V_Any_1148_29694(
            this,
            Operation::Cast_const::<MakeTupleOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_70_47e8(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<WordWithBits<32>>,
        args_3: OverflowCheckedBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceOverflowCheckedBinopContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_V_Word32_57d9(args, args_2, args_3, args_4);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_OverflowCheckedBinopOp_OverflowCheckedBinopOp_ref_V_Any_1148_657c1(
            this,
            Operation::Cast_const::<OverflowCheckedBinopOp>(op),
            V::<Any>::new_OpIndex(new_idx),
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
        let new_idx = UniformReducerAdapter_7556_ReduceParameterContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_i32_6357(args, args_2, args_3);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_ParameterOp_ParameterOp_ref_V_Any_1148_01ca9(
            this,
            Operation::Cast_const::<ParameterOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_81_788a(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReducePendingLoopPhiContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_OpIndex_RegisterRepresentation(args, args_2);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_PendingLoopPhiOp_PendingLoopPhiOp_ref_V_Any_1148_6259c(
            this,
            Operation::Cast_const::<PendingLoopPhiOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_100_76ff(
        this: *mut Self,
        args: base_Vector_d161b<OpIndex>,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReducePhiContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_dcb1(args, args_2);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_PhiOp_PhiOp_ref_V_Any_1148_5d928(
            this,
            Operation::Cast_const::<PhiOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_106_0eff(
        this: *mut Self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceProjectionContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_V_Any_u16_RegisterRepresentation(args, args_2, args_3);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_ProjectionOp_ProjectionOp_ref_V_Any_1148_f2698(
            this,
            Operation::Cast_const::<ProjectionOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_18_7bf7(this: *mut Self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceRttCanonContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_V_FixedArray_ModuleTypeIndex(args, args_2);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_RttCanonOp_RttCanonOp_ref_V_Any_1148_992fc(
            this,
            Operation::Cast_const::<RttCanonOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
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
        args_7: __Cr_optional_15d95<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceStoreContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_OpIndex_cd51(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_StoreOp_StoreOp_ref_V_Any_1148_23881(
            this,
            Operation::Cast_const::<StoreOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_79_d575(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOp_Kind,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceTaggedBitcastContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_OpIndex_19cd(args, args_2, args_3, args_4);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_TaggedBitcastOp_TaggedBitcastOp_ref_V_Any_1148_0f55e(
            this,
            Operation::Cast_const::<TaggedBitcastOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceOperation_2_583a(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: base_Vector_d161b<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceTailCallContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce_V_CallTarget_8dbf(args, args_2, args_3);
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_TailCallOp_TailCallOp_ref_V_Any_1148_0f4dc(
            this,
            Operation::Cast_const::<TailCallOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceOperation_3_ReduceUnreachableContinuation_1135_4acb8(this: *mut Self) -> OpIndex {
        let new_idx = UniformReducerAdapter_7556_ReduceUnreachableContinuation::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        )
        .Reduce();
        let op =
            Graph::Get(Assembler_e670::output_graph(Self::Asm::<Assembler_e670>(this)), new_idx) as *const Operation;
        Self::turboshaft_WrapInTupleIfNeeded_UnreachableOp_UnreachableOp_ref_V_Any_1148_6f445(
            this,
            Operation::Cast_const::<UnreachableOp>(op),
            V::<Any>::new_OpIndex(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_AllocateOp_AllocateOp_ref_V_Any_1148_6d588(
        this: *mut Self,
        op: *const AllocateOp,
        idx: V<Any>,
    ) -> V<Any> {
        if AllocateOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = AllocateOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_BranchOp_BranchOp_ref_V_Any_1148_4f98b(
        this: *mut Self,
        op: *const BranchOp,
        idx: V<Any>,
    ) -> V<Any> {
        if BranchOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = BranchOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_ChangeOp_ChangeOp_ref_V_Any_1148_04f26(
        this: *mut Self,
        op: *const ChangeOp,
        idx: V<Any>,
    ) -> V<Any> {
        if ChangeOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = ChangeOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_CommentOp_CommentOp_ref_V_Any_1148_d5a23(
        this: *mut Self,
        op: *const CommentOp,
        idx: V<Any>,
    ) -> V<Any> {
        if CommentOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = CommentOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_ComparisonOp_ComparisonOp_ref_V_Any_1148_b369f(
        this: *mut Self,
        op: *const ComparisonOp,
        idx: V<Any>,
    ) -> V<Any> {
        if ComparisonOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = ComparisonOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_ConstantOp_ConstantOp_ref_V_Any_1148_13423(
        this: *mut Self,
        op: *const ConstantOp,
        idx: V<Any>,
    ) -> V<Any> {
        if ConstantOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = ConstantOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_DidntThrowOp_DidntThrowOp_ref_V_Any_1148_d82f2(
        this: *mut Self,
        op: *const DidntThrowOp,
        idx: V<Any>,
    ) -> V<Any> {
        if DidntThrowOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = DidntThrowOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_FloatBinopOp_FloatBinopOp_ref_V_Any_1148_eac9e(
        this: *mut Self,
        op: *const FloatBinopOp,
        idx: V<Any>,
    ) -> V<Any> {
        if FloatBinopOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = FloatBinopOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_FloatUnaryOp_FloatUnaryOp_ref_V_Any_1148_813e7(
        this: *mut Self,
        op: *const FloatUnaryOp,
        idx: V<Any>,
    ) -> V<Any> {
        if FloatUnaryOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = FloatUnaryOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_FrameConstantOp_FrameConstantOp_ref_V_Any_1148_d0c6b(
        this: *mut Self,
        op: *const FrameConstantOp,
        idx: V<Any>,
    ) -> V<Any> {
        if FrameConstantOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = FrameConstantOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_FrameStateOp_FrameStateOp_ref_V_Any_1148_0b061(
        this: *mut Self,
        op: *const FrameStateOp,
        idx: V<Any>,
    ) -> V<Any> {
        if FrameStateOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = FrameStateOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_GotoOp_GotoOp_ref_V_Any_1148_478fd(
        this: *mut Self,
        op: *const GotoOp,
        idx: V<Any>,
    ) -> V<Any> {
        if GotoOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = GotoOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_LoadExternalPointerOp_LoadExternalPointerOp_ref_V_Any_1148_d1050(
        this: *mut Self,
        op: *const LoadExternalPointerOp,
        idx: V<Any>,
    ) -> V<Any> {
        if LoadExternalPointerOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = LoadExternalPointerOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_LoadOp_LoadOp_ref_V_Any_1148_38f85(
        this: *mut Self,
        op: *const LoadOp,
        idx: V<Any>,
    ) -> V<Any> {
        if LoadOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = LoadOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_LoadRootRegisterOp_LoadRootRegisterOp_ref_V_Any_1148_daa31(
        this: *mut Self,
        op: *const LoadRootRegisterOp,
        idx: V<Any>,
    ) -> V<Any> {
        if LoadRootRegisterOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = LoadRootRegisterOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_MakeTupleOp_MakeTupleOp_ref_V_Any_1148_29694(
        this: *mut Self,
        op: *const MakeTupleOp,
        idx: V<Any>,
    ) -> V<Any> {
        if MakeTupleOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = MakeTupleOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_OverflowCheckedBinopOp_OverflowCheckedBinopOp_ref_V_Any_1148_657c1(
        this: *mut Self,
        op: *const OverflowCheckedBinopOp,
        idx: V<Any>,
    ) -> V<Any> {
        if OverflowCheckedBinopOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = OverflowCheckedBinopOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_ParameterOp_ParameterOp_ref_V_Any_1148_01ca9(
        this: *mut Self,
        op: *const ParameterOp,
        idx: V<Any>,
    ) -> V<Any> {
        if ParameterOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = ParameterOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_PendingLoopPhiOp_PendingLoopPhiOp_ref_V_Any_1148_6259c(
        this: *mut Self,
        op: *const PendingLoopPhiOp,
        idx: V<Any>,
    ) -> V<Any> {
        if PendingLoopPhiOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = PendingLoopPhiOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_PhiOp_PhiOp_ref_V_Any_1148_5d928(
        this: *mut Self,
        op: *const PhiOp,
        idx: V<Any>,
    ) -> V<Any> {
        if PhiOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = PhiOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_ProjectionOp_ProjectionOp_ref_V_Any_1148_f2698(
        this: *mut Self,
        op: *const ProjectionOp,
        idx: V<Any>,
    ) -> V<Any> {
        if ProjectionOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = ProjectionOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_RttCanonOp_RttCanonOp_ref_V_Any_1148_992fc(
        this: *mut Self,
        op: *const RttCanonOp,
        idx: V<Any>,
    ) -> V<Any> {
        if RttCanonOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = RttCanonOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_ShiftOp_ShiftOp_ref_V_Any_1148_e420f(
        this: *mut Self,
        op: *const ShiftOp,
        idx: V<Any>,
    ) -> V<Any> {
        if ShiftOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = ShiftOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_StoreOp_StoreOp_ref_V_Any_1148_23881(
        this: *mut Self,
        op: *const StoreOp,
        idx: V<Any>,
    ) -> V<Any> {
        if StoreOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = StoreOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_TaggedBitcastOp_TaggedBitcastOp_ref_V_Any_1148_0f55e(
        this: *mut Self,
        op: *const TaggedBitcastOp,
        idx: V<Any>,
    ) -> V<Any> {
        if TaggedBitcastOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = TaggedBitcastOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_TailCallOp_TailCallOp_ref_V_Any_1148_0f4dc(
        this: *mut Self,
        op: *const TailCallOp,
        idx: V<Any>,
    ) -> V<Any> {
        if TailCallOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = TailCallOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_UnreachableOp_UnreachableOp_ref_V_Any_1148_6f445(
        this: *mut Self,
        op: *const UnreachableOp,
        idx: V<Any>,
    ) -> V<Any> {
        if UnreachableOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = UnreachableOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }

    #[inline]
    pub unsafe fn turboshaft_WrapInTupleIfNeeded_WordBinopOp_WordBinopOp_ref_V_Any_1148_81a71(
        this: *mut Self,
        op: *const WordBinopOp,
        idx: V<Any>,
    ) -> V<Any> {
        if WordBinopOp::outputs_rep(op).size() > 1 {
            rt::local!(projections, SmallVector_V_Any_8);
            SmallVector_V_Any_8::ctor::<{ base_kInlineSize_ff5f3 }>(projections);
            let _projections = rt::guard(projections);
            let reps = WordBinopOp::outputs_rep(op);
            for i in 0..reps.size() as i32 {
                SmallVector_V_Any_8::base_push_back_T_935c9(projections, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, idx, i as u16, *reps.op_index(i as usize)));
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_MakeTuple_Vector_const_V_Any_a7fac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<V<Any>, 8>(projections).to_Vector_const_V_Any_V_Any());
        }
        idx
    }
}

impl GraphEmitter_b11c {
    /// By default, source positions are copied from the origin operation, but
    /// reducers can override this method to provide custom source position
    /// mapping.
    #[inline]
    pub unsafe fn turboshaft_GetSourcePositionFor_OpIndex_4eeb8(this: *mut Self, index: OpIndex) -> SourcePosition {
        let origin = *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            index,
        );
        if origin.valid() {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_const_67144(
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
        Graph::Add_AllocateOp_6230(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<AllocateOp>::IsBlockTerminator::<{ OperationT::<AllocateOp>::turboshaft_opcode_34417 }>() {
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
        Graph::Add_BranchOp_2bdb(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<BranchOp>::IsBlockTerminator::<{ OperationT::<BranchOp>::turboshaft_opcode_5cf51 }>() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_CallOp_2001(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<LazyFrameState>,
        args_3: ShadowyOpIndexVectorWrapper,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        Graph::Add_CallOp_4e46(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4, args_5);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<CallOp>::IsBlockTerminator::<{ OperationT::<CallOp>::turboshaft_opcode_d52f4 }>() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_Emit_CatchBlockBeginOp_1208_04acd(this: *mut Self) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        Graph::Add_CatchBlockBeginOp(Assembler_e670::output_graph(Self::Asm(this)));
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<CatchBlockBeginOp>::IsBlockTerminator::<
            { OperationT::<CatchBlockBeginOp>::turboshaft_opcode_32807 },
        >() {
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
        Graph::Add_ChangeOp_5301(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4, args_5);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<ChangeOp>::IsBlockTerminator::<{ OperationT::<ChangeOp>::turboshaft_opcode_5ad2a }>() {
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
        Graph::Add_ChangeOp_b974(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4, args_5);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<ChangeOp>::IsBlockTerminator::<{ OperationT::<ChangeOp>::turboshaft_opcode_5ad2a }>() {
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
        Graph::Add_ChangeOp_01d1(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4, args_5);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<ChangeOp>::IsBlockTerminator::<{ OperationT::<ChangeOp>::turboshaft_opcode_5ad2a }>() {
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
        args_4: base_Vector_02473<EffectHandler>,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        Graph::Add_CheckExceptionOp_07ee(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<CheckExceptionOp>::IsBlockTerminator::<
            { OperationT::<CheckExceptionOp>::turboshaft_opcode_aaa9c },
        >() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_Emit_CommentOp_const_i8_ptr_i8_ptr_1208_a0cf3(
        this: *mut Self,
        args: *const i8,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        Graph::Add_CommentOp_const_i8_ptr(Assembler_e670::output_graph(Self::Asm(this)), args);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<CommentOp>::IsBlockTerminator::<{ OperationT::<CommentOp>::turboshaft_opcode_f43e5 }>() {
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
        Graph::Add_ComparisonOp_afec(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<ComparisonOp>::IsBlockTerminator::<{ OperationT::<ComparisonOp>::turboshaft_opcode_3c93f }>() {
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
        Graph::Add_ComparisonOp_6c8a(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<ComparisonOp>::IsBlockTerminator::<{ OperationT::<ComparisonOp>::turboshaft_opcode_3c93f }>() {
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
        Graph::Add_ComparisonOp_ff6e(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<ComparisonOp>::IsBlockTerminator::<{ OperationT::<ComparisonOp>::turboshaft_opcode_3c93f }>() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_Emit_ConstantOp_Kind_usize_Kind_usize_1208_6e161(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: usize,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        Graph::Add_ConstantOp_Kind_usize(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<ConstantOp>::IsBlockTerminator::<{ opcode_ }>() {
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
        Graph::Add_ConstantOp_Kind_b73d(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<ConstantOp>::IsBlockTerminator::<{ opcode_ }>() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_Emit_ConstantOp_Kind_Float32_Kind_Float32_1208_9879a(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Float32,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        Graph::Add_ConstantOp_Kind_Float32(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<ConstantOp>::IsBlockTerminator::<{ opcode_ }>() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_Emit_ConstantOp_Kind_Float64_Kind_Float64_1208_d0e8f(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Float64,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        Graph::Add_ConstantOp_Kind_Float64(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<ConstantOp>::IsBlockTerminator::<{ opcode_ }>() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_Emit_ConstantOp_Kind_Tagged_Smi_Kind_Tagged_Smi_1208_0d6c2(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Tagged_Smi,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        Graph::Add_ConstantOp_Kind_Tagged_Smi(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<ConstantOp>::IsBlockTerminator::<{ opcode_ }>() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_Emit_ConstantOp_Kind_Storage_Kind_Storage_1208_6e5b1(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ConstantOp_Storage,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        Graph::Add_ConstantOp_Kind_Storage(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<ConstantOp>::IsBlockTerminator::<{ opcode_ }>() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_DidntThrowOp_5459(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: bool,
        args_3: *const base_Vector_d161b<RegisterRepresentation>,
        args_4: OpEffects,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        Graph::Add_DidntThrowOp_b9b1(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<DidntThrowOp>::IsBlockTerminator::<{ OperationT::<DidntThrowOp>::turboshaft_opcode_2ed47 }>() {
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
        Graph::Add_FloatBinopOp_e595(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<FloatBinopOp>::IsBlockTerminator::<{ OperationT::<FloatBinopOp>::turboshaft_opcode_573f2 }>() {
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
        Graph::Add_FloatUnaryOp_2f8a(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<FloatUnaryOp>::IsBlockTerminator::<{ OperationT::<FloatUnaryOp>::turboshaft_opcode_fd8f8 }>() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_Emit_FrameConstantOp_Kind_Kind_1208_590c0(
        this: *mut Self,
        args: FrameConstantOp_Kind,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        Graph::Add_FrameConstantOp_Kind(Assembler_e670::output_graph(Self::Asm(this)), args);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<FrameConstantOp>::IsBlockTerminator::<{ OperationT::<FrameConstantOp>::turboshaft_opcode_e96f9 }>(
        ) {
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
        Graph::Add_FrameStateOp_40c9(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<FrameStateOp>::IsBlockTerminator::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_Emit_GotoOp_Block_ptr_bool_Block_ptr_bool_1208_5dc07(
        this: *mut Self,
        args: *mut Block,
        args_2: bool,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        Graph::Add_GotoOp_Block_ptr_bool(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<GotoOp>::IsBlockTerminator::<{ OperationT::<GotoOp>::turboshaft_opcode_ae64e }>() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_ae0b(this: *mut Self, args: ShadowyOpIndex, args_2: ExternalPointerTag) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        Graph::Add_05a2(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<LoadExternalPointerOp>::IsBlockTerminator::<
            { OperationT::<LoadExternalPointerOp>::turboshaft_opcode_8ad49 },
        >() {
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
        Graph::Add_LoadOp_4509(
            Assembler_e670::output_graph(Self::Asm(this)),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<LoadOp>::IsBlockTerminator::<{ OperationT::<LoadOp>::turboshaft_opcode_52898 }>() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_Emit_LoadRootRegisterOp_1208_ed8ca(this: *mut Self) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        Graph::Add_LoadRootRegisterOp(Assembler_e670::output_graph(Self::Asm(this)));
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<LoadRootRegisterOp>::IsBlockTerminator::<
            { OperationT::<LoadRootRegisterOp>::turboshaft_opcode_35b16 },
        >() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_MakeTupleOp_9d3e(this: *mut Self, args: ShadowyOpIndexVectorWrapper) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        Graph::Add_MakeTupleOp_0bb2(Assembler_e670::output_graph(Self::Asm(this)), args);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<MakeTupleOp>::IsBlockTerminator::<{ OperationT::<MakeTupleOp>::turboshaft_opcode_59994 }>() {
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
        Graph::Add_3be6(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<OverflowCheckedBinopOp>::IsBlockTerminator::<
            { OperationT::<OverflowCheckedBinopOp>::turboshaft_opcode_9a481 },
        >() {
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
        Graph::Add_ParameterOp_i32_4e11(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<ParameterOp>::IsBlockTerminator::<{ OperationT::<ParameterOp>::turboshaft_opcode_89d2a }>() {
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
        Graph::Add_PendingLoopPhiOp_6376(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<PendingLoopPhiOp>::IsBlockTerminator::<
            { OperationT::<PendingLoopPhiOp>::turboshaft_opcode_c4b0e },
        >() {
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
        Graph::Add_PhiOp_bf7b(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<PhiOp>::IsBlockTerminator::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>() {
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
        Graph::Add_ProjectionOp_dff8(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<ProjectionOp>::IsBlockTerminator::<{ OperationT::<ProjectionOp>::turboshaft_opcode_f33da }>() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn Emit_RttCanonOp_a3f1(this: *mut Self, args: ShadowyOpIndex, args_2: ModuleTypeIndex) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        Graph::Add_RttCanonOp_27af(Assembler_e670::output_graph(Self::Asm(this)), args, args_2);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<RttCanonOp>::IsBlockTerminator::<{ OperationT::<RttCanonOp>::turboshaft_opcode_6232a }>() {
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
        Graph::Add_ShiftOp_383d(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<ShiftOp>::IsBlockTerminator::<{ OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 }>() {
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
        args_7: __Cr_optional_15d95<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        Graph::Add_StoreOp_8b5d(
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
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<StoreOp>::IsBlockTerminator::<{ OperationT::<StoreOp>::turboshaft_opcode_41cbd }>() {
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
        Graph::Add_TaggedBitcastOp_7361(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<TaggedBitcastOp>::IsBlockTerminator::<{ OperationT::<TaggedBitcastOp>::turboshaft_opcode_08d20 }>(
        ) {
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
        Graph::Add_TailCallOp_3127(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<TailCallOp>::IsBlockTerminator::<{ OperationT::<TailCallOp>::turboshaft_opcode_1407a }>() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn turboshaft_Emit_UnreachableOp_1208_38559(this: *mut Self) -> OpIndex {
        let result = Graph::next_operation_index(Assembler_e670::output_graph(Self::Asm(this)));
        Graph::Add_UnreachableOp(Assembler_e670::output_graph(Self::Asm(this)));
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<UnreachableOp>::IsBlockTerminator::<{ OperationT::<UnreachableOp>::turboshaft_opcode_63d0a }>()
        {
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
        Graph::Add_WordBinopOp_8ab2(Assembler_e670::output_graph(Self::Asm(this)), args, args_2, args_3, args_4);
        *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
            Graph::operation_origins(Assembler_e670::output_graph(Self::Asm(this))),
            result,
        ) = Assembler_e670::current_operation_origin(Self::Asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions_const(
            Assembler_e670::input_graph(Self::Asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                Graph::source_positions(Assembler_e670::output_graph(Self::Asm(this))),
                result,
            ) = Self::turboshaft_GetSourcePositionFor_OpIndex_4eeb8(
                (Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626))
                    as *mut Self,
                result,
            );
        }
        if OperationT::<WordBinopOp>::IsBlockTerminator::<{ OperationT::<WordBinopOp>::turboshaft_opcode_1c39e }>() {
            Assembler_e670::FinalizeBlock(Self::Asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn ReduceAllocate_V_Word64_020c(
        this: *mut Self,
        args: V<WordWithBits<64>>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        Self::Emit_AllocateOp_ffe1(this, MakeShadowy_T::<WordWithBits<64>>(args), args_2, args_3)
    }

    #[inline]
    pub unsafe fn ReduceBranch_V_Word32_f40e(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        Self::Emit_BranchOp_de02(this, MakeShadowy_T::<WordWithBits<32>>(args), args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceCall_V_CallTarget_2938(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: base_Vector_d161b<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        Self::Emit_CallOp_2001(
            this,
            MakeShadowy_T::<CallTarget>(args),
            args_2,
            MakeShadowy_Vector_const_OpIndex(args_3),
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceCatchBlockBegin_1243_12366(this: *mut Self) -> OpIndex {
        Self::turboshaft_Emit_CatchBlockBeginOp_1208_04acd(this)
    }

    #[inline]
    pub unsafe fn ReduceChange_V_Float64_Kind_a250(
        this: *mut Self,
        args: V<FloatWithBits<64>>,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: FloatRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        Self::Emit_ChangeOp_dd43(this, MakeShadowy_T::<FloatWithBits<64>>(args), args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn ReduceCheckException_V_Any_Block_ptr_20d4(
        this: *mut Self,
        args: V<Any>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: base_Vector_02473<EffectHandler>,
    ) -> OpIndex {
        Self::Emit_CheckExceptionOp_ef81(this, MakeShadowy_T::<Any>(args), args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceComment_const_i8_ptr_i8_ptr_1243_1f7a2(this: *mut Self, args: *const i8) -> OpIndex {
        Self::turboshaft_Emit_CommentOp_const_i8_ptr_i8_ptr_1208_a0cf3(this, args)
    }

    #[inline]
    pub unsafe fn ReduceComparison_OpIndex_OpIndex_a4de(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOp_Kind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        Self::Emit_ComparisonOp_e8c3(this, MakeShadowy(args), MakeShadowy(args_2), args_3, args_4)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConstant_Kind_usize_Kind_usize_1243_1518d(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: usize,
    ) -> OpIndex {
        Self::turboshaft_Emit_ConstantOp_Kind_usize_Kind_usize_1208_6e161(this, args, args_2)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConstant_Kind_ExternalReference_Kind_ExternalReference_1243_409a9(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ExternalReference,
    ) -> OpIndex {
        Self::Emit_ConstantOp_Kind_f91a(this, args, args_2)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConstant_Kind_Float32_Kind_Float32_1243_e2a79(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Float32,
    ) -> OpIndex {
        Self::turboshaft_Emit_ConstantOp_Kind_Float32_Kind_Float32_1208_9879a(this, args, args_2)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConstant_Kind_Float64_Kind_Float64_1243_402a0(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Float64,
    ) -> OpIndex {
        Self::turboshaft_Emit_ConstantOp_Kind_Float64_Kind_Float64_1208_d0e8f(this, args, args_2)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConstant_Kind_Tagged_Smi_Kind_Tagged_Smi_1243_bb9af(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Tagged_Smi,
    ) -> OpIndex {
        Self::turboshaft_Emit_ConstantOp_Kind_Tagged_Smi_Kind_Tagged_Smi_1208_0d6c2(this, args, args_2)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_1243_57061(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ConstantOp_Storage,
    ) -> OpIndex {
        Self::turboshaft_Emit_ConstantOp_Kind_Storage_Kind_Storage_1208_6e5b1(this, args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceDidntThrow_V_Any_bool_5262(
        this: *mut Self,
        args: V<Any>,
        args_2: bool,
        args_3: *const base_Vector_d161b<RegisterRepresentation>,
        args_4: OpEffects,
    ) -> OpIndex {
        Self::Emit_DidntThrowOp_5459(this, MakeShadowy_T::<Any>(args), args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceFloatUnary_V_Float_Kind_FloatRepresentation_V_Float_Kind_FloatRepresentation_1243_32b5d(
        this: *mut Self,
        args: V<Float>,
        args_2: FloatUnaryOp_Kind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        Self::Emit_FloatUnaryOp_b339(this, MakeShadowy_T::<Float>(args), args_2, args_3)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceFrameConstant_Kind_Kind_1243_ed482(
        this: *mut Self,
        args: FrameConstantOp_Kind,
    ) -> OpIndex {
        Self::turboshaft_Emit_FrameConstantOp_Kind_Kind_1208_590c0(this, args)
    }

    #[inline]
    pub unsafe fn ReduceFrameState_d4d0(
        this: *mut Self,
        args: base_Vector_d161b<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        Self::Emit_FrameStateOp_27d2(this, MakeShadowy_Vector_const_OpIndex(args), args_2, args_3)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_1243_69cf1(
        this: *mut Self,
        args: *mut Block,
        args_2: bool,
    ) -> OpIndex {
        Self::turboshaft_Emit_GotoOp_Block_ptr_bool_Block_ptr_bool_1208_5dc07(this, args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceLoad_OpIndex_e3be(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOp_Kind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        Self::Emit_LoadOp_0e8a(this, MakeShadowy(args), args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoadExternalPointer_V_Word32_ExternalPointerTag_V_Word32_ExternalPointerTag_1243_15410(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        Self::Emit_ae0b(this, MakeShadowy_T::<WordWithBits<32>>(args), args_2)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoadRootRegister_1243_4318f(this: *mut Self) -> OpIndex {
        Self::turboshaft_Emit_LoadRootRegisterOp_1208_ed8ca(this)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceMakeTuple_Vector_const_V_Any_Vector_const_V_Any_1243_97251(
        this: *mut Self,
        args: base_Vector_d161b<V<Any>>,
    ) -> OpIndex {
        Self::Emit_MakeTupleOp_9d3e(this, MakeShadowy_Any(args))
    }

    #[inline]
    pub unsafe fn ReduceOverflowCheckedBinop_V_Word32_dcc7(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<WordWithBits<32>>,
        args_3: OverflowCheckedBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        Self::Emit_42b4(
            this,
            MakeShadowy_T::<WordWithBits<32>>(args),
            MakeShadowy_T::<WordWithBits<32>>(args_2),
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn ReduceParameter_i32_55d0(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        Self::Emit_ParameterOp_i32_1275(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePendingLoopPhi_OpIndex_RegisterRepresentation_OpIndex_RegisterRepresentation_1243_65801(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        Self::Emit_PendingLoopPhiOp_354d(this, MakeShadowy(args), args_2)
    }

    #[inline]
    pub unsafe fn ReducePhi_e705(
        this: *mut Self,
        args: base_Vector_d161b<OpIndex>,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        Self::Emit_PhiOp_7e00(this, MakeShadowy_Vector_const_OpIndex(args), args_2)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceProjection_V_Any_u16_RegisterRepresentation_V_Any_u16_RegisterRepresentation_1243_8d755(
        this: *mut Self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        Self::Emit_ProjectionOp_3671(this, MakeShadowy_T::<Any>(args), args_2, args_3)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_1243_9f32a(
        this: *mut Self,
        args: V<FixedArray>,
        args_2: ModuleTypeIndex,
    ) -> OpIndex {
        Self::Emit_RttCanonOp_a3f1(this, MakeShadowy_T::<FixedArray>(args), args_2)
    }

    #[inline]
    pub unsafe fn ReduceStore_OpIndex_7c0b(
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
        Self::Emit_StoreOp_dcfb(
            this,
            MakeShadowy(args),
            args_2,
            MakeShadowy(args_3),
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
    pub unsafe fn ReduceTaggedBitcast_OpIndex_e074(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOp_Kind,
    ) -> OpIndex {
        Self::Emit_TaggedBitcastOp_1faa(this, MakeShadowy(args), args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn ReduceTailCall_V_CallTarget_7bfe(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: base_Vector_d161b<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        Self::Emit_TailCallOp_afa2(
            this,
            MakeShadowy_T::<CallTarget>(args),
            MakeShadowy_Vector_const_OpIndex(args_2),
            args_3,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceUnreachable_1243_b9082(this: *mut Self) -> OpIndex {
        Self::turboshaft_Emit_UnreachableOp_1208_38559(this)
    }
}

impl ReducerBase<GraphEmitter_b11c> {
    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_be6ab(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReducePhi_e705(this as *mut GraphEmitter_b11c, inputs, rep)
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePendingLoopPhi_OpIndex_RegisterRepresentation_552c1(
        this: *mut Self,
        first: OpIndex,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::turboshaft_ReducePendingLoopPhi_OpIndex_RegisterRepresentation_OpIndex_RegisterRepresentation_1243_65801(this as *mut GraphEmitter_b11c, first, rep)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_4e008(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) -> V<None_> {
        // Calling Next::Goto will call Emit<Goto>, which will call FinalizeBlock,
        // which will reset {current_block_}. We thus save {current_block_} before
        // calling Next::Goto, as we'll need it for AddPredecessor. Note also that
        // AddPredecessor might introduce some new blocks/operations if it needs to
        // split an edge, which means that it has to run after Next::Goto
        // (otherwise, the current Goto could be inserted in the wrong block).
        let saved_current_block = Assembler_e670::current_block(Self::Asm(this));
        let new_opindex =
            V::<None_>::new_OpIndex(GraphEmitter_b11c::turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_1243_69cf1(
                this as *mut GraphEmitter_b11c,
                destination,
                is_backedge,
            ));
        Assembler_e670::AddPredecessor(Self::Asm(this), saved_current_block, destination, false);
        new_opindex
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceBranch_V_Word32_Block_ptr_Block_ptr_BranchHint_31bb4(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) -> V<None_> {
        // There should never be a good reason to generate a Branch where both the
        // {if_true} and {if_false} are the same Block. If we ever decide to lift
        // this condition, then AddPredecessor and SplitEdge should be updated
        // accordingly.
        let saved_current_block = Assembler_e670::current_block(Self::Asm(this));
        let new_opindex = V::<None_>::new_OpIndex(GraphEmitter_b11c::ReduceBranch_V_Word32_f40e(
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
    pub unsafe fn turboshaft_ReduceCatchBlockBegin_3f61a(this: *mut Self) -> V<Object> {
        let current_block = Assembler_e670::current_block(Self::Asm(this));
        if Block::IsBranchTarget(current_block) {
            return V::<Object>::new_OpIndex(GraphEmitter_b11c::turboshaft_ReduceCatchBlockBegin_1243_12366(
                this as *mut GraphEmitter_b11c,
            ));
        }
        // We are trying to emit a CatchBlockBegin into a block that used to be the
        // catch_block successor but got edge-splitted into a merge. Therefore, we
        // need to emit a phi now and can rely on the predecessors all having a
        // ReduceCatchBlockBegin and nothing else.
        rt::local!(phi_inputs, base_SmallVector_fb147<OpIndex, 8>);
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(phi_inputs);
        let _phi_inputs = rt::guard(phi_inputs);
        {
            let mut range_1 = rt::room!(base_SmallVector_fb147<*mut Block, 8>);
            Block::Predecessors(&raw mut range_1, current_block);
            let _range_1 = rt::guard(&raw mut range_1);
            for predecessor in rt::values(
                <base_SmallVector_fb147<*mut Block, 8>>::begin(&raw mut range_1),
                <base_SmallVector_fb147<*mut Block, 8>>::end(&raw mut range_1),
            ) {
                let catch_begin = V::<Object>::new_OpIndex(Block::begin(predecessor));
                <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(phi_inputs, catch_begin.base);
            }
        }
        V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_38692(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 8>(phi_inputs).to_Vector_const_OpIndex_OpIndex(), RegisterRepresentation::Tagged()))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceCall_V_CallTarget_OptionalV_LazyFrameState_Vector_co_5c2d6(
        this: *mut Self,
        callee: V<CallTarget>,
        frame_state: OptionalV<LazyFrameState>,
        arguments: base_Vector_d161b<OpIndex>,
        descriptor: *const TSCallDescriptor,
        mut effects: OpEffects,
    ) -> V<Any> {
        let raw_call = V::<Any>::new_OpIndex(GraphEmitter_b11c::ReduceCall_V_CallTarget_2938(
            this as *mut GraphEmitter_b11c,
            callee,
            frame_state,
            arguments,
            descriptor,
            effects,
        ));
        let mut has_catch_block = false;
        if *StrongAlias::<CanThrowTag, bool>::to_bool_ref(&raw const (*descriptor).can_throw)
            || !Assembler_e670::effect_handlers_for_next_call(Self::Asm(this)).empty()
        {
            // TODO(nicohartmann@): Unfortunately, we have many descriptors where
            // effects are not set consistently with {can_throw}. We should fix those
            // and reenable this DCHECK.
            // DCHECK(effects.is_required_when_unused());
            effects = effects.RequiredWhenUnused();
            has_catch_block = Self::turboshaft_CatchIfInCatchScope_OpIndex_84845(this, raw_call.base);
        }
        V::<Any>::new_OpIndex(GraphEmitter_b11c::ReduceDidntThrow_V_Any_bool_5262(
            this as *mut GraphEmitter_b11c,
            raw_call,
            has_catch_block,
            &raw const (*descriptor).out_reps,
            effects,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceCheckException_V_Any_Block_ptr_Block_ptr_Vector_EffectHandler_ebeac(
        this: *mut Self,
        throwing_operation: V<Any>,
        successor: *mut Block,
        catch_block: *mut Block,
        effect_handlers: base_Vector_02473<EffectHandler>,
    ) -> V<None_> {
        // {successor} and {catch_block} should never be the same.  AddPredecessor
        // and SplitEdge rely on this.
        let saved_current_block = Assembler_e670::current_block(Self::Asm(this));
        let new_opindex = V::<None_>::new_OpIndex(GraphEmitter_b11c::ReduceCheckException_V_Any_Block_ptr_20d4(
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
    pub unsafe fn turboshaft_CatchIfInCatchScope_OpIndex_84845(this: *mut Self, throwing_operation: OpIndex) -> bool {
        if !Assembler_e670::current_catch_block(Self::Asm(this)).is_null()
            || !Assembler_e670::effect_handlers_for_next_call(Self::Asm(this)).empty()
        {
            let successor = Assembler_e670::NewBlock(Self::Asm(this));
            Self::turboshaft_ReduceCheckException_V_Any_Block_ptr_Block_ptr_Vector_EffectHandler_ebeac(
                this,
                V::<Any>::new_OpIndex(throwing_operation),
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

impl AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_1570_6a22c(this: *mut Self) {
        <base_SmallVector_fb147<OpIndex, 16>>::ctor::<{ base_kInlineSize_d7631 }>(&raw mut (*this).cached_parameters_);
        rt::construct_array(
            &raw mut (*this).cached_centry_stub_constants_ as *mut MaybeHandle<Code>,
            rt::len(&raw const (*this).cached_centry_stub_constants_),
            |e_1| *e_1 = MaybeHandle::<Code>::new(),
        );
        (*this).in_object_initialization_ = false;
        (*this).matcher_ = OperationMatcher::new(Assembler_e670::output_graph(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_95e8e(
        this: *mut Self,
        left: ConstOrV_Word32_u32,
        right: ConstOrV_Word32_u32,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableWordBinop_T_T_Kind_WordRepresentation_5897_4cacf::<32>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const right),
                word_binop_op_kind::kAdd,
                V::<WordWithBits<32>>::turboshaft_rep_cb902,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_0c751(
        this: *mut Self,
        left: ConstOrV_Word64_usize,
        right: ConstOrV_Word64_usize,
    ) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableWordBinop_T_T_Kind_WordRepresentation_5897_4cacf::<64>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word64_usize_ref_94cc0(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Word64_usize_ref_94cc0(this, &raw const right),
                word_binop_op_kind::kAdd,
                V::<WordWithBits<64>>::turboshaft_rep_5a7ad,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_a4282(
        this: *mut Self,
        left: ConstOrV_Word32_u32,
        right: ConstOrV_Word32_u32,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableWordBinop_T_T_Kind_WordRepresentation_5897_4cacf::<32>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const right),
                word_binop_op_kind::kBitwiseAnd,
                V::<WordWithBits<32>>::turboshaft_rep_cb902,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b5f07(
        this: *mut Self,
        left: ConstOrV_Word32_u32,
        right: ConstOrV_Word32_u32,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableWordBinop_T_T_Kind_WordRepresentation_5897_4cacf::<32>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const right),
                word_binop_op_kind::kBitwiseOr,
                V::<WordWithBits<32>>::turboshaft_rep_cb902,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_WordPtrBitwiseOr_ConstOrV_Word64_usize_ConstOrV_Word64_usize_bf798(
        this: *mut Self,
        left: ConstOrV_Word64_usize,
        right: ConstOrV_Word64_usize,
    ) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableWordBinop_T_T_Kind_WordRepresentation_5897_4cacf::<64>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word64_usize_ref_94cc0(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Word64_usize_ref_94cc0(this, &raw const right),
                word_binop_op_kind::kBitwiseOr,
                V::<WordWithBits<64>>::turboshaft_rep_5a7ad,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Word32BitwiseXor_ConstOrV_Word32_u32_ConstOrV_Word32_u32_7776c(
        this: *mut Self,
        left: ConstOrV_Word32_u32,
        right: ConstOrV_Word32_u32,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableWordBinop_T_T_Kind_WordRepresentation_5897_4cacf::<32>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const right),
                word_binop_op_kind::kBitwiseXor,
                V::<WordWithBits<32>>::turboshaft_rep_cb902,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Word64BitwiseXor_ConstOrV_Word64_usize_ConstOrV_Word64_usize_fd6fe(
        this: *mut Self,
        left: ConstOrV_Word64_usize,
        right: ConstOrV_Word64_usize,
    ) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableWordBinop_T_T_Kind_WordRepresentation_5897_4cacf::<64>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word64_usize_ref_94cc0(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Word64_usize_ref_94cc0(this, &raw const right),
                word_binop_op_kind::kBitwiseXor,
                V::<WordWithBits<64>>::turboshaft_rep_5a7ad,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Word64Sub_ConstOrV_Word64_usize_ConstOrV_Word64_usize_ddcdc(
        this: *mut Self,
        left: ConstOrV_Word64_usize,
        right: ConstOrV_Word64_usize,
    ) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableWordBinop_T_T_Kind_WordRepresentation_5897_4cacf::<64>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word64_usize_ref_94cc0(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Word64_usize_ref_94cc0(this, &raw const right),
                word_binop_op_kind::kSub,
                V::<WordWithBits<64>>::turboshaft_rep_5a7ad,
            ),
        )
    }

    #[inline]
    pub unsafe fn Word32BitwiseNot(this: *mut Self, input: ConstOrV_Word32_u32) -> V<WordWithBits<32>> {
        Self::turboshaft_Word32BitwiseXor_ConstOrV_Word32_u32_ConstOrV_Word32_u32_7776c(
            this,
            input,
            ConstOrV_Word32_u32::new(u32::MAX),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Int32AddCheckOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_7b9d1(
        this: *mut Self,
        left: ConstOrV_Word32_u32,
        right: ConstOrV_Word32_u32,
    ) -> V<Word32Pair> {
        V::<Word32Pair>::new_OpIndex(Self::ReduceIfReachableOverflowCheckedBinop_V_Word32_7a41(
            this,
            Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const left),
            Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const right),
            overflow_checked_binop_op_kind::kSignedAdd,
            V::<WordWithBits<32>>::turboshaft_rep_cb902,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_df86a(
        this: *mut Self,
        left: ConstOrV_Float64_f64,
        right: ConstOrV_Float64_f64,
    ) -> V<FloatWithBits<64>> {
        V::<FloatWithBits<64>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableFloatBinop_T_T_Kind_FloatRepresentation_5897_68c25::<64>(
                this,
                Self::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(this, &raw const right),
                float_binop_op_kind::kAdd,
                V::<FloatWithBits<64>>::turboshaft_rep_81058,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Float32Sub_ConstOrV_Float32_f32_ConstOrV_Float32_f32_fdecf(
        this: *mut Self,
        left: ConstOrV_Float32_f32,
        right: ConstOrV_Float32_f32,
    ) -> V<FloatWithBits<32>> {
        V::<FloatWithBits<32>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableFloatBinop_T_T_Kind_FloatRepresentation_5897_68c25::<32>(
                this,
                Self::turboshaft_resolve_ConstOrV_Float32_f32_ref_eda6c(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Float32_f32_ref_eda6c(this, &raw const right),
                float_binop_op_kind::kSub,
                V::<FloatWithBits<32>>::turboshaft_rep_b48b5,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(
        this: *mut Self,
        left: ConstOrV_Float64_f64,
        right: ConstOrV_Float64_f64,
    ) -> V<FloatWithBits<64>> {
        V::<FloatWithBits<64>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableFloatBinop_T_T_Kind_FloatRepresentation_5897_68c25::<64>(
                this,
                Self::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(this, &raw const right),
                float_binop_op_kind::kSub,
                V::<FloatWithBits<64>>::turboshaft_rep_81058,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Float64Mod_ConstOrV_Float64_f64_ConstOrV_Float64_f64_3f12e(
        this: *mut Self,
        left: ConstOrV_Float64_f64,
        right: ConstOrV_Float64_f64,
    ) -> V<FloatWithBits<64>> {
        V::<FloatWithBits<64>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableFloatBinop_T_T_Kind_FloatRepresentation_5897_68c25::<64>(
                this,
                Self::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(this, &raw const right),
                float_binop_op_kind::kMod,
                V::<FloatWithBits<64>>::turboshaft_rep_81058,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Word32ShiftRightArithmeticShiftOutZeros_ConstOrV_Word32_u32_ConstOrV_Word32_u32_6b115(
        this: *mut Self,
        left: ConstOrV_Word32_u32,
        right: ConstOrV_Word32_u32,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableShift_T_V_Word32_Kind_WordRepresentation_5897_acf75::<WordWithBits<32>>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const right),
                shift_op_kind::kShiftRightArithmeticShiftOutZeros,
                V::<WordWithBits<32>>::turboshaft_rep_cb902,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Word64ShiftRightArithmetic_ConstOrV_Word64_usize_ConstOrV_Word32_u32_6bf11(
        this: *mut Self,
        left: ConstOrV_Word64_usize,
        right: ConstOrV_Word32_u32,
    ) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableShift_T_V_Word32_Kind_WordRepresentation_5897_acf75::<WordWithBits<64>>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word64_usize_ref_94cc0(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const right),
                shift_op_kind::kShiftRightArithmetic,
                V::<WordWithBits<64>>::turboshaft_rep_5a7ad,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_16786(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV_Word32_u32,
        rep: WordRepresentation,
    ) -> V<Word> {
        V::<Word>::new_OpIndex(Self::turboshaft_ReduceIfReachableShift_T_V_Word32_Kind_WordRepresentation_5897_acf75::<
            Word,
        >(
            this,
            left,
            Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const right),
            shift_op_kind::kShiftRightLogical,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_Word32ShiftRightLogical_ConstOrV_Word32_u32_ConstOrV_Word32_u32_d324e(
        this: *mut Self,
        left: ConstOrV_Word32_u32,
        right: ConstOrV_Word32_u32,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableShift_T_V_Word32_Kind_WordRepresentation_5897_acf75::<WordWithBits<32>>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const right),
                shift_op_kind::kShiftRightLogical,
                V::<WordWithBits<32>>::turboshaft_rep_cb902,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Word64ShiftRightLogical_ConstOrV_Word64_usize_ConstOrV_Word32_u32_8df89(
        this: *mut Self,
        left: ConstOrV_Word64_usize,
        right: ConstOrV_Word32_u32,
    ) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableShift_T_V_Word32_Kind_WordRepresentation_5897_acf75::<WordWithBits<64>>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word64_usize_ref_94cc0(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const right),
                shift_op_kind::kShiftRightLogical,
                V::<WordWithBits<64>>::turboshaft_rep_5a7ad,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ShiftLeft_V_Word_ConstOrV_Word32_u32_WordRepresentation_22e3b(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV_Word32_u32,
        rep: WordRepresentation,
    ) -> V<Word> {
        V::<Word>::new_OpIndex(Self::turboshaft_ReduceIfReachableShift_T_V_Word32_Kind_WordRepresentation_5897_acf75::<
            Word,
        >(
            this,
            left,
            Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const right),
            shift_op_kind::kShiftLeft,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_Word32ShiftLeft_ConstOrV_Word32_u32_ConstOrV_Word32_u32_073fe(
        this: *mut Self,
        left: ConstOrV_Word32_u32,
        right: ConstOrV_Word32_u32,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableShift_T_V_Word32_Kind_WordRepresentation_5897_acf75::<WordWithBits<32>>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const right),
                shift_op_kind::kShiftLeft,
                V::<WordWithBits<32>>::turboshaft_rep_cb902,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_b5e56(
        this: *mut Self,
        left: ConstOrV_Word64_usize,
        right: ConstOrV_Word32_u32,
    ) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableShift_T_V_Word32_Kind_WordRepresentation_5897_acf75::<WordWithBits<64>>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word64_usize_ref_94cc0(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const right),
                shift_op_kind::kShiftLeft,
                V::<WordWithBits<64>>::turboshaft_rep_5a7ad,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Equal_V_Any_V_Any_RegisterRepresentation_3697c(
        this: *mut Self,
        left: V<Any>,
        right: V<Any>,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        Self::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_7bcae(
            this,
            left.base,
            right.base,
            comparison_op_kind::kEqual,
            rep,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_d319f(
        this: *mut Self,
        left: V<MaybeObject>,
        right: V<MaybeObject>,
    ) -> V<WordWithBits<32>> {
        Self::turboshaft_Equal_V_Any_V_Any_RegisterRepresentation_3697c(
            this,
            V::<Any>::new_T::<MaybeObject>(left),
            V::<Any>::new_T::<MaybeObject>(right),
            RegisterRepresentation::Tagged(),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_SmiEqual_ConstOrV_Smi_Tagged_Smi_ConstOrV_Smi_Tagged_Smi_639f2(
        this: *mut Self,
        left: ConstOrV<Smi, Tagged_Smi>,
        right: ConstOrV<Smi, Tagged_Smi>,
    ) -> V<WordWithBits<32>> {
        Self::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_d319f(
            this,
            V::<MaybeObject>::new_T::<Smi>(Self::turboshaft_resolve_ConstOrV_Smi_Tagged_Smi_ref_8017e(
                this,
                &raw const left,
            )),
            V::<MaybeObject>::new_T::<Smi>(Self::turboshaft_resolve_ConstOrV_Smi_Tagged_Smi_ref_8017e(
                this,
                &raw const right,
            )),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c19d(
        this: *mut Self,
        left: ConstOrV_Word32_u32,
        right: ConstOrV_Word32_u32,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableComparison_T_T_Kind_WordRepresentation_5897_6195f::<32>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const right),
                comparison_op_kind::kEqual,
                V::<WordWithBits<32>>::turboshaft_rep_cb902,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f6412(
        this: *mut Self,
        left: ConstOrV_Word64_usize,
        right: ConstOrV_Word64_usize,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableComparison_T_T_Kind_WordRepresentation_5897_6195f::<64>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word64_usize_ref_94cc0(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Word64_usize_ref_94cc0(this, &raw const right),
                comparison_op_kind::kEqual,
                V::<WordWithBits<64>>::turboshaft_rep_5a7ad,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Float32Equal_ConstOrV_Float32_f32_ConstOrV_Float32_f32_9b823(
        this: *mut Self,
        left: ConstOrV_Float32_f32,
        right: ConstOrV_Float32_f32,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableComparison_T_T_Kind_FloatRepresentation_5897_89935::<32>(
                this,
                Self::turboshaft_resolve_ConstOrV_Float32_f32_ref_eda6c(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Float32_f32_ref_eda6c(this, &raw const right),
                comparison_op_kind::kEqual,
                V::<FloatWithBits<32>>::turboshaft_rep_b48b5,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_06e13(
        this: *mut Self,
        left: ConstOrV_Float64_f64,
        right: ConstOrV_Float64_f64,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableComparison_T_T_Kind_FloatRepresentation_5897_89935::<64>(
                this,
                Self::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(this, &raw const right),
                comparison_op_kind::kEqual,
                V::<FloatWithBits<64>>::turboshaft_rep_81058,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0ff3d(
        this: *mut Self,
        left: ConstOrV_Word32_u32,
        right: ConstOrV_Word32_u32,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableComparison_T_T_Kind_WordRepresentation_5897_6195f::<32>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const right),
                comparison_op_kind::kSignedLessThan,
                V::<WordWithBits<32>>::turboshaft_rep_cb902,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_77ec7(
        this: *mut Self,
        left: ConstOrV_Word32_u32,
        right: ConstOrV_Word32_u32,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableComparison_T_T_Kind_WordRepresentation_5897_6195f::<32>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const right),
                comparison_op_kind::kUnsignedLessThan,
                V::<WordWithBits<32>>::turboshaft_rep_cb902,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a2977(
        this: *mut Self,
        left: ConstOrV_Float64_f64,
        right: ConstOrV_Float64_f64,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableComparison_T_T_Kind_FloatRepresentation_5897_89935::<64>(
                this,
                Self::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(this, &raw const right),
                comparison_op_kind::kSignedLessThan,
                V::<FloatWithBits<64>>::turboshaft_rep_81058,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e8f00(
        this: *mut Self,
        left: ConstOrV_Word32_u32,
        right: ConstOrV_Word32_u32,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableComparison_T_T_Kind_WordRepresentation_5897_6195f::<32>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const right),
                comparison_op_kind::kUnsignedLessThanOrEqual,
                V::<WordWithBits<32>>::turboshaft_rep_cb902,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Uint64LessThanOrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_e7e5b(
        this: *mut Self,
        left: ConstOrV_Word64_usize,
        right: ConstOrV_Word64_usize,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableComparison_T_T_Kind_WordRepresentation_5897_6195f::<64>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word64_usize_ref_94cc0(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Word64_usize_ref_94cc0(this, &raw const right),
                comparison_op_kind::kUnsignedLessThanOrEqual,
                V::<WordWithBits<64>>::turboshaft_rep_5a7ad,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_bc55a(
        this: *mut Self,
        left: ConstOrV_Float64_f64,
        right: ConstOrV_Float64_f64,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableComparison_T_T_Kind_FloatRepresentation_5897_89935::<64>(
                this,
                Self::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(this, &raw const left),
                Self::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(this, &raw const right),
                comparison_op_kind::kSignedLessThanOrEqual,
                V::<FloatWithBits<64>>::turboshaft_rep_81058,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_7bcae(
        this: *mut Self,
        left: OpIndex,
        right: OpIndex,
        kind: ComparisonOp_Kind,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(Self::ReduceIfReachableComparison_OpIndex_OpIndex_e690(
            this, left, right, kind, rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_Float64Abs_ConstOrV_Float64_f64_dbd08(
        this: *mut Self,
        input: ConstOrV_Float64_f64,
    ) -> V<FloatWithBits<64>> {
        V::<FloatWithBits<64>>::new_OpIndex(Self::ReduceIfReachableFloatUnary_V_Float64_Kind_d709(
            this,
            Self::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(this, &raw const input),
            float_unary_op_kind::kAbs,
            V::<FloatWithBits<64>>::turboshaft_rep_81058,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_Float64RoundDown_ConstOrV_Float64_f64_630e0(
        this: *mut Self,
        input: ConstOrV_Float64_f64,
    ) -> V<FloatWithBits<64>> {
        V::<FloatWithBits<64>>::new_OpIndex(Self::ReduceIfReachableFloatUnary_V_Float64_Kind_d709(
            this,
            Self::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(this, &raw const input),
            float_unary_op_kind::kRoundDown,
            V::<FloatWithBits<64>>::turboshaft_rep_81058,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_Float64RoundToZero_ConstOrV_Float64_f64_ba4bd(
        this: *mut Self,
        input: ConstOrV_Float64_f64,
    ) -> V<FloatWithBits<64>> {
        V::<FloatWithBits<64>>::new_OpIndex(Self::ReduceIfReachableFloatUnary_V_Float64_Kind_d709(
            this,
            Self::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(this, &raw const input),
            float_unary_op_kind::kRoundToZero,
            V::<FloatWithBits<64>>::turboshaft_rep_81058,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_TaggedBitcast_OpIndex_RegisterRepresentation_RegisterRepresen_8d93b(
        this: *mut Self,
        input: OpIndex,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOp_Kind,
    ) -> OpIndex {
        Self::ReduceIfReachableTaggedBitcast_OpIndex_121b(this, input, from, to, kind)
    }

    #[inline]
    pub unsafe fn turboshaft_BitcastSmiToWord32_V_Smi_e423a(this: *mut Self, input: V<Smi>) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(
            Self::turboshaft_TaggedBitcast_OpIndex_RegisterRepresentation_RegisterRepresen_8d93b(
                this,
                input.base,
                V::<Smi>::turboshaft_rep_a176c,
                V::<WordWithBits<32>>::turboshaft_rep_cb902.base,
                tagged_bitcast_op_kind::kSmi,
            ),
        )
    }

    #[inline]
    pub unsafe fn BitcastSmiToWordPtr(this: *mut Self, input: V<Smi>) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::new_OpIndex(
            Self::turboshaft_TaggedBitcast_OpIndex_RegisterRepresentation_RegisterRepresen_8d93b(
                this,
                input.base,
                V::<Smi>::turboshaft_rep_a176c,
                V::<WordWithBits<64>>::turboshaft_rep_5a7ad.base,
                tagged_bitcast_op_kind::kSmi,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_BitcastWordPtrToSmi_V_Word64_cabed(this: *mut Self, input: V<WordWithBits<64>>) -> V<Smi> {
        V::<Smi>::new_OpIndex(Self::turboshaft_TaggedBitcast_OpIndex_RegisterRepresentation_RegisterRepresen_8d93b(
            this,
            input.base,
            V::<WordWithBits<64>>::turboshaft_rep_5a7ad.base,
            V::<Smi>::turboshaft_rep_a176c,
            tagged_bitcast_op_kind::kSmi,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_BitcastWord32ToSmi_V_Word32_65567(this: *mut Self, input: V<WordWithBits<32>>) -> V<Smi> {
        Self::turboshaft_BitcastWordPtrToSmi_V_Word64_cabed(
            this,
            Self::turboshaft_ChangeUint32ToUintPtr_V_Word32_82d7e(this, input),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_FloatIs_V_Float_NumericKind_FloatRepresentation_74cc9(
        this: *mut Self,
        input: V<Float>,
        kind: NumericKind,
        rep: FloatRepresentation,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(Self::ReduceIfReachableFloatIs_V_Float_2b0a(this, input, kind, rep))
    }

    #[inline]
    pub unsafe fn turboshaft_Float64Is_V_Float64_NumericKind_ecf94(
        this: *mut Self,
        input: V<FloatWithBits<64>>,
        kind: NumericKind,
    ) -> V<WordWithBits<32>> {
        Self::turboshaft_FloatIs_V_Float_NumericKind_FloatRepresentation_74cc9(
            this,
            V::<Float>::new_T::<FloatWithBits<64>>(input),
            kind,
            FloatRepresentation::Float64(),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Float64IsNaN_V_Float64_02f1e(
        this: *mut Self,
        input: V<FloatWithBits<64>>,
    ) -> V<WordWithBits<32>> {
        Self::turboshaft_Float64Is_V_Float64_NumericKind_ecf94(this, input, numeric_kind::kNaN)
    }

    #[inline]
    pub unsafe fn turboshaft_ConvertUntaggedToJSPrimitive_V_Untagged_JSPrimitiveKind_RegisterRepresentati_9ea12(
        this: *mut Self,
        input: V_Untagged,
        kind: ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
        input_rep: RegisterRepresentation,
        input_interpretation: ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
        minus_zero_mode: CheckForMinusZeroMode,
    ) -> V<JSPrimitive> {
        V::<JSPrimitive>::new_OpIndex(Self::ReduceIfReachableConvertUntaggedToJSPrimitive_V_Untagged_4024(
            this,
            input,
            kind,
            input_rep,
            input_interpretation,
            minus_zero_mode,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ConvertInt32ToNumber_V_Word32_c0f71(
        this: *mut Self,
        input: V<WordWithBits<32>>,
    ) -> V_Number {
        V_Number::Cast_T::<JSPrimitive>(
            Self::turboshaft_ConvertUntaggedToJSPrimitive_V_Untagged_JSPrimitiveKind_RegisterRepresentati_9ea12(
                this,
                V_Untagged::new_T::<WordWithBits<32>>(input),
                convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber,
                RegisterRepresentation::Word32(),
                convert_untagged_to_js_primitive_op_input_interpretation::kSigned,
                check_for_minus_zero_mode::kDontCheckForMinusZero,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Word32Constant_u32_f49df(this: *mut Self, value: u32) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(Self::turboshaft_ReduceIfReachableConstant_Kind_usize_Kind_usize_5897_a8661(
            this,
            constant_op_kind::kWord32,
            value as usize,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_Word32Constant_i32_19092(this: *mut Self, value: i32) -> V<WordWithBits<32>> {
        Self::turboshaft_Word32Constant_u32_f49df(this, value as u32)
    }

    #[inline]
    pub unsafe fn turboshaft_Word64Constant_usize_218a6(this: *mut Self, value: usize) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::new_OpIndex(Self::turboshaft_ReduceIfReachableConstant_Kind_usize_Kind_usize_5897_a8661(
            this,
            constant_op_kind::kWord64,
            value,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_WordPtrConstant_usize_dd216(this: *mut Self, value: usize) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::Cast_T::<Word>(Self::turboshaft_WordConstant_usize_WordRepresentation_4fd8d(
            this,
            value,
            WordRepresentation::WordPtr(),
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_WordConstant_usize_WordRepresentation_4fd8d(
        this: *mut Self,
        value: usize,
        rep: WordRepresentation,
    ) -> V<Word> {
        match rep.value() {
            0 => {
                return V::<Word>::new_T::<WordWithBits<32>>(Self::turboshaft_Word32Constant_u32_f49df(
                    this,
                    value as u32,
                ));
            }
            1 => return V::<Word>::new_T::<WordWithBits<64>>(Self::turboshaft_Word64Constant_usize_218a6(this, value)),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_IntPtrConstant_isize_0eabc(this: *mut Self, value: isize) -> V<WordWithBits<64>> {
        Self::turboshaft_UintPtrConstant_usize_7035f(this, value as usize)
    }

    #[inline]
    pub unsafe fn turboshaft_UintPtrConstant_usize_7035f(this: *mut Self, value: usize) -> V<WordWithBits<64>> {
        Self::turboshaft_WordPtrConstant_usize_dd216(this, value)
    }

    #[inline]
    pub unsafe fn turboshaft_SmiConstant_Tagged_Smi_f3045(this: *mut Self, value: Tagged_Smi) -> V<Smi> {
        V::<Smi>::Cast(Self::turboshaft_ReduceIfReachableConstant_Kind_Tagged_Smi_Kind_Tagged_Smi_5897_34f8b(
            this,
            constant_op_kind::kSmi,
            value,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_Float32Constant_Float32_847ea(this: *mut Self, value: Float32) -> V<FloatWithBits<32>> {
        V::<FloatWithBits<32>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableConstant_Kind_Float32_Kind_Float32_5897_1d38f(
                this,
                constant_op_kind::kFloat32,
                value,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Float32Constant_f32_6bce6(this: *mut Self, value: f32) -> V<FloatWithBits<32>> {
        // Passing the NaN Hole as input is allowed, but there is no guarantee that
        // it will remain a hole (it will remain NaN though).
        if isnan(value) {
            Self::turboshaft_Float32Constant_Float32_847ea(
                this,
                Float32::FromBits(base_bit_cast_T_144_2b5b3::<f32, u32>(&raw const value)),
            )
        } else {
            Self::turboshaft_Float32Constant_Float32_847ea(this, Float32::new_f32(value))
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Float64Constant_Float64_cdd8c(this: *mut Self, value: Float64) -> V<FloatWithBits<64>> {
        V::<FloatWithBits<64>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableConstant_Kind_Float64_Kind_Float64_5897_17c34(
                this,
                constant_op_kind::kFloat64,
                value,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Float64Constant_f64_c3de2(this: *mut Self, value: f64) -> V<FloatWithBits<64>> {
        // Passing the NaN Hole as input is allowed, but there is no guarantee that
        // it will remain a hole (it will remain NaN though).
        if isnan_f64(value) {
            Self::turboshaft_Float64Constant_Float64_cdd8c(
                this,
                Float64::FromBits(base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const value)),
            )
        } else {
            Self::turboshaft_Float64Constant_Float64_cdd8c(this, Float64::new_f64(value))
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ExternalConstant_ExternalReference_767bf(
        this: *mut Self,
        value: ExternalReference,
    ) -> OpIndex {
        Self::turboshaft_ReduceIfReachableConstant_Kind_ExternalReference_Kind_ExternalReference_5897_d046e(
            this,
            constant_op_kind::kExternal,
            value,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_NoContextConstant_6eeb9(this: *mut Self) -> V<Context> {
        V::<Context>::Cast_T::<Smi>(Self::turboshaft_SmiConstant_Tagged_Smi_f3045(
            this,
            Smi::FromInt(Context::kNoContext),
        ))
    }

    /// TODO(nicohartmann@): Might want to get rid of the isolate when supporting
    /// Wasm.
    #[inline]
    pub unsafe fn turboshaft_CEntryStubConstant_Isolate_ptr_i32_ArgvMode_bool_471d8(
        this: *mut Self,
        isolate: *mut Isolate,
        result_size: i32,
        argv_mode: ArgvMode,
        builtin_exit_frame: bool,
    ) -> V<Code> {
        if argv_mode != argv_mode::kStack {
            return Self::turboshaft_HeapConstant_T_2471_8f0c7::<Code>(
                this,
                CodeFactory::CEntry(isolate, result_size, argv_mode, builtin_exit_frame, false),
            );
        }
        let index: i32 = if builtin_exit_frame { 0 } else { result_size };
        if (*(&raw mut (*this).cached_centry_stub_constants_ as *mut MaybeHandle<Code>).offset(index as isize))
            .base
            .is_null()
        {
            *(&raw mut (*this).cached_centry_stub_constants_ as *mut MaybeHandle<Code>).offset(index as isize) =
                MaybeHandle::<Code>::new_T_39::<Code>(CodeFactory::CEntry(
                    isolate,
                    result_size,
                    argv_mode,
                    builtin_exit_frame,
                    false,
                ));
        }
        Self::turboshaft_HeapConstant_T_2471_8f0c7::<Code>(
            this,
            (*(&raw mut (*this).cached_centry_stub_constants_ as *mut MaybeHandle<Code>).offset(index as isize))
                .ToHandleChecked(),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_BitcastFloat64ToWord64_ConstOrV_Float64_f64_8fd63(
        this: *mut Self,
        input: ConstOrV_Float64_f64,
    ) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::new_OpIndex(Self::ReduceIfReachableChange_V_Float64_Kind_73f6(
            this,
            Self::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(this, &raw const input),
            change_op_kind::kBitcast,
            change_op_assumption::kNoAssumption,
            V::<FloatWithBits<64>>::turboshaft_rep_81058,
            V::<WordWithBits<64>>::turboshaft_rep_5a7ad,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ChangeUint32ToUint64_ConstOrV_Word32_u32_315b0(
        this: *mut Self,
        input: ConstOrV_Word32_u32,
    ) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableChange_T_Kind_Assumption_WordRepresentation_WordRepres_d74e9::<32>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const input),
                change_op_kind::kZeroExtend,
                change_op_assumption::kNoAssumption,
                V::<WordWithBits<32>>::turboshaft_rep_cb902,
                V::<WordWithBits<64>>::turboshaft_rep_5a7ad,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ChangeInt32ToInt64_ConstOrV_Word32_u32_68827(
        this: *mut Self,
        input: ConstOrV_Word32_u32,
    ) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableChange_T_Kind_Assumption_WordRepresentation_WordRepres_d74e9::<32>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const input),
                change_op_kind::kSignExtend,
                change_op_assumption::kNoAssumption,
                V::<WordWithBits<32>>::turboshaft_rep_cb902,
                V::<WordWithBits<64>>::turboshaft_rep_5a7ad,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_214d9(
        this: *mut Self,
        input: ConstOrV_Word32_u32,
    ) -> V<FloatWithBits<64>> {
        V::<FloatWithBits<64>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableChange_T_Kind_Assumption_WordRepresentation_FloatRepre_0538f::<32>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const input),
                change_op_kind::kSignedToFloat,
                change_op_assumption::kNoAssumption,
                V::<WordWithBits<32>>::turboshaft_rep_cb902,
                V::<FloatWithBits<64>>::turboshaft_rep_81058,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ChangeInt64ToFloat64_ConstOrV_Word64_usize_e2e17(
        this: *mut Self,
        input: ConstOrV_Word64_usize,
    ) -> V<FloatWithBits<64>> {
        V::<FloatWithBits<64>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableChange_T_Kind_Assumption_WordRepresentation_FloatRepre_0538f::<64>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word64_usize_ref_94cc0(this, &raw const input),
                change_op_kind::kSignedToFloat,
                change_op_assumption::kNoAssumption,
                V::<WordWithBits<64>>::turboshaft_rep_5a7ad,
                V::<FloatWithBits<64>>::turboshaft_rep_81058,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ChangeUint32ToFloat64_ConstOrV_Word32_u32_21890(
        this: *mut Self,
        input: ConstOrV_Word32_u32,
    ) -> V<FloatWithBits<64>> {
        V::<FloatWithBits<64>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableChange_T_Kind_Assumption_WordRepresentation_FloatRepre_0538f::<32>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(this, &raw const input),
                change_op_kind::kUnsignedToFloat,
                change_op_assumption::kNoAssumption,
                V::<WordWithBits<32>>::turboshaft_rep_cb902,
                V::<FloatWithBits<64>>::turboshaft_rep_81058,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_JSTruncateFloat64ToWord32_ConstOrV_Float64_f64_eb51a(
        this: *mut Self,
        input: ConstOrV_Float64_f64,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(Self::ReduceIfReachableChange_V_Float64_Kind_73f6(
            this,
            Self::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(this, &raw const input),
            change_op_kind::kJSFloatTruncate,
            change_op_assumption::kNoAssumption,
            V::<FloatWithBits<64>>::turboshaft_rep_81058,
            V::<WordWithBits<32>>::turboshaft_rep_cb902,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_24daf(
        this: *mut Self,
        input: ConstOrV_Word64_usize,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableChange_T_Kind_Assumption_WordRepresentation_WordRepres_d74e9::<64>(
                this,
                Self::turboshaft_resolve_ConstOrV_Word64_usize_ref_94cc0(this, &raw const input),
                change_op_kind::kTruncate,
                change_op_assumption::kNoAssumption,
                V::<WordWithBits<64>>::turboshaft_rep_5a7ad,
                V::<WordWithBits<32>>::turboshaft_rep_cb902,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_31c9c(
        this: *mut Self,
        input: ConstOrV_Word32_u32,
    ) -> V<WordWithBits<64>> {
        Self::turboshaft_ChangeInt32ToInt64_ConstOrV_Word32_u32_68827(this, input)
    }

    #[inline]
    pub unsafe fn turboshaft_ChangeUint32ToUintPtr_V_Word32_82d7e(
        this: *mut Self,
        input: V<WordWithBits<32>>,
    ) -> V<WordWithBits<64>> {
        Self::turboshaft_ChangeUint32ToUint64_ConstOrV_Word32_u32_315b0(this, ConstOrV_Word32_u32::new_Word32(input))
    }

    #[inline]
    pub unsafe fn turboshaft_IsSmi_V_Object_824ce(this: *mut Self, object: V<Object>) -> V<WordWithBits<32>> {
        Self::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c19d(
            this,
            ConstOrV_Word32_u32::new_Word32(
                Self::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_a4282(
                    this,
                    ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Cast_T::<Object>(object)),
                    ConstOrV_Word32_u32::new(kSmiTagMask as u32),
                ),
            ),
            ConstOrV_Word32_u32::new(kSmiTag as u32),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_TruncateFloat64ToInt32OverflowUndefined_ConstOrV_Float64_f64_fbf53(
        this: *mut Self,
        input: ConstOrV_Float64_f64,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(Self::ReduceIfReachableChange_V_Float64_Kind_73f6(
            this,
            Self::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(this, &raw const input),
            change_op_kind::kSignedFloatTruncateOverflowToMin,
            change_op_assumption::kNoOverflow,
            V::<FloatWithBits<64>>::turboshaft_rep_81058,
            V::<WordWithBits<32>>::turboshaft_rep_cb902,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_Float64ExtractLowWord32_ConstOrV_Float64_f64_c381a(
        this: *mut Self,
        input: ConstOrV_Float64_f64,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(Self::ReduceIfReachableChange_V_Float64_Kind_73f6(
            this,
            Self::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(this, &raw const input),
            change_op_kind::kExtractLowHalf,
            change_op_assumption::kNoAssumption,
            V::<FloatWithBits<64>>::turboshaft_rep_81058,
            V::<WordWithBits<32>>::turboshaft_rep_cb902,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_982cb(
        this: *mut Self,
        input: ConstOrV_Float64_f64,
    ) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::new_OpIndex(Self::ReduceIfReachableChange_V_Float64_Kind_73f6(
            this,
            Self::turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(this, &raw const input),
            change_op_kind::kExtractHighHalf,
            change_op_assumption::kNoAssumption,
            V::<FloatWithBits<64>>::turboshaft_rep_81058,
            V::<WordWithBits<32>>::turboshaft_rep_cb902,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_TagSmi_ConstOrV_Word32_u32_e3eac(this: *mut Self, input: ConstOrV_Word32_u32) -> V<Smi> {
        let kSmiShiftBits = kSmiShiftSize + kSmiTagSize;
        // Do shift on 32bit values if Smis are stored in the lower word.
        let shifted = Self::turboshaft_Word32ShiftLeft_ConstOrV_Word32_u32_ConstOrV_Word32_u32_073fe(
            this,
            ConstOrV_Word32_u32::new_Word32(Self::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(
                this,
                &raw const input,
            )),
            ConstOrV_Word32_u32::new(kSmiShiftBits as u32),
        );
        Self::turboshaft_BitcastWord32ToSmi_V_Word32_65567(this, shifted)
    }

    #[inline]
    pub unsafe fn turboshaft_UntagSmi_V_Smi_7481d(this: *mut Self, input: V<Smi>) -> V<WordWithBits<32>> {
        let kSmiShiftBits = kSmiShiftSize + kSmiTagSize;
        Self::turboshaft_Word32ShiftRightArithmeticShiftOutZeros_ConstOrV_Word32_u32_ConstOrV_Word32_u32_6b115(
            this,
            ConstOrV_Word32_u32::new_Word32(Self::turboshaft_BitcastSmiToWord32_V_Smi_e423a(this, input)),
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
    pub unsafe fn turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_b546c(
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
    pub unsafe fn turboshaft_LoadOffHeap_OpIndex_i32_MemoryRepresentation_18ea0(
        this: *mut Self,
        address: OpIndex,
        offset: i32,
        rep: MemoryRepresentation,
    ) -> OpIndex {
        Self::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_b546c(
            this,
            address,
            LoadOp_Kind::RawAligned(),
            rep,
            offset,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_LoadOffHeap_OpIndex_OptionalOpIndex_i32_MemoryRepresentatio_579e6(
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
        memory_order: __Cr_optional_15d95<u8>,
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
            __Cr_optional_15d95::<u8>::__Cr_new_nullopt_t_f03a1(nullopt),
            offset,
            element_size_log2,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_0e8cb(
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
    pub unsafe fn turboshaft_Initialize_SeqTwoByteString_Uninitialized_SeqTwoByteString_ref_OpIndex_Memo_ed198(
        this: *mut Self,
        object: *mut Uninitialized<SeqTwoByteString>,
        value: OpIndex,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        offset: i32,
    ) {
        Self::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_0e8cb(
            this,
            Uninitialized::<SeqTwoByteString>::object(object).base,
            value,
            LoadOp_Kind::Aligned(kTaggedBase),
            stored_rep,
            write_barrier,
            offset,
            true,
            kTrustedPointerNullTag,
        );
    }

    /// Helpers to read the most common fields.
    /// TODO(nicohartmann@): Strengthen this to `V<HeapObject>`.
    #[inline]
    pub unsafe fn turboshaft_LoadMapField_V_Object_SharedFlag_264e4(
        this: *mut Self,
        object: V<Object>,
        shared_base: StrongAlias<SharedFlagTag, bool>,
    ) -> V<Map> {
        Self::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_d8d7f::<Map>(
            this,
            object,
            &AccessBuilder::ForMap(kMapWriteBarrier, shared_base),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_LoadInstanceTypeField_V_Map_c47ce(this: *mut Self, map: V<Map>) -> V<WordWithBits<32>> {
        Self::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_d8d7f::<WordWithBits<32>>(
            this,
            V::<Object>::new_T::<Map>(map),
            &AccessBuilder::ForMapInstanceType(),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_LoadHeapNumberValue_V_HeapNumber_0a424(
        this: *mut Self,
        heap_number: V<HeapNumber>,
    ) -> V<FloatWithBits<64>> {
        Self::LoadField::<HeapNumber, HeapNumber>(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            heap_number,
            &AccessBuilderTS::ForHeapNumberValue(),
        )
    }

    #[inline]
    pub unsafe fn InitializeField_SeqTwoByteString_Object_Map(
        this: *mut Self,
        object: *mut Uninitialized<SeqTwoByteString>,
        access: *const FieldAccessTS<Object, Map>,
        value: V<Map>,
    ) {
        Self::turboshaft_StoreFieldImpl_T_FieldAccess_ref_V_Any_bool_3304_742f1::<SeqTwoByteString>(
            this,
            Uninitialized::<SeqTwoByteString>::object(object),
            access as *const FieldAccess,
            V::<Any>::new_T::<Map>(Self::resolve_T::<Map>(this, value)),
            true,
        );
    }

    #[inline]
    pub unsafe fn InitializeElement_SeqTwoByteString_Word32(
        this: *mut Self,
        object: *mut Uninitialized<SeqTwoByteString>,
        access: *const ElementAccessTS_SeqTwoByteString_Word32,
        index: ConstOrV_Word64_usize,
        value: V<WordWithBits<32>>,
    ) {
        Self::StoreElement_SeqTwoByteString(
            this,
            Uninitialized::<SeqTwoByteString>::object(object),
            access as *const ElementAccess,
            index,
            V::<Any>::new_T::<WordWithBits<32>>(value),
            (*access).is_array_buffer_load,
            /* maybe_initializing_or_transitioning */ true,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_AllocateHeapNumberWithValue_V_Float64_Factory_ptr_698de(
        this: *mut Self,
        value: V<FloatWithBits<64>>,
        factory: *mut Factory,
    ) -> V<HeapNumber> {
        let mut result = Self::turboshaft_Allocate_ConstOrV_Word64_usize_AllocationType_Allocation_dd311::<HeapNumber>(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            ConstOrV_Word64_usize::new_Word64(Self::turboshaft_IntPtrConstant_isize_0eabc(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                size_of::<HeapNumber>() as isize,
            )),
            allocation_type::kYoung,
            kTaggedAligned,
        );
        Self::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_9a91b::<HeapNumber>(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &raw mut result,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            V::<Any>::new_T::<Map>(Self::turboshaft_HeapConstant_T_2471_8f0c7::<Map>(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                FactoryBase::<Factory>::internal_heap_number_map_285fb(factory as *mut FactoryBase<Factory>),
            )),
        );
        Self::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_9a91b::<HeapNumber>(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &raw mut result,
            &AccessBuilder::ForHeapNumberValue(),
            V::<Any>::new_T::<FloatWithBits<64>>(value),
        );
        Self::FinishInitialization::<HeapNumber>(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &raw mut result,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_LoadExternalPointer_V_Word32_ExternalPointerTag_9c890(
        this: *mut Self,
        handle: V<WordWithBits<32>>,
        tag: ExternalPointerTag,
    ) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::new_OpIndex(Self::turboshaft_ReduceIfReachableLoadExternalPointer_V_Word32_ExternalPointerTag_V_Word32_ExternalPointerTag_5897_d5b0f(this, handle, tag))
    }

    #[inline]
    pub unsafe fn turboshaft_ParentFramePointer_82e0d(this: *mut Self) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::new_OpIndex(Self::turboshaft_ReduceIfReachableFrameConstant_Kind_Kind_5897_f6fe2(
            this,
            frame_constant_op_kind::kParentFramePointer,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_LoadRootRegister_297a1(this: *mut Self) -> OpIndex {
        Self::turboshaft_ReduceIfReachableLoadRootRegister_5897_894ec(this)
    }

    #[inline]
    pub unsafe fn turboshaft_Unreachable_8ec43(this: *mut Self) -> V<None_> {
        Self::turboshaft_ReduceIfReachableUnreachable_5897_022b2(this);
        V::<None_>::Invalid()
    }

    #[inline]
    pub unsafe fn turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_c3e11(
        this: *mut Self,
        index: i32,
        rep: RegisterRepresentation,
        debug_name: *const i8,
    ) -> OpIndex {
        // Parameter indices might be negative.
        let cache_location = index.wrapping_sub(kMinParameterIndex);
        if cache_location as usize >= <base_SmallVector_fb147<OpIndex, 16>>::size(&raw const (*this).cached_parameters_)
        {
            <base_SmallVector_fb147<OpIndex, 16>>::resize_T(
                &raw mut (*this).cached_parameters_,
                cache_location.wrapping_add(1) as usize,
                &OpIndex::new(),
            );
        }
        let cached_param = <base_SmallVector_fb147<OpIndex, 16>>::op_index(
            &raw mut (*this).cached_parameters_,
            cache_location as usize,
        );
        if !(*cached_param).valid() {
            // Note: When in unreachable code, this will return OpIndex::Invalid, so
            // the cached state is unchanged.
            *cached_param = Self::ReduceIfReachableParameter_i32_8f0d(this, index, rep, debug_name);
        }
        *cached_param
    }

    #[inline]
    pub unsafe fn Parameter_BytecodeArray(this: *mut Self, index: i32, debug_name: *const i8) -> V<BytecodeArray> {
        V::<BytecodeArray>::new_OpIndex(Self::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_c3e11(
            this,
            index,
            V::<BytecodeArray>::turboshaft_rep_e6107,
            debug_name,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_Object(this: *mut Self, index: i32, debug_name: *const i8) -> V<Object> {
        V::<Object>::new_OpIndex(Self::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_c3e11(
            this,
            index,
            V::<Object>::turboshaft_rep_93145,
            debug_name,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_Word64(this: *mut Self, index: i32, debug_name: *const i8) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::new_OpIndex(Self::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_c3e11(
            this,
            index,
            V::<WordWithBits<64>>::turboshaft_rep_5a7ad.base,
            debug_name,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_Call_AnyOrNone_V_CallTarget_OptionalV_LazyFrameState_Vector_co_0e6dc(
        this: *mut Self,
        callee: V<CallTarget>,
        frame_state: OptionalV<LazyFrameState>,
        arguments: base_Vector_d161b<OpIndex>,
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
        frame_state: OptionalV<LazyFrameState>,
        context: V<Context>,
        args: *const builtin_NonNumberToNumeric_Arguments,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> V<Numeric> {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V::<Numeric>::Invalid();
        }
        let compiling_builtins =
            PipelineData::pipeline_kind(Assembler_e670::data(Self::Asm(this))) == turboshaft_pipeline_kind::kTSABuiltin;
        let mut arguments = rt::room!(base_SmallVector_fb147<OpIndex, 8>);
        CallDescriptorBuilder::turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_af725(&raw mut arguments, args);
        let _arguments = rt::guard(&raw mut arguments);
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(&raw mut arguments, context.base);
        let isolate = PipelineData::isolate(Assembler_e670::data(Self::Asm(this)));
        V::<Numeric>::CastIfNeeded::<Any>(Self::turboshaft_CallBuiltinImpl_Isolate_ptr_Builtin_OptionalV_LazyFrameState_Ve_cf6c2(this, isolate, builtin_NonNumberToNumeric::kFunction, frame_state, base_VectorOf_T_256_5c07f::<OpIndex, 8>(&raw mut arguments).to_Vector_const_OpIndex_OpIndex(), builtin_Descriptor::<builtin_NonNumberToNumeric>::turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_ea9b1(stub_call_mode::kCallCodeObject, Graph::graph_zone(Assembler_e670::output_graph(Self::Asm(this))), lazy_deopt_on_throw, !compiling_builtins), builtin_NonNumberToNumeric::kEffects))
    }

    #[inline]
    pub unsafe fn CallRuntimeImpl_BigIntUnaryOp(
        this: *mut Self,
        frame_state: OptionalV<LazyFrameState>,
        context: V<Context>,
        args: *const runtime_BigIntUnaryOp_Arguments,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> V<BigInt> {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V::<BigInt>::Invalid();
        }
        let result_size = (*Runtime::FunctionForId(runtime_BigIntUnaryOp::kFunction)).result_size as i32;
        let compiling_builtins =
            PipelineData::pipeline_kind(Assembler_e670::data(Self::Asm(this))) == turboshaft_pipeline_kind::kTSABuiltin;
        let mut arguments = rt::room!(base_SmallVector_fb147<OpIndex, 8>);
        CallDescriptorBuilder::turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_a8d28(&raw mut arguments, args);
        let _arguments = rt::guard(&raw mut arguments);
        let actual_argument_count = <base_SmallVector_fb147<OpIndex, 8>>::size(&raw const arguments);
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(
            &raw mut arguments,
            Self::turboshaft_ExternalConstant_ExternalReference_767bf(
                this,
                ExternalReference::Create(runtime_BigIntUnaryOp::kFunction),
            ),
        );
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(
            &raw mut arguments,
            Self::turboshaft_Word32Constant_i32_19092(this, actual_argument_count as i32).base,
        );
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(&raw mut arguments, context.base);
        let isolate = PipelineData::isolate(Assembler_e670::data(Self::Asm(this)));
        let desc =
            runtime_Descriptor::<runtime_BigIntUnaryOp>::turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_37677(
                actual_argument_count,
                Graph::graph_zone(Assembler_e670::output_graph(Self::Asm(this))),
                lazy_deopt_on_throw,
                !compiling_builtins,
            );
        V::<BigInt>::CastIfNeeded::<UntaggedUnion<Any, None_>>(
            Self::turboshaft_Call_AnyOrNone_V_CallTarget_OptionalV_LazyFrameState_Vector_co_0e6dc(
                this,
                V::<CallTarget>::new_T::<Code>(
                    Self::turboshaft_CEntryStubConstant_Isolate_ptr_i32_ArgvMode_bool_471d8(
                        this,
                        isolate,
                        result_size,
                        argv_mode::kStack,
                        false,
                    ),
                ),
                frame_state,
                base_VectorOf_T_256_5c07f::<OpIndex, 8>(&raw mut arguments).to_Vector_const_OpIndex_OpIndex(),
                desc,
                kEffects,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntimeImpl_ReThrow(
        this: *mut Self,
        frame_state: OptionalV<LazyFrameState>,
        context: V<Context>,
        args: *const runtime_ReThrow_Arguments,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> V<Any> {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V::<Any>::Invalid();
        }
        let result_size = (*Runtime::FunctionForId(runtime_ReThrow::kFunction)).result_size as i32;
        let compiling_builtins =
            PipelineData::pipeline_kind(Assembler_e670::data(Self::Asm(this))) == turboshaft_pipeline_kind::kTSABuiltin;
        let mut arguments = rt::room!(base_SmallVector_fb147<OpIndex, 8>);
        CallDescriptorBuilder::turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_ac1a4(&raw mut arguments, args);
        let _arguments = rt::guard(&raw mut arguments);
        let actual_argument_count = <base_SmallVector_fb147<OpIndex, 8>>::size(&raw const arguments);
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(
            &raw mut arguments,
            Self::turboshaft_ExternalConstant_ExternalReference_767bf(
                this,
                ExternalReference::Create(runtime_ReThrow::kFunction),
            ),
        );
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(
            &raw mut arguments,
            Self::turboshaft_Word32Constant_i32_19092(this, actual_argument_count as i32).base,
        );
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(&raw mut arguments, context.base);
        let isolate = PipelineData::isolate(Assembler_e670::data(Self::Asm(this)));
        let desc = runtime_Descriptor::<runtime_ReThrow>::turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_27b8d(
            actual_argument_count,
            Graph::graph_zone(Assembler_e670::output_graph(Self::Asm(this))),
            lazy_deopt_on_throw,
            !compiling_builtins,
        );
        V::<Any>::CastIfNeeded::<UntaggedUnion<Any, None_>>(
            Self::turboshaft_Call_AnyOrNone_V_CallTarget_OptionalV_LazyFrameState_Vector_co_0e6dc(
                this,
                V::<CallTarget>::new_T::<Code>(
                    Self::turboshaft_CEntryStubConstant_Isolate_ptr_i32_ArgvMode_bool_471d8(
                        this,
                        isolate,
                        result_size,
                        argv_mode::kStack,
                        false,
                    ),
                ),
                frame_state,
                base_VectorOf_T_256_5c07f::<OpIndex, 8>(&raw mut arguments).to_Vector_const_OpIndex_OpIndex(),
                desc,
                kEffects,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_BigIntUnaryOp(
        this: *mut Self,
        context: V<Context>,
        args: *const runtime_BigIntUnaryOp_Arguments,
    ) -> V<BigInt> {
        Self::CallRuntimeImpl_BigIntUnaryOp(
            this,
            OptionalV::<LazyFrameState>::Nullopt(),
            context,
            args,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_ReThrow(
        this: *mut Self,
        context: V<Context>,
        args: *const runtime_ReThrow_Arguments,
    ) -> V<Any> {
        Self::CallRuntimeImpl_ReThrow(
            this,
            OptionalV::<LazyFrameState>::Nullopt(),
            context,
            args,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_CallBuiltinImpl_Isolate_ptr_Builtin_OptionalV_LazyFrameState_Ve_cf6c2(
        this: *mut Self,
        isolate: *mut Isolate,
        builtin: Builtin,
        frame_state: OptionalV<LazyFrameState>,
        arguments: base_Vector_d161b<OpIndex>,
        desc: *const TSCallDescriptor,
        effects: OpEffects,
    ) -> V<Any> {
        let callable = Builtins::CallableFor(isolate, builtin);
        V::<Any>::new_T::<UntaggedUnion<Any, None_>>(
            Self::turboshaft_Call_AnyOrNone_V_CallTarget_OptionalV_LazyFrameState_Vector_co_0e6dc(
                this,
                V::<CallTarget>::new_T::<Code>(Self::turboshaft_HeapConstant_T_2471_8f0c7::<Code>(
                    this,
                    callable.code(),
                )),
                frame_state,
                arguments,
                desc,
                effects,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_TailCall_V_CallTarget_Vector_const_OpIndex_TSCallDescrip_c1352(
        this: *mut Self,
        callee: V<CallTarget>,
        arguments: base_Vector_d161b<OpIndex>,
        descriptor: *const TSCallDescriptor,
    ) {
        Self::ReduceIfReachableTailCall_V_CallTarget_b9a3(this, callee, arguments, descriptor);
    }

    #[inline]
    pub unsafe fn turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_e9331(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        inlined: bool,
        data: *const FrameStateData,
    ) -> V_AnyFrameState {
        V_AnyFrameState::Cast(Self::ReduceIfReachableFrameState_d130(this, inputs, inlined, data))
    }

    #[inline]
    pub unsafe fn turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_38692(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        Self::ReduceIfReachablePhi_24b6(this, inputs, rep)
    }

    #[inline]
    pub unsafe fn turboshaft_Phi_BigInt_Vector_V_BigInt_ref_4310_2d10e(
        this: *mut Self,
        inputs: *const base_Vector_02473<V<BigInt>>,
    ) -> V<BigInt> {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V::<BigInt>::new_OpIndex(OpIndex::Invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        V::<BigInt>::new_OpIndex(Self::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_38692(
            this,
            base_VectorOf_T_usize_249_a1b3f::<OpIndex>(inputs_begin, (*inputs).length() as usize)
                .to_Vector_const_OpIndex_OpIndex(),
            V::<BigInt>::turboshaft_rep_00ad7,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_Phi_Boolean_Vector_V_Boolean_ref_4310_6ba75(
        this: *mut Self,
        inputs: *const base_Vector_02473<V<Boolean>>,
    ) -> V<Boolean> {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V::<Boolean>::new_OpIndex(OpIndex::Invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        V::<Boolean>::new_OpIndex(Self::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_38692(
            this,
            base_VectorOf_T_usize_249_a1b3f::<OpIndex>(inputs_begin, (*inputs).length() as usize)
                .to_Vector_const_OpIndex_OpIndex(),
            V::<Boolean>::turboshaft_rep_da3e7,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_Phi_Object_Vector_V_Object_ref_4310_c7fad(
        this: *mut Self,
        inputs: *const base_Vector_02473<V<Object>>,
    ) -> V<Object> {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V::<Object>::new_OpIndex(OpIndex::Invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        V::<Object>::new_OpIndex(Self::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_38692(
            this,
            base_VectorOf_T_usize_249_a1b3f::<OpIndex>(inputs_begin, (*inputs).length() as usize)
                .to_Vector_const_OpIndex_OpIndex(),
            V::<Object>::turboshaft_rep_93145,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_Phi_String__Vector_V_String__ref_4310_41391(
        this: *mut Self,
        inputs: *const base_Vector_02473<V<String_>>,
    ) -> V<String_> {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V::<String_>::new_OpIndex(OpIndex::Invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        V::<String_>::new_OpIndex(Self::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_38692(
            this,
            base_VectorOf_T_usize_249_a1b3f::<OpIndex>(inputs_begin, (*inputs).length() as usize)
                .to_Vector_const_OpIndex_OpIndex(),
            V::<String_>::turboshaft_rep_97910,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_Phi_Union_HeapNumber_Undefined_Vector_V_Union_HeapNumber_Undefined_ref_4310_ec1a5(
        this: *mut Self,
        inputs: *const base_Vector_02473<V_Union_HeapNumber_Undefined>,
    ) -> V_Union_HeapNumber_Undefined {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V_Union_HeapNumber_Undefined::new_OpIndex(OpIndex::Invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        V_Union_HeapNumber_Undefined::new_OpIndex(
            Self::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_38692(
                this,
                base_VectorOf_T_usize_249_a1b3f::<OpIndex>(inputs_begin, (*inputs).length() as usize)
                    .to_Vector_const_OpIndex_OpIndex(),
                V_Union_HeapNumber_Undefined::turboshaft_rep_baec8,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Phi_Number_Vector_V_Number_ref_4310_f6177(
        this: *mut Self,
        inputs: *const base_Vector_02473<V_Number>,
    ) -> V_Number {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V_Number::new_OpIndex(OpIndex::Invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        V_Number::new_OpIndex(Self::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_38692(
            this,
            base_VectorOf_T_usize_249_a1b3f::<OpIndex>(inputs_begin, (*inputs).length() as usize)
                .to_Vector_const_OpIndex_OpIndex(),
            V_Number::turboshaft_rep_1098e,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_Phi_Float64_Vector_V_Float64_ref_4310_6ad07(
        this: *mut Self,
        inputs: *const Vector_V_Float64,
    ) -> V<FloatWithBits<64>> {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V::<FloatWithBits<64>>::new_OpIndex(OpIndex::Invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        V::<FloatWithBits<64>>::new_OpIndex(Self::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_38692(
            this,
            base_VectorOf_T_usize_249_a1b3f::<OpIndex>(inputs_begin, (*inputs).length() as usize)
                .to_Vector_const_OpIndex_OpIndex(),
            V::<FloatWithBits<64>>::turboshaft_rep_81058.base,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_Phi_Word32_Vector_V_Word32_ref_4310_f5d42(
        this: *mut Self,
        inputs: *const Vector_V_Word32,
    ) -> V<WordWithBits<32>> {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V::<WordWithBits<32>>::new_OpIndex(OpIndex::Invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        V::<WordWithBits<32>>::new_OpIndex(Self::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_38692(
            this,
            base_VectorOf_T_usize_249_a1b3f::<OpIndex>(inputs_begin, (*inputs).length() as usize)
                .to_Vector_const_OpIndex_OpIndex(),
            V::<WordWithBits<32>>::turboshaft_rep_cb902.base,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_ee344(
        this: *mut Self,
        first: OpIndex,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        Self::turboshaft_ReduceIfReachablePendingLoopPhi_OpIndex_RegisterRepresentation_OpIndex_RegisterRepresentation_5897_ee2de(this, first, rep)
    }

    #[inline]
    pub unsafe fn turboshaft_MakeTuple_Vector_const_V_Any_a7fac(
        this: *mut Self,
        indices: base_Vector_d161b<V<Any>>,
    ) -> V<Any> {
        V::<Any>::new_OpIndex(
            Self::turboshaft_ReduceIfReachableMakeTuple_Vector_const_V_Any_Vector_const_V_Any_5897_d7c1d(this, indices),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Projection_V_Any_u16_RegisterRepresentation_5b90b(
        this: *mut Self,
        tuple: V<Any>,
        index: u16,
        rep: RegisterRepresentation,
    ) -> V<Any> {
        V::<Any>::new_OpIndex(Self::turboshaft_ReduceIfReachableProjection_V_Any_u16_RegisterRepresentation_V_Any_u16_RegisterRepresentation_5897_c904d(this, tuple, index, rep))
    }

    /// CatchBlockBegin should always be the 1st operation of a catch handler, and
    /// returns the value of the exception that was caught. Because of split-edge
    /// form, catch handlers cannot have multiple predecessors (since their
    /// predecessors always end with CheckException, which has 2 successors). As
    /// such, when multiple CheckException go to the same catch handler,
    /// Assembler::AddPredecessor and Assembler::SplitEdge take care of introducing
    /// additional intermediate catch handlers, which are then wired to the
    /// original catch handler. When calling `__ CatchBlockBegin` at the begining
    /// of the original catch handler, a Phi of the CatchBlockBegin of the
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
    ///     | 3: DidntThrow(1)   |        | 4: CatchBlockBegin |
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
    ///               | 3: DidntThrow(1)   |        | 7: CatchBlockBegin |
    ///               | 4: CallOp(...)     |        | 8: Goto(B6)        |
    ///               | 5: CheckException  |        +--------------------+
    ///               +--------------------+                        \
    ///                   /              \                           \
    ///                  /                \                           \
    ///                 /                  \                           \
    ///     + B3 ----------------+        + B5 ----------------+       |
    ///     | 6: DidntThrow(4)   |        | 9: CatchBlockBegin |       |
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
    /// `11: Phi(7, 9)` was emitted when calling `CatchBlockBegin` in order to map
    /// `4: CatchBlockBegin` from the input graph.
    ///
    /// Besides AddPredecessor and SplitEdge in Assembler, most of the machinery to
    /// make this work is in ReducerBase (in particular,
    /// `REDUCE(CatchBlockBegin)`, `REDUCE(Call)`, `REDUCE(CheckException)` and
    /// `CatchIfInCatchScope`).
    #[inline]
    pub unsafe fn turboshaft_CatchBlockBegin_5db25(this: *mut Self) -> V<Object> {
        V::<Object>::new_OpIndex(Self::turboshaft_ReduceIfReachableCatchBlockBegin_5897_cb7fc(this))
    }

    #[inline]
    pub unsafe fn turboshaft_Goto_Block_ptr_e4b3f(this: *mut Self, destination: *mut Block) {
        let is_backedge = Block::IsBound(destination);
        Self::turboshaft_Goto_Block_ptr_bool_ecfb9(this, destination, is_backedge);
    }

    #[inline]
    pub unsafe fn turboshaft_Goto_Block_ptr_bool_ecfb9(this: *mut Self, destination: *mut Block, is_backedge: bool) {
        Self::turboshaft_ReduceIfReachableGoto_Block_ptr_bool_Block_ptr_bool_5897_1d0df(this, destination, is_backedge);
    }

    #[inline]
    pub unsafe fn turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_d61ac(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) {
        Self::ReduceIfReachableBranch_V_Word32_297b(this, condition, if_true, if_false, hint);
    }

    #[inline]
    pub unsafe fn turboshaft_Branch_ConditionWithHint_Block_ptr_Block_ptr_45eac(
        this: *mut Self,
        condition: ConditionWithHint,
        if_true: *mut Block,
        if_false: *mut Block,
    ) {
        Self::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_d61ac(
            this,
            condition.condition(),
            if_true,
            if_false,
            condition.hint(),
        );
    }

    /// Return `true` if the control flow after the conditional jump is reachable.
    #[inline]
    pub unsafe fn turboshaft_GotoIf_V_Word32_Block_ptr_BranchHint_f08a0(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        if_true: *mut Block,
        hint: BranchHint,
    ) -> ConditionalGotoStatus {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            // What we return here should not matter.
            return kBranch;
        }
        let if_false = Assembler_e670::NewBlock(Self::Asm(this));
        Self::turboshaft_BranchAndBind_V_Word32_Block_ptr_Block_ptr_BranchHint_Block_p_72f90(
            this, condition, if_true, if_false, hint, if_false,
        )
    }

    /// Return `true` if the control flow after the conditional jump is reachable.
    #[inline]
    pub unsafe fn turboshaft_GotoIfNot_V_Word32_Block_ptr_BranchHint_7eb9d(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        if_false: *mut Block,
        hint: BranchHint,
    ) -> ConditionalGotoStatus {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            // What we return here should not matter.
            return kBranch;
        }
        let if_true = Assembler_e670::NewBlock(Self::Asm(this));
        Self::turboshaft_BranchAndBind_V_Word32_Block_ptr_Block_ptr_BranchHint_Block_p_72f90(
            this, condition, if_true, if_false, hint, if_true,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Comment_i8_ptr_5b84b(this: *mut Self, message: *const i8) {
        Self::turboshaft_ReduceIfReachableComment_const_i8_ptr_i8_ptr_5897_2096a(this, message);
    }

    #[inline]
    pub unsafe fn turboshaft_Comment_string_ref_130b7(this: *mut Self, message: *const basic_string<i8>) {
        let length = <basic_string<i8>>::__Cr_length_const_f9999(message).wrapping_add(1);
        let zone_buffer = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(
            ZoneWithName::op_arrow(PipelineData::compilation_zone(Assembler_e670::data(Self::Asm(this)))),
            length,
        );
        MemCopy(
            zone_buffer as *mut rt::c_void,
            <basic_string<i8>>::__Cr_c_str_const_e0295(message) as *const rt::c_void,
            length,
        );
        Self::turboshaft_Comment_i8_ptr_5b84b(this, zone_buffer);
    }

    #[inline]
    pub unsafe fn turboshaft_CodeComment_MessageWithSourceLocation_4759_8b060(
        this: *mut Self,
        message: CodeAssembler_MessageWithSourceLocation,
    ) {
        if !FlagValues::code_comments.to_bool() {
            return;
        }
        rt::local!(s, ostringstream);
        ostringstream::ctor(s);
        let _s = rt::guard(s);
        {
            let unused_tmp_array_for_use_macro: [Use; 1] =
                [Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(s as *mut ostream, message.message))];
        }
        if message.loc.to_bool() {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(s as *mut ostream, c" - ".as_ptr()),
                    {
                        SourceLocation::ToString(t_1.p(), &raw const message.loc);
                        t_1.live()
                    },
                );
            }
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            ostringstream::str_(t_2.p(), s);
            Self::turboshaft_Comment_string_ref_130b7(this, t_2.live());
        }
    }

    #[inline]
    pub unsafe fn turboshaft_HeapNumberMapConstant_bd657(this: *mut Self) -> V<Map> {
        Self::turboshaft_LoadRoot_5128_48533::<Map, 20>(this)
    }

    #[inline]
    pub unsafe fn turboshaft_SeqTwoByteStringMapConstant_da394(this: *mut Self) -> V<Map> {
        Self::turboshaft_LoadRoot_5128_48533::<Map, 127>(this)
    }

    #[inline]
    pub unsafe fn turboshaft_UndefinedConstant_b532d(this: *mut Self) -> V<Undefined> {
        Self::turboshaft_LoadRoot_5128_48533::<Undefined, 0>(this)
    }

    #[inline]
    pub unsafe fn turboshaft_IsHeapNumberMap_V_Object_5f5ae(this: *mut Self, value: V<Object>) -> V<WordWithBits<32>> {
        Self::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_d319f(
            this,
            V::<MaybeObject>::new_T::<Object>(value),
            V::<MaybeObject>::new_T::<Map>(Self::turboshaft_HeapNumberMapConstant_bd657(this)),
        )
    }

    #[inline]
    pub unsafe fn IsUndefined(this: *mut Self, value: V<Object>) -> V<WordWithBits<32>> {
        Self::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_d319f(
            this,
            V::<MaybeObject>::new_T::<Object>(value),
            V::<MaybeObject>::new_T::<Undefined>(Self::turboshaft_UndefinedConstant_b532d(this)),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(
        this: *mut Self,
        v: *const ConstOrV_Word32_u32,
    ) -> V<WordWithBits<32>> {
        if (*v).turboshaft_is_constant_const_fd403() {
            Self::turboshaft_Word32Constant_u32_f49df(this, ConstOrV_Word32_u32::constant_value(v))
        } else {
            (*v).turboshaft_value_const_2a0a9()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_resolve_ConstOrV_Word64_usize_ref_94cc0(
        this: *mut Self,
        v: *const ConstOrV_Word64_usize,
    ) -> V<WordWithBits<64>> {
        if ConstOrV_Word64_usize::turboshaft_is_constant_const_b83e7(v) {
            Self::turboshaft_Word64Constant_usize_218a6(this, ConstOrV_Word64_usize::constant_value(v))
        } else {
            ConstOrV_Word64_usize::turboshaft_value_const_1cb81(v)
        }
    }

    #[inline]
    pub unsafe fn turboshaft_resolve_ConstOrV_Float32_f32_ref_eda6c(
        this: *mut Self,
        v: *const ConstOrV_Float32_f32,
    ) -> V<FloatWithBits<32>> {
        if (*v).turboshaft_is_constant_const_fd403() {
            Self::turboshaft_Float32Constant_f32_6bce6(this, ConstOrV_Float32_f32::constant_value(v))
        } else {
            (*v).turboshaft_value_const_2a0a9()
        }
    }

    #[inline]
    pub unsafe fn turboshaft_resolve_ConstOrV_Float64_f64_ref_fadad(
        this: *mut Self,
        v: *const ConstOrV_Float64_f64,
    ) -> V<FloatWithBits<64>> {
        if ConstOrV_Float64_f64::turboshaft_is_constant_const_b83e7(v) {
            Self::turboshaft_Float64Constant_f64_c3de2(this, ConstOrV_Float64_f64::constant_value(v))
        } else {
            ConstOrV_Float64_f64::turboshaft_value_const_1cb81(v)
        }
    }

    #[inline]
    pub unsafe fn turboshaft_resolve_ConstOrV_Smi_Tagged_Smi_ref_8017e(
        this: *mut Self,
        v: *const ConstOrV<Smi, Tagged_Smi>,
    ) -> V<Smi> {
        if ConstOrV::<Smi, Tagged_Smi>::turboshaft_is_constant_const_b83e7(v) {
            Self::turboshaft_SmiConstant_Tagged_Smi_f3045(this, ConstOrV::<Smi, Tagged_Smi>::constant_value(v))
        } else {
            ConstOrV::<Smi, Tagged_Smi>::turboshaft_value_const_1cb81(v)
        }
    }

    #[inline]
    pub unsafe fn turboshaft_CanonicalizeEmbeddedBuiltinsConstantIfNeeded_Handle_HeapObject_b11aa(
        this: *mut Self,
        object: Handle<HeapObject>,
    ) {
        let isolate = PipelineData::isolate(Assembler_e670::data(Self::Asm(this)));
        if isolate.is_null() {
            return;
        }
        if !Isolate::IsGeneratingEmbeddedBuiltins(isolate) {
            return;
        }
        CanonicalizeEmbeddedBuiltinsConstantIfNeededImpl(isolate, object);
    }

    /// These methods are used by the assembler macros (BIND, BIND_LOOP, GOTO,
    /// GOTO_IF).
    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_54730(
        this: *mut Self,
        label: *mut turboshaft_Label_12b82,
        bind_location: SourceLocation,
    ) -> __Cr_tuple_39ed7<bool> {
        // LoopLabels need to be bound with `BIND_LOOP` instead of `BIND`.
        turboshaft_LabelBase_d9fa1::<false>::Bind_Assembler_e670_ref(
            label as *mut turboshaft_LabelBase_d9fa1<false>,
            Self::Asm(this),
            bind_location,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_Bind_Label_BigInt_Label_BigInt_ref_SourceLocation_5684_c2f75(
        this: *mut Self,
        label: *mut turboshaft_Label_6dde7<BigInt>,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_BigInt {
        // LoopLabels need to be bound with `BIND_LOOP` instead of `BIND`.
        turboshaft_LabelBase_e0b1d::<false, BigInt>::Bind_5757(
            label as *mut turboshaft_LabelBase_e0b1d<false, BigInt>,
            Self::Asm(this),
            bind_location,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_Bind_Label_Boolean_Label_Boolean_ref_SourceLocation_5684_14bde(
        this: *mut Self,
        label: *mut turboshaft_Label_6dde7<Boolean>,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_Boolean {
        // LoopLabels need to be bound with `BIND_LOOP` instead of `BIND`.
        turboshaft_LabelBase_e0b1d::<false, Boolean>::Bind_f993(
            label as *mut turboshaft_LabelBase_e0b1d<false, Boolean>,
            Self::Asm(this),
            bind_location,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_Bind_Label_Object_Label_Object_ref_SourceLocation_5684_574e9(
        this: *mut Self,
        label: *mut turboshaft_Label_6dde7<Object>,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_Object {
        // LoopLabels need to be bound with `BIND_LOOP` instead of `BIND`.
        turboshaft_LabelBase_e0b1d::<false, Object>::Bind_330b(
            label as *mut turboshaft_LabelBase_e0b1d<false, Object>,
            Self::Asm(this),
            bind_location,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_Bind_Label_String__Label_String__ref_SourceLocation_5684_ede3a(
        this: *mut Self,
        label: *mut turboshaft_Label_6dde7<String_>,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_String_ {
        // LoopLabels need to be bound with `BIND_LOOP` instead of `BIND`.
        turboshaft_LabelBase_e0b1d::<false, String_>::Bind_c60a(
            label as *mut turboshaft_LabelBase_e0b1d<false, String_>,
            Self::Asm(this),
            bind_location,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_Bind_Label_Union_HeapNumber_Undefined_Label_Union_HeapNumber_Undefined_ref_SourceLoca_5b75d(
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
    pub unsafe fn turboshaft_ControlFlowHelper_Bind_Label_Number_Label_Number_ref_SourceLocation_5684_4f3e5(
        this: *mut Self,
        label: *mut Label_Number,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_Number {
        // LoopLabels need to be bound with `BIND_LOOP` instead of `BIND`.
        LabelBase_0_Number::Bind_66db(label as *mut LabelBase_0_Number, Self::Asm(this), bind_location)
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_Bind_Label_Float64_Label_Float64_ref_SourceLocation_5684_2b799(
        this: *mut Self,
        label: *mut turboshaft_Label_6dde7<FloatWithBits<64>>,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_Float64 {
        // LoopLabels need to be bound with `BIND_LOOP` instead of `BIND`.
        LabelBase_0_Float64::Bind_bfa0(label as *mut LabelBase_0_Float64, Self::Asm(this), bind_location)
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_954fd(
        this: *mut Self,
        label: *mut turboshaft_Label_6dde7<WordWithBits<32>>,
        bind_location: SourceLocation,
    ) -> tuple_bool_V_Word32 {
        // LoopLabels need to be bound with `BIND_LOOP` instead of `BIND`.
        LabelBase_0_Word32::Bind_49cc(label as *mut LabelBase_0_Word32, Self::Asm(this), bind_location)
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_EndLoop_LoopLabel_LoopLabel_ref_5702_0000b(
        this: *mut Self,
        label: *mut turboshaft_LoopLabel_cdac9,
    ) {
        turboshaft_LoopLabel_cdac9::EndLoop_0aa3(label, Self::Asm(this));
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_While_function_fn_63995(
        ret: *mut tuple_bool_LoopLabel_Label,
        this: *mut Self,
        cond_builder: *mut __Cr_function_fn_f9fd1,
    ) {
        rt::local!(loop_header, turboshaft_LoopLabel_cdac9);
        turboshaft_LoopLabel_cdac9::ctor_f3b8(loop_header, this, SourceLocation::CurrentIfDebug());
        let _loop_header = rt::guard(loop_header);
        rt::local!(loop_exit, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_f7af(loop_exit, this, kUnknown, SourceLocation::CurrentIfDebug());
        let _loop_exit = rt::guard(loop_exit);
        Self::turboshaft_ControlFlowHelper_Goto_LoopLabel_LoopLabel_ref_tuple_ref_5784_f0969(
            this,
            loop_header,
            rt::zeroed!(__Cr_tuple_ae173),
        );
        let bound =
            turboshaft_LoopLabel_cdac9::BindLoop_622d(loop_header, Self::Asm(this), SourceLocation::CurrentIfDebug())
                .parts()
                .0;
        let cond = __Cr_function_fn_f9fd1::call(cond_builder);
        Self::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_4f031(
            this,
            ConditionWithHint::new(cond, branch_hint::kNone),
            loop_exit,
            rt::zeroed!(__Cr_tuple_ae173),
        );
        make_tuple_bool_ref_LoopLabel_Label(ret, bound, loop_header, loop_exit);
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_EndWhileLoop_LoopLabel_Label_LoopLabel_ref_Label_ref_5775_387d3(
        this: *mut Self,
        header_label: *mut turboshaft_LoopLabel_cdac9,
        exit_label: *mut turboshaft_Label_12b82,
    ) {
        Self::turboshaft_ControlFlowHelper_Goto_LoopLabel_LoopLabel_ref_tuple_ref_5784_f0969(
            this,
            header_label,
            rt::zeroed!(__Cr_tuple_ae173),
        );
        Self::turboshaft_ControlFlowHelper_EndLoop_LoopLabel_LoopLabel_ref_5702_0000b(this, header_label);
        Self::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_54730(
            this,
            exit_label,
            SourceLocation::CurrentIfDebug(),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_34e0f(
        this: *mut Self,
        label: *mut turboshaft_Label_12b82,
        values: __Cr_tuple_ae173,
    ) {
        let resolved_values = ResolveAll::<Assembler_e670>(Self::Asm(this), values);
        turboshaft_LabelBase_d9fa1::<false>::Goto_Assembler_e670_ref(
            label as *mut turboshaft_LabelBase_d9fa1<false>,
            Self::Asm(this),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_aed8d(
        this: *mut Self,
        label: *mut turboshaft_Label_6dde7<FloatWithBits<64>>,
        values: *const __Cr_tuple_39ed7<ConstOrV_Float64_f64>,
    ) {
        let resolved_values = ResolveAll_be5b(Self::Asm(this), values);
        LabelBase_0_Float64::Goto_Assembler_e670_ref(
            label as *mut LabelBase_0_Float64,
            Self::Asm(this),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__8ceb4(
        this: *mut Self,
        label: *mut turboshaft_Label_6dde7<WordWithBits<32>>,
        values: *const __Cr_tuple_39ed7<ConstOrV_Word32_u32>,
    ) {
        let resolved_values = ResolveAll_cd98(Self::Asm(this), values);
        LabelBase_0_Word32::Goto_Assembler_e670_ref(
            label as *mut LabelBase_0_Word32,
            Self::Asm(this),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_Goto_LoopLabel_LoopLabel_ref_tuple_ref_5784_f0969(
        this: *mut Self,
        label: *mut turboshaft_LoopLabel_cdac9,
        values: __Cr_tuple_ae173,
    ) {
        let resolved_values = ResolveAll::<Assembler_e670>(Self::Asm(this), values);
        turboshaft_LoopLabel_cdac9::Goto_5ed7(label, Self::Asm(this), &raw const resolved_values);
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_e4eac(
        this: *mut Self,
        condition: ConditionWithHint,
        label: *mut turboshaft_Label_12b82,
        values: __Cr_tuple_ae173,
    ) {
        let resolved_values = ResolveAll::<Assembler_e670>(Self::Asm(this), values);
        turboshaft_LabelBase_d9fa1::<false>::GotoIf_7a01(
            label as *mut turboshaft_LabelBase_d9fa1<false>,
            Self::Asm(this),
            condition.condition().base,
            condition.hint(),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_72f96(
        this: *mut Self,
        condition: ConditionWithHint,
        label: *mut turboshaft_Label_6dde7<FloatWithBits<64>>,
        values: *const __Cr_tuple_39ed7<ConstOrV_Float64_f64>,
    ) {
        let resolved_values = ResolveAll_be5b(Self::Asm(this), values);
        LabelBase_0_Float64::GotoIf_Assembler_e670_ref(
            label as *mut LabelBase_0_Float64,
            Self::Asm(this),
            condition.condition().base,
            condition.hint(),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_9f8c8(
        this: *mut Self,
        condition: ConditionWithHint,
        label: *mut turboshaft_Label_6dde7<WordWithBits<32>>,
        values: *const __Cr_tuple_39ed7<ConstOrV_Word32_u32>,
    ) {
        let resolved_values = ResolveAll_cd98(Self::Asm(this), values);
        LabelBase_0_Word32::GotoIf_Assembler_e670_ref(
            label as *mut LabelBase_0_Word32,
            Self::Asm(this),
            condition.condition().base,
            condition.hint(),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_4f031(
        this: *mut Self,
        condition: ConditionWithHint,
        label: *mut turboshaft_Label_12b82,
        values: __Cr_tuple_ae173,
    ) {
        let resolved_values = ResolveAll::<Assembler_e670>(Self::Asm(this), values);
        turboshaft_LabelBase_d9fa1::<false>::GotoIfNot_53f3(
            label as *mut turboshaft_LabelBase_d9fa1<false>,
            Self::Asm(this),
            condition.condition().base,
            condition.hint(),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_GotoIfNot_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_a1f42(
        this: *mut Self,
        condition: ConditionWithHint,
        label: *mut turboshaft_Label_6dde7<FloatWithBits<64>>,
        values: *const __Cr_tuple_39ed7<ConstOrV_Float64_f64>,
    ) {
        let resolved_values = ResolveAll_be5b(Self::Asm(this), values);
        LabelBase_0_Float64::GotoIfNot_Assembler_e670_ref(
            label as *mut LabelBase_0_Float64,
            Self::Asm(this),
            condition.condition().base,
            condition.hint(),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_ccf7f(
        this: *mut Self,
        condition: ConditionWithHint,
        label: *mut turboshaft_Label_6dde7<WordWithBits<32>>,
        values: *const __Cr_tuple_39ed7<ConstOrV_Word32_u32>,
    ) {
        let resolved_values = ResolveAll_cd98(Self::Asm(this), values);
        LabelBase_0_Word32::GotoIfNot_Assembler_e670_ref(
            label as *mut LabelBase_0_Word32,
            Self::Asm(this),
            condition.condition().base,
            condition.hint(),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(
        this: *mut Self,
        condition: ConditionWithHint,
        state: *mut AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b11c>>,
    ) -> bool {
        let then_block = Assembler_e670::NewBlock(Self::Asm(this));
        (*state).else_block = Assembler_e670::NewBlock(Self::Asm(this));
        (*state).end_block = Assembler_e670::NewBlock(Self::Asm(this));
        Self::turboshaft_Branch_ConditionWithHint_Block_ptr_Block_ptr_45eac(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            condition,
            then_block,
            (*state).else_block,
        );
        Assembler_e670::Bind(Self::Asm(this), then_block, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_fe813(
        this: *mut Self,
        condition: ConditionWithHint,
        state: *mut AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b11c>>,
    ) -> bool {
        let then_block = Assembler_e670::NewBlock(Self::Asm(this));
        (*state).else_block = Assembler_e670::NewBlock(Self::Asm(this));
        (*state).end_block = Assembler_e670::NewBlock(Self::Asm(this));
        Self::turboshaft_Branch_ConditionWithHint_Block_ptr_Block_ptr_45eac(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            condition,
            (*state).else_block,
            then_block,
        );
        Assembler_e670::Bind(Self::Asm(this), then_block, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_796cc(
        this: *mut Self,
        state: *mut AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b11c>>,
    ) -> bool {
        let else_block = (*state).else_block;
        (*state).else_block = std::ptr::null_mut::<Block>();
        Assembler_e670::Bind(Self::Asm(this), else_block, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(
        this: *mut Self,
        state: *mut AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b11c>>,
    ) {
        if Assembler_e670::current_block(Self::Asm(this)).is_null() {
            return;
        }
        Self::turboshaft_Goto_Block_ptr_e4b3f(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            (*state).end_block,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(
        this: *mut Self,
        state: *mut AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b11c>>,
    ) {
        if !(*state).else_block.is_null() {
            if Assembler_e670::Bind(Self::Asm(this), (*state).else_block, SourceLocation::CurrentIfDebug()) {
                Self::turboshaft_Goto_Block_ptr_e4b3f(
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
        args: V<WordWithBits<64>>,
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
        args: V<WordWithBits<32>>,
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
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: base_Vector_d161b<OpIndex>,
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
    pub unsafe fn turboshaft_ReduceIfReachableCatchBlockBegin_5897_cb7fc(this: *mut Self) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        EmitProjectionReducer_5904::turboshaft_ReduceCatchBlockBegin_9d245(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableChange_V_Float64_Kind_73f6(
        this: *mut Self,
        args: V<FloatWithBits<64>>,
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
    pub unsafe fn turboshaft_ReduceIfReachableComment_const_i8_ptr_i8_ptr_5897_2096a(
        this: *mut Self,
        args: *const i8,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::turboshaft_ReduceComment_const_i8_ptr_i8_ptr_147_b1387(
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
    pub unsafe fn turboshaft_ReduceIfReachableConstant_Kind_usize_Kind_usize_5897_a8661(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: usize,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::turboshaft_ReduceConstant_Kind_usize_Kind_usize_147_aa12d(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn turboshaft_ReduceIfReachableConstant_Kind_ExternalReference_Kind_ExternalReference_5897_d046e(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ExternalReference,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::turboshaft_ReduceConstant_Kind_ExternalReference_Kind_ExternalReference_147_49464(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn turboshaft_ReduceIfReachableConstant_Kind_Float32_Kind_Float32_5897_1d38f(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Float32,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::turboshaft_ReduceConstant_Kind_Float32_Kind_Float32_147_f6844(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn turboshaft_ReduceIfReachableConstant_Kind_Float64_Kind_Float64_5897_17c34(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Float64,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::turboshaft_ReduceConstant_Kind_Float64_Kind_Float64_147_0464f(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn turboshaft_ReduceIfReachableConstant_Kind_Tagged_Smi_Kind_Tagged_Smi_5897_34f8b(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Tagged_Smi,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::turboshaft_ReduceConstant_Kind_Tagged_Smi_Kind_Tagged_Smi_147_22127(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn turboshaft_ReduceIfReachableConstant_Kind_Storage_Kind_Storage_5897_d0f62(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ConstantOp_Storage,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_3fde1(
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
        MachineLoweringReducer::<VariableReducer<EmitProjectionReducer_5904>>::turboshaft_ReduceConvertUntaggedToJSPrimitive_V_Untagged_JSPrimitiveKind_RegisterRepresentati_85301((Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626)) as *mut MachineLoweringReducer<VariableReducer<EmitProjectionReducer_5904>>, args, args_2, args_3, args_4, args_5).base
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableFloatIs_V_Float_2b0a(
        this: *mut Self,
        args: V<Float>,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        MachineLoweringReducer::<VariableReducer<EmitProjectionReducer_5904>>::turboshaft_ReduceFloatIs_V_Float_NumericKind_FloatRepresentation_e422b((Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626)) as *mut MachineLoweringReducer<VariableReducer<EmitProjectionReducer_5904>>, args, args_2, args_3).base
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableFloatUnary_V_Float64_Kind_d709(
        this: *mut Self,
        args: V<FloatWithBits<64>>,
        args_2: FloatUnaryOp_Kind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        MachineLoweringReducer::<VariableReducer<EmitProjectionReducer_5904>>::turboshaft_ReduceFloatUnary_V_Float_Kind_FloatRepresentation_0d392((Self::Asm(this) as *mut u8).add(offset_of!(Assembler_e670, base_NumberBuiltinsReducer_5626)) as *mut MachineLoweringReducer<VariableReducer<EmitProjectionReducer_5904>>, V::<Float>::new_T::<FloatWithBits<64>>(args), args_2, args_3).base
    }

    #[inline(always)]
    pub unsafe fn turboshaft_ReduceIfReachableFrameConstant_Kind_Kind_5897_f6fe2(
        this: *mut Self,
        args: FrameConstantOp_Kind,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::turboshaft_ReduceFrameConstant_Kind_Kind_147_a713c(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableFrameState_d130(
        this: *mut Self,
        args: base_Vector_d161b<OpIndex>,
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
    pub unsafe fn turboshaft_ReduceIfReachableGoto_Block_ptr_bool_Block_ptr_bool_5897_1d0df(
        this: *mut Self,
        args: *mut Block,
        args_2: bool,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        VariableReducer::<EmitProjectionReducer_5904>::turboshaft_ReduceGoto_Block_ptr_bool_3e1c5(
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
    pub unsafe fn turboshaft_ReduceIfReachableLoadExternalPointer_V_Word32_ExternalPointerTag_V_Word32_ExternalPointerTag_5897_d5b0f(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::turboshaft_ReduceLoadExternalPointer_V_Word32_ExternalPointerTag_V_Word32_ExternalPointerTag_147_c55f0(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base, args, args_2)
    }

    #[inline(always)]
    pub unsafe fn turboshaft_ReduceIfReachableLoadRootRegister_5897_894ec(this: *mut Self) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::turboshaft_ReduceLoadRootRegister_147_bef44(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
        )
    }

    #[inline(always)]
    pub unsafe fn turboshaft_ReduceIfReachableMakeTuple_Vector_const_V_Any_Vector_const_V_Any_5897_d7c1d(
        this: *mut Self,
        args: base_Vector_d161b<V<Any>>,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::turboshaft_ReduceMakeTuple_Vector_const_V_Any_Vector_const_V_Any_147_82af0(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
            args,
        )
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachableOverflowCheckedBinop_V_Word32_7a41(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<WordWithBits<32>>,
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
    pub unsafe fn turboshaft_ReduceIfReachablePendingLoopPhi_OpIndex_RegisterRepresentation_OpIndex_RegisterRepresentation_5897_ee2de(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::turboshaft_ReducePendingLoopPhi_OpIndex_RegisterRepresentation_OpIndex_RegisterRepresentation_147_0febf(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base, args, args_2)
    }

    #[inline(always)]
    pub unsafe fn ReduceIfReachablePhi_24b6(
        this: *mut Self,
        args: base_Vector_d161b<OpIndex>,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        RequiredOptimizationReducer::<EmitProjectionReducer_5904>::turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_431d8(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base, args, args_2)
    }

    #[inline(always)]
    pub unsafe fn turboshaft_ReduceIfReachableProjection_V_Any_u16_RegisterRepresentation_V_Any_u16_RegisterRepresentation_5897_c904d(
        this: *mut Self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        Assembler_e670::ReduceProjection(Self::Asm(this), args, args_2, args_3).base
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
        args_7: __Cr_optional_15d95<u8>,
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
        args: V<CallTarget>,
        args_2: base_Vector_d161b<OpIndex>,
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
    pub unsafe fn turboshaft_ReduceIfReachableUnreachable_5897_022b2(this: *mut Self) -> OpIndex {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_7556::turboshaft_ReduceUnreachable_147_7e2b2(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
        )
    }

    /// StoreArrayBufferElement and StoreNonArrayBufferElement should be called
    /// instead of StoreElement.
    #[inline]
    pub unsafe fn StoreElement_SeqTwoByteString(
        this: *mut Self,
        object: V<SeqTwoByteString>,
        access: *const ElementAccess,
        index: ConstOrV_Word64_usize,
        value: V<Any>,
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
            OptionalOpIndex::new_OpIndex(
                Self::turboshaft_resolve_ConstOrV_Word64_usize_ref_94cc0(this, &raw const index).base,
            ),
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

    /// BranchAndBind should be called from GotoIf/GotoIfNot. It will insert a
    /// Branch, bind {to_bind} (which should correspond to the implicit new block
    /// following the GotoIf/GotoIfNot) and return a ConditionalGotoStatus
    /// representing whether the destinations of the Branch are reachable or not.
    #[inline]
    pub unsafe fn turboshaft_BranchAndBind_V_Word32_Block_ptr_Block_ptr_BranchHint_Block_p_72f90(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
        to_bind: *mut Block,
    ) -> ConditionalGotoStatus {
        let other: *mut Block = if to_bind == if_true { if_false } else { if_true };
        let to_bind_last_pred = Block::LastPredecessor(to_bind);
        let other_last_pred = Block::LastPredecessor(other);
        Self::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_d61ac(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            condition,
            if_true,
            if_false,
            hint,
        );
        let to_bind_reachable = to_bind_last_pred != Block::LastPredecessor(to_bind);
        let other_reachable = other_last_pred != Block::LastPredecessor(other);
        let status = other_reachable as ConditionalGotoStatus | ((to_bind_reachable as ConditionalGotoStatus) << 1);
        Assembler_e670::Bind(Self::Asm(this), to_bind, SourceLocation::CurrentIfDebug());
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
    /// `current_block_` is nullptr after emitting a block terminator and before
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
    /// `Deoptimize`.
    ///
    /// The 1st case should produce an error (because a Bind was forgotten), but
    /// the 2nd and 3rd case should not.
    ///
    /// The way we achieve this is with the following `conceptually_in_a_block_`
    /// boolean:
    ///   - when Binding a block (successfully or not), we set
    ///   `conceptually_in_a_block_` to true.
    ///   - when exiting a block (= emitting a block terminator), we set
    ///   `conceptually_in_a_block_` to false.
    ///   - after the AssemblerOpInterface lowers a non-block-terminator which
    ///   makes the current_block_ become nullptr (= the last operation of its
    ///   lowering became a block terminator), we set `conceptually_in_a_block_` to
    ///   true (overriding the "false" that was set when emitting the block
    ///   terminator).
    ///
    /// Note that there is one category of errors that this doesn't prevent: if a
    /// lowering of a non-block terminator creates new control flow and forgets a
    /// final Bind, we'll set `conceptually_in_a_block_` to true and assume that
    /// this lowering unconditionally exits the control flow. However, it's hard to
    /// distinguish between lowerings that voluntarily end with block terminators,
    /// and those who forgot a Bind.
    pub conceptually_in_a_block_: bool,
    /// TODO(dmercadier,tebbi): remove {current_operation_origin_} and pass instead
    /// additional parameters to ReduceXXX methods.
    pub current_operation_origin_: V_AnyOrNone,
    pub effect_handlers_for_next_call_: base_Vector_02473<EffectHandler>,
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
        (*this).effect_handlers_for_next_call_ = base_Vector_02473::<EffectHandler>::new();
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

    // This condition is true for any compiler except GCC.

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
            GraphEmitter_b11c::turboshaft_Emit_GotoOp_Block_ptr_bool_Block_ptr_bool_1208_5dc07(
                (this as *mut u8).add(offset_of!(Self, base_NumberBuiltinsReducer_5626)) as *mut GraphEmitter_b11c,
                block,
                /* is_backedge */ false,
            );
        }
        if !Graph::Add(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block_ = block;
        VariableReducer::<EmitProjectionReducer_5904>::turboshaft_Bind_Block_ptr_096ad(
            &raw mut (*this).base_NumberBuiltinsReducer_5626 as *mut VariableReducer<EmitProjectionReducer_5904>,
            block,
        );
        true
    }

    /// TODO(nicohartmann@): Remove this.
    #[inline(always)]
    pub unsafe fn BindReachable(this: *mut Self, block: *mut Block) {
        Self::Bind(this, block, SourceLocation::CurrentIfDebug());
    }

    /// Every loop should be finalized once, after it is certain that no backedge
    /// can be added anymore.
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
    pub unsafe fn effect_handlers_for_next_call(this: *const Self) -> base_Vector_02473<EffectHandler> {
        (*this).effect_handlers_for_next_call_
    }

    /// ReduceProjection eliminates projections to tuples and returns the
    /// corresponding tuple input instead. We do this at the top of the stack to
    /// avoid passing this Projection around needlessly. This is in particular
    /// important to ValueNumberingReducer, which assumes that it's at the bottom
    /// of the stack, and that the BaseReducer will actually emit an Operation. If
    /// we put this projection-to-tuple-simplification in the BaseReducer, then
    /// this assumption of the ValueNumberingReducer will break.
    #[inline]
    pub unsafe fn ReduceProjection(this: *mut Self, tuple: V<Any>, index: u16, rep: RegisterRepresentation) -> V<Any> {
        let tuple_op = (*AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::matcher(&raw const (*NumberBuiltinsReducer_5626::Asm(&raw mut (*this).base_NumberBuiltinsReducer_5626)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base)).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<MakeTupleOp, { OperationT::<MakeTupleOp>::turboshaft_opcode_59994 }>(V_AnyOrNone::new_T::<Any>(tuple));
        if !tuple_op.is_null() {
            return OperationT::<MakeTupleOp>::turboshaft_input_usize_const_9de28(
                tuple_op as *const OperationT<MakeTupleOp>,
                index as usize,
            );
        }
        V::<Any>::new_OpIndex(UniformReducerAdapter_7556::turboshaft_ReduceProjection_V_Any_u16_RegisterRepresentation_V_Any_u16_RegisterRepresentation_147_cf88e(&raw mut (*this).base_NumberBuiltinsReducer_5626 as *mut UniformReducerAdapter_7556, tuple, index, rep))
    }

    /// Adds {source} to the predecessors of {destination}.
    #[inline]
    pub unsafe fn AddPredecessor(this: *mut Self, source: *mut Block, destination: *mut Block, branch: bool) {
        if Block::LastPredecessor(destination).is_null() {
            // {destination} has currently no predecessors.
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
            // {destination} used to be a BranchTarget, but branch targets can only
            // have one predecessor. We'll thus split its (single) incoming edge, and
            // change its type to kMerge.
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
        let old_predecessor_goto = Operation::Cast::<GotoOp>(Block::turboshaft_LastOperation_Graph_ref_const_70277(
            old_predecessor,
            Self::output_graph(this),
        ));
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
        let new_predecessor_goto = Operation::Cast::<GotoOp>(Block::turboshaft_LastOperation_Graph_ref_const_70277(
            new_predecessor,
            Self::output_graph(this),
        ));
        (*new_predecessor_goto).destination = single_predecessor;
        Block::AddPredecessor(single_predecessor, new_predecessor);
    }

    /// Insert a new Block between {source} and {destination}, in order to maintain
    /// the split-edge form.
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
        let op =
            Graph::Get(Self::output_graph(this), Graph::PreviousIndex(Self::output_graph(this), Block::end(source)));
        match (*op).opcode {
            opcode::kBranch => {
                let branch = Operation::Cast::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            opcode::kCheckException => {
                let catch_exception_op = Operation::Cast::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::BindReachable(this, intermediate_block);
                    Block::SetOrigin(intermediate_block, Block::OriginForBlockEnd(source));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_CatchBlockBegin_5db25(
                        &raw mut (*this).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Goto_Block_ptr_e4b3f(
                        &raw mut (*this).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                        destination,
                    );
                    return;
                } else {
                    let handler = __Cr_find_if_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_12fd3(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        turboshaft_Assembler_SplitEdge_Lambda_6311_2f01b { destination },
                    );
                    (*handler).block = intermediate_block;
                    Self::BindReachable(this, intermediate_block);
                    Block::SetOrigin(intermediate_block, Block::OriginForBlockEnd(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_CatchBlockBegin_5db25(
                        &raw mut (*this).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Goto_Block_ptr_e4b3f(
                        &raw mut (*this).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                        destination,
                    );
                    return;
                }
            }
            opcode::kSwitch => {
                let switch_op = Operation::Cast::<SwitchOp>(op);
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
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Goto_Block_ptr_e4b3f(
            &raw mut (*this).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            destination,
        );
    }
}

impl rt::Destroy for CatchScopeImpl<Assembler_e670> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CatchScopeImpl<Assembler_e670>) {
        CatchScopeImpl::<Assembler_e670>::turboshaft_dtor_f9e6b(this)
    }
}

impl CatchScopeImpl<Assembler_e670> {
    #[inline]
    pub unsafe fn new_Assembler_e670_ref(assembler: *mut Assembler_e670, catch_block: *mut Block) -> Self {
        let this = Self { assembler_: assembler, previous_catch_block_: (*assembler).current_catch_block_ };
        (*this.assembler_).current_catch_block_ = catch_block;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_f9e6b(this: *mut Self) {
        (*(*this).assembler_).current_catch_block_ = (*this).previous_catch_block_;
    }
}
