// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use crate::include::v8_fast_api_calls::CFunctionInfo;
use crate::lib::__utility::pair::pair_i32_i32;
use crate::src::ast::scopes::Scope;
use crate::src::base::hashing::{
    Hasher, hash_value, hash_value_bool, hash_value_f64, hash_value_i32, hash_value_isize, hash_value_u16,
    hash_value_u32, hash_value_u8,
};
use crate::src::base::strong_alias::{
    LazyDeoptOnThrow, SharedFlag, hash_value_LazyDeoptOnThrowTag_bool, hash_value_SharedFlagTag_bool,
};
use crate::src::base::vector::{Vector_const_ValueType, Vector_const_u8};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, hash_value_MachineRepresentation};
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::{
    BranchHint, ConvertReceiverMode, CreateArgumentsType, ExternalArrayType, LanguageMode, MaybeAssignedFlag,
    SilenceNanMode, TypedArrayAccessMode, hash_value_ConvertReceiverMode, hash_value_CreateArgumentsType,
};
use crate::src::compiler::common_operator::{
    AssertParameters, BranchParameters, BranchSemantics, DeoptimizeParameters, ExitMachineGraphParameters,
    IfValueParameters, LoadTrustedPointerParameters, ObjectStateInfo, ParameterInfo, RegionObservability,
    RelocatablePtrConstantInfo, RelocatablePtrConstantInfo_Type, SLVerifierHintParameters, SelectParameters,
    SparseInputMask, TrapId, TypedObjectStateInfo, TypedStateValueInfo, hash_value_AssertParameters_ref,
    hash_value_BranchParameters_ref, hash_value_DeoptimizeParameters, hash_value_ExitMachineGraphParameters_ref,
    hash_value_IfValueParameters_ref, hash_value_LoadTrustedPointerParameters_ref, hash_value_ObjectStateInfo_ref,
    hash_value_ParameterInfo_ref, hash_value_RegionObservability, hash_value_RelocatablePtrConstantInfo_ref,
    hash_value_SLVerifierHintParameters_ref, hash_value_SelectParameters_ref, hash_value_SparseInputMask_ref,
    hash_value_TypedObjectStateInfo_ref, hash_value_TypedStateValueInfo_ref,
};
use crate::src::compiler::compilation_dependencies::CompilationDependencyKind;
use crate::src::compiler::escape_analysis::Variable;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{FrameStateInfo, OutputFrameStateCombine, hash_value_OutputFrameStateCombine_ref};
use crate::src::compiler::globals::{
    BaseTaggedness, CheckForMinusZeroMode, MemoryAccessKind, StackCheckKind, hash_value_CheckForMinusZeroMode,
};
use crate::src::compiler::heap_refs::{
    AccessMode, HeapObjectRef, InternalizedStringRef, JSTypedArrayRef, MapRef, NameRef, ObjectRef, OptionalMapRef,
    ScopeInfoRef, SharedFunctionInfoRef, WeakHomomorphicFixedArrayRef,
};
use crate::src::compiler::js_operator::{
    CallForwardVarargsParameters, CallFrequency, CallParameters, CallRuntimeParameters, CloneObjectParameters,
    ConstructForwardVarargsParameters, ConstructParameters, ContextAccess, CreateArrayIteratorParameters,
    CreateArrayParameters, CreateBoundFunctionParameters, CreateCollectionIteratorParameters,
    CreateFunctionContextParameters, CreateGeneratorObjectParameters, CreateLiteralParameters,
    DefineNamedOwnPropertyParameters, EmbeddedHintParameter, FeedbackParameter, ForInMode, ForInParameters,
    ForOfNextParameters, GetIteratorParameters, GetTemplateObjectParameters, JSWasmCallParameters,
    LoadGlobalParameters, NamedAccess, PropertyAccess, SetPrototypePropertiesParameters, StoreGlobalParameters,
    ToObjectMode, hash_value_CallForwardVarargsParameters_ref, hash_value_CallFrequency_ref,
    hash_value_CallParameters_ref, hash_value_CallRuntimeParameters_ref, hash_value_CloneObjectParameters_ref,
    hash_value_ConstructForwardVarargsParameters_ref, hash_value_ConstructParameters_ref, hash_value_ContextAccess_ref,
    hash_value_CreateArrayIteratorParameters_ref, hash_value_CreateArrayParameters_ref,
    hash_value_CreateBoundFunctionParameters_ref, hash_value_CreateCollectionIteratorParameters_ref,
    hash_value_CreateFunctionContextParameters_ref, hash_value_CreateGeneratorObjectParameters_ref,
    hash_value_CreateLiteralParameters_ref, hash_value_DefineNamedOwnPropertyParameters_ref,
    hash_value_EmbeddedHintParameter_ref, hash_value_FeedbackParameter_ref, hash_value_ForInMode_ref,
    hash_value_ForInParameters_ref, hash_value_ForOfNextParameters_ref, hash_value_GetIteratorParameters_ref,
    hash_value_GetTemplateObjectParameters_ref, hash_value_JSWasmCallParameters_ref,
    hash_value_LoadGlobalParameters_ref, hash_value_NamedAccess_ref, hash_value_PropertyAccess_ref,
    hash_value_SetPrototypePropertiesParameters_ref, hash_value_StoreGlobalParameters_ref, hash_value_ToObjectMode,
};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{
    AtomicLoadParameters, AtomicOpParameters, AtomicStoreParameters, LoadLaneParameters, LoadTransformParameters,
    LoadTransformation, S128ImmediateParameter, ShiftKind, StackSlotRepresentation, StoreLaneParameters,
    StorePairRepresentation, StoreRepresentation, TruncateKind, hash_value_16, hash_value_AtomicLoadParameters,
    hash_value_AtomicOpParameters, hash_value_AtomicStoreParameters, hash_value_LoadLaneParameters,
    hash_value_LoadTransformParameters, hash_value_LoadTransformation, hash_value_MemoryAccessKind,
    hash_value_StackSlotRepresentation, hash_value_StoreLaneParameters, hash_value_StoreRepresentation,
    hash_value_TruncateKind,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcode_Value;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{
    AllocateParameters, AssertNotNullParameters, BigIntOperationHint, BigIntOperationParameters, CheckBoundsParameters,
    CheckFloat64HoleMode, CheckFloat64HoleParameters, CheckHomomorphicParameters, CheckIfParameters,
    CheckMapsParameters, CheckMinusZeroParameters, CheckParameters, CheckTaggedInputMode, CheckTaggedInputParameters,
    ConstFieldInfo, ElementAccess, ElementsTransition, ElementsTransitionWithMultipleSources, FieldAccess,
    GrowFastElementsMode, GrowFastElementsParameters, LoadDictionaryFieldParameters, NewArgumentsElementsParameters,
    NumberOperationHint, NumberOperationParameters, ObjectAccess, SpeculativeBigIntAsNParameters,
    TransitionAndStoreElementParameters, TransitionAndStoreNonNumberElementParameters,
    TransitionAndStoreNumberElementParameters, WasmElementInfo, WasmFieldInfo, hash_value_AllocateParameters,
    hash_value_AssertNotNullParameters_ref, hash_value_BigIntOperationHint, hash_value_BigIntOperationParameters_ref,
    hash_value_CheckBoundsParameters_ref, hash_value_CheckFloat64HoleMode, hash_value_CheckFloat64HoleParameters_ref,
    hash_value_CheckHomomorphicParameters_ref, hash_value_CheckIfParameters_ref, hash_value_CheckMapsParameters_ref,
    hash_value_CheckMinusZeroParameters_ref, hash_value_CheckParameters_ref, hash_value_CheckTaggedInputMode,
    hash_value_CheckTaggedInputParameters_ref, hash_value_ConstFieldInfo_ref, hash_value_ElementAccess_ref,
    hash_value_ElementsTransition, hash_value_ElementsTransitionWithMultipleSources,
    hash_value_FastApiCallParameters_ref, hash_value_FieldAccess_ref, hash_value_GrowFastElementsMode,
    hash_value_GrowFastElementsParameters_ref, hash_value_LoadDictionaryFieldParameters_ref,
    hash_value_NewArgumentsElementsParameters_ref, hash_value_NumberOperationHint,
    hash_value_NumberOperationParameters_ref, hash_value_ObjectAccess_ref,
    hash_value_SpeculativeBigIntAsNParameters_ref, hash_value_TransitionAndStoreElementParameters,
    hash_value_TransitionAndStoreNonNumberElementParameters, hash_value_TransitionAndStoreNumberElementParameters,
    hash_value_WasmElementInfo_ref, hash_value_WasmFieldInfo_ref,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{OpIndex, V_Word32};
use crate::src::compiler::turboshaft::operations::{
    FastApiCallParameters, LoadOp, LoadOp_Kind, OpEffects, Operation, Simd128ReplaceLaneOp, TSCallDescriptor,
    hash_value_OpEffects,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
    hash_value_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmMemoryAddress;
use crate::src::compiler::use_info::{
    IdentifyZeros, Truncation, Truncation_TruncationKind, TypeCheckKind, UseInfo, hash_value_Truncation_ref,
};
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, SubtypeCheckExactness, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::flags::{
    CheckBoundsFlags, CheckMapsFlags, base_Flags_Flag_u32_e813d, hash_value_CheckBoundsFlags, hash_value_Flags_Flag_u32,
};
use crate::src::copies::base::iterator::iterator_range_const_bool_ptr;
use crate::src::copies::include::v8_internal::{ExternalPointerTagRange, TrustedPointerTagRange};
use crate::src::copies::lib::__iterator::access::{
    begin_Vector_const_ValueType, begin_Vector_const_u8, begin_iterator_range_const_bool_ptr,
    end_Vector_const_ValueType, end_Vector_const_u8, end_iterator_range_const_bool_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_u8_ptr, __wrap_iter_u8_ptr, op_eq___wrap_iter_const_u8_ptr_ref, op_eq___wrap_iter_u8_ptr_ref,
};
use crate::src::copies::lib::__utility::integer_sequence::integer_sequence_usize_0_1;
use crate::src::copies::lib::__utility::pair::{pair_Node_ptr_usize, pair_bce9, pair_i32_i8, pair_isize_i8};
use crate::src::copies::lib::tuple::{get_0_ValueNode_ptr_i32_1094, get_1_ValueNode_ptr_i32_1094, tuple_ValueNode_ptr_i32};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::interpreter::bytecode_flags_and_tokens::TestTypeOfFlags_LiteralFlag;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::{
    AssertCondition, BuiltinStringPrototypeCharCodeOrCodePointAt_Mode, CheckType, Float64Ieee754Binary_Ieee754Function,
    Float64Ieee754Unary_Ieee754Function, Float64Round_Kind, InlinedAllocation, IsArrayLength, LoadType, NodeBase,
    NumberConversionMode, Opcode, StringEqualInputMode, ValueNode,
};
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::contexts::ContextCell_State;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::objects::Object_Conversion;
use crate::src::objects::property_details::{PropertyConstness, Representation_Kind};
use crate::src::objects::scope_info::ScopeInfo_Flags;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot, hash_value_BytecodeOffset};
use crate::src::wasm::canonical_types::{TypeCanonicalizer_CanonicalGroup, TypeCanonicalizer_CanonicalSingletonGroup};
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::WasmGlobal;
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef;
use crate::src::zone::zone_containers::ZoneVector_MachineType;

impl Hasher {
    // Hash a value {t} and combine its hash into this hasher's hash.
    #[inline]
    pub unsafe fn Add_bool(this: *mut Self, t: bool) -> *mut Self {
        Self::AddHash(this, hash_bool { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn base_Add_i8_i8_ref_128_09522(this: *mut Self, t: i8) -> *mut Self {
        Self::AddHash(this, base_hash_i8_6b831 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_const_i8_ptr(this: *mut Self, t: *const i8) -> *mut Self {
        Self::AddHash(this, hash_const_i8_ptr { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_const_CFunctionInfo_ptr(this: *mut Self, t: *const CFunctionInfo) -> *mut Self {
        Self::AddHash(this, hash_const_CFunctionInfo_ptr { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_const_ZoneVector_MachineType_ptr(this: *mut Self, t: *const ZoneVector_MachineType) -> *mut Self {
        Self::AddHash(this, hash_const_ZoneVector_MachineType_ptr { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_const_Operator_ptr(this: *mut Self, t: *const Operator) -> *mut Self {
        Self::AddHash(this, hash_const_Operator_ptr { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_const_ArrayType_ptr(this: *mut Self, t: *const ArrayType) -> *mut Self {
        Self::AddHash(this, hash_const_ArrayType_ptr { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_const_StructType_ptr(this: *mut Self, t: *const StructType) -> *mut Self {
        Self::AddHash(this, hash_const_StructType_ptr { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_f64(this: *mut Self, t: f64) -> *mut Self { Self::AddHash(this, hash_f64 { _empty: 0 }.call(t)) }

    #[inline]
    pub unsafe fn Add_i32(this: *mut Self, t: i32) -> *mut Self { Self::AddHash(this, hash_i32 { _empty: 0 }.call(t)) }

    #[inline]
    pub unsafe fn Add_isize(this: *mut Self, t: isize) -> *mut Self {
        Self::AddHash(this, hash_isize { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn base_Add_i8_i8_ref_128_c38f9(this: *mut Self, t: i8) -> *mut Self {
        Self::AddHash(this, base_hash_i8_77ba9 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_u8(this: *mut Self, t: u8) -> *mut Self { Self::AddHash(this, hash_u8 { _empty: 0 }.call(t)) }

    #[inline]
    pub unsafe fn Add_u32(this: *mut Self, t: u32) -> *mut Self { Self::AddHash(this, hash_u32 { _empty: 0 }.call(t)) }

    #[inline]
    pub unsafe fn Add_usize_ptr(this: *mut Self, t: *mut usize) -> *mut Self {
        Self::AddHash(this, hash_usize_ptr { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_u16(this: *mut Self, t: u16) -> *mut Self { Self::AddHash(this, hash_u16 { _empty: 0 }.call(t)) }

    #[inline]
    pub unsafe fn Add_CheckBoundsFlags(this: *mut Self, t: CheckBoundsFlags) -> *mut Self {
        Self::AddHash(this, hash_CheckBoundsFlags { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_CheckMapsFlags(this: *mut Self, t: CheckMapsFlags) -> *mut Self {
        Self::AddHash(this, hash_CheckMapsFlags { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_AtomicMemoryOrder(this: *mut Self, t: AtomicMemoryOrder) -> *mut Self {
        Self::AddHash(this, hash_AtomicMemoryOrder { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_BranchHint(this: *mut Self, t: BranchHint) -> *mut Self {
        Self::AddHash(this, hash_BranchHint { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_BytecodeOffset(this: *mut Self, t: BytecodeOffset) -> *mut Self {
        Self::AddHash(this, hash_BytecodeOffset { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_State(this: *mut Self, t: ContextCell_State) -> *mut Self {
        Self::AddHash(this, hash_State { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_CreateArgumentsType(this: *mut Self, t: CreateArgumentsType) -> *mut Self {
        Self::AddHash(this, hash_CreateArgumentsType { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_DeoptimizeReason(this: *mut Self, t: DeoptimizeReason) -> *mut Self {
        Self::AddHash(this, hash_DeoptimizeReason { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_FeedbackSlot(this: *mut Self, t: FeedbackSlot) -> *mut Self {
        Self::AddHash(this, hash_FeedbackSlot { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_LanguageMode(this: *mut Self, t: LanguageMode) -> *mut Self {
        Self::AddHash(this, hash_LanguageMode { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_MachineRepresentation(this: *mut Self, t: MachineRepresentation) -> *mut Self {
        Self::AddHash(this, hash_MachineRepresentation { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_MachineType(this: *mut Self, t: MachineType) -> *mut Self {
        Self::AddHash(this, hash_MachineType { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_Kind(this: *mut Self, t: Representation_Kind) -> *mut Self {
        Self::AddHash(this, base_hash_Kind_2efb4 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_FunctionId(this: *mut Self, t: Runtime_FunctionId) -> *mut Self {
        Self::AddHash(this, hash_FunctionId { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_Flags(this: *mut Self, t: ScopeInfo_Flags) -> *mut Self {
        Self::AddHash(this, hash_Flags { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_TrustedPointerTagRange(this: *mut Self, t: TrustedPointerTagRange) -> *mut Self {
        Self::AddHash(this, hash_TrustedPointerTagRange { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_ZoneCompactSet_MapRef(this: *mut Self, t: ZoneCompactSet_MapRef) -> *mut Self {
        Self::AddHash(this, hash_ZoneCompactSet_MapRef { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_CompilationDependencyKind(this: *mut Self, t: CompilationDependencyKind) -> *mut Self {
        Self::AddHash(this, hash_CompilationDependencyKind { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_AccessMode(this: *mut Self, t: AccessMode) -> *mut Self {
        Self::AddHash(this, hash_AccessMode { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_BaseTaggedness(this: *mut Self, t: BaseTaggedness) -> *mut Self {
        Self::AddHash(this, hash_BaseTaggedness { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_BigIntOperationHint(this: *mut Self, t: BigIntOperationHint) -> *mut Self {
        Self::AddHash(this, hash_BigIntOperationHint { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_BranchSemantics(this: *mut Self, t: BranchSemantics) -> *mut Self {
        Self::AddHash(this, hash_BranchSemantics { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_CallDescriptor_ptr(this: *mut Self, t: *mut CallDescriptor) -> *mut Self {
        Self::AddHash(this, hash_CallDescriptor_ptr { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_CallFrequency(this: *mut Self, t: *const CallFrequency) -> *mut Self {
        Self::AddHash(this, hash_CallFrequency { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_CheckFloat64HoleMode(this: *mut Self, t: CheckFloat64HoleMode) -> *mut Self {
        Self::AddHash(this, hash_CheckFloat64HoleMode { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_CheckForMinusZeroMode(this: *mut Self, t: CheckForMinusZeroMode) -> *mut Self {
        Self::AddHash(this, hash_CheckForMinusZeroMode { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_CheckForNull(this: *mut Self, t: CheckForNull) -> *mut Self {
        Self::AddHash(this, hash_CheckForNull { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_CheckTaggedInputMode(this: *mut Self, t: CheckTaggedInputMode) -> *mut Self {
        Self::AddHash(this, hash_CheckTaggedInputMode { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_ConstFieldInfo(this: *mut Self, t: *const ConstFieldInfo) -> *mut Self {
        Self::AddHash(this, hash_ConstFieldInfo { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_FeedbackSource(this: *mut Self, t: *const FeedbackSource) -> *mut Self {
        Self::AddHash(this, hash_FeedbackSource { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_ForInMode(this: *mut Self, t: *const ForInMode) -> *mut Self {
        Self::AddHash(this, hash_ForInMode { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_GrowFastElementsMode(this: *mut Self, t: GrowFastElementsMode) -> *mut Self {
        Self::AddHash(this, hash_GrowFastElementsMode { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_IdentifyZeros(this: *mut Self, t: IdentifyZeros) -> *mut Self {
        Self::AddHash(this, hash_IdentifyZeros { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_Value(this: *mut Self, t: IrOpcode_Value) -> *mut Self {
        Self::AddHash(this, hash_Value { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_LoadTransformation(this: *mut Self, t: LoadTransformation) -> *mut Self {
        Self::AddHash(this, hash_LoadTransformation { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_MapRef(this: *mut Self, t: *const MapRef) -> *mut Self {
        Self::AddHash(this, hash_MapRef { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_MemoryAccessKind(this: *mut Self, t: MemoryAccessKind) -> *mut Self {
        Self::AddHash(this, hash_MemoryAccessKind { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_NameRef(this: *mut Self, t: *const NameRef) -> *mut Self {
        Self::AddHash(this, hash_NameRef { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_Node_ptr(this: *mut Self, t: *mut Node) -> *mut Self {
        Self::AddHash(this, hash_Node_ptr { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_NumberOperationHint(this: *mut Self, t: NumberOperationHint) -> *mut Self {
        Self::AddHash(this, hash_NumberOperationHint { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_OutputFrameStateCombine(this: *mut Self, t: *const OutputFrameStateCombine) -> *mut Self {
        Self::AddHash(this, hash_OutputFrameStateCombine { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn base_Add_Type_Type_ref_128_50d88(this: *mut Self, t: RelocatablePtrConstantInfo_Type) -> *mut Self {
        Self::AddHash(this, base_hash_Type_05f09 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_SparseInputMask(this: *mut Self, t: *const SparseInputMask) -> *mut Self {
        Self::AddHash(this, hash_SparseInputMask { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_StoreRepresentation(this: *mut Self, t: StoreRepresentation) -> *mut Self {
        Self::AddHash(this, hash_StoreRepresentation { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_SubtypeCheckExactness(this: *mut Self, t: SubtypeCheckExactness) -> *mut Self {
        Self::AddHash(this, hash_SubtypeCheckExactness { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_TrapId(this: *mut Self, t: TrapId) -> *mut Self {
        Self::AddHash(this, hash_TrapId { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_TruncationKind(this: *mut Self, t: Truncation_TruncationKind) -> *mut Self {
        Self::AddHash(this, hash_TruncationKind { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_Truncation(this: *mut Self, t: Truncation) -> *mut Self {
        Self::AddHash(this, hash_Truncation { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn base_Add_Type_Type_ref_128_d9612(this: *mut Self, t: Type) -> *mut Self {
        Self::AddHash(this, base_hash_Type_1e161 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_TypeCheckKind(this: *mut Self, t: TypeCheckKind) -> *mut Self {
        Self::AddHash(this, hash_TypeCheckKind { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_WeakHomomorphicFixedArrayRef(
        this: *mut Self,
        t: *const WeakHomomorphicFixedArrayRef,
    ) -> *mut Self {
        Self::AddHash(this, hash_WeakHomomorphicFixedArrayRef { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_WriteBarrierKind(this: *mut Self, t: WriteBarrierKind) -> *mut Self {
        Self::AddHash(this, hash_WriteBarrierKind { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_ValueNode_ptr(this: *mut Self, t: *mut ValueNode) -> *mut Self {
        Self::AddHash(this, hash_ValueNode_ptr { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_CanonicalTypeIndex(this: *mut Self, t: CanonicalTypeIndex) -> *mut Self {
        Self::AddHash(this, hash_CanonicalTypeIndex { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_CanonicalValueType(this: *mut Self, t: CanonicalValueType) -> *mut Self {
        Self::AddHash(this, hash_CanonicalValueType { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_NativeModule_ptr(this: *mut Self, t: *mut NativeModule) -> *mut Self {
        Self::AddHash(this, hash_NativeModule_ptr { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_ValueType(this: *mut Self, t: ValueType) -> *mut Self {
        Self::AddHash(this, hash_ValueType { _empty: 0 }.call(t))
    }

    // Hash a range of values and combine the hashes into this hasher's hash.
    #[inline]
    pub unsafe fn AddRange_const_bool_ptr(this: *mut Self, mut first: *const bool, last: *const bool) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::Add_bool(this, *first);
            first = first.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange_const_i8_ptr(this: *mut Self, mut first: *const i8, last: *const i8) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::base_Add_i8_i8_ref_128_09522(this, *first);
            first = first.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange_const_u8_ptr(this: *mut Self, mut first: *const u8, last: *const u8) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::Add_u8(this, *first);
            first = first.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange_const_ValueType_ptr(
        this: *mut Self,
        mut first: *const ValueType,
        last: *const ValueType,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::Add_ValueType(this, *first);
            first = first.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_u8_ptr(
        this: *mut Self,
        mut first: __wrap_iter_const_u8_ptr,
        last: __wrap_iter_const_u8_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_const_u8_ptr_ref(first, last) {
            Self::Add_u8(this, *first.op_deref());
            __wrap_iter_const_u8_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_u8_ptr(
        this: *mut Self,
        mut first: __wrap_iter_u8_ptr,
        last: __wrap_iter_u8_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_u8_ptr_ref(first, last) {
            Self::Add_u8(this, *first.op_deref());
            __wrap_iter_u8_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange_u8_ptr(this: *mut Self, mut first: *mut u8, last: *mut u8) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::Add_u8(this, *first);
            first = first.add(1);
        }
        this
    }

    // Hash a collection of values and combine the hashes into this hasher's hash.
    #[inline]
    pub unsafe fn AddRange_Vector_const_u8(this: *mut Self, collection: Vector_const_u8) -> *mut Self {
        Self::AddRange_const_u8_ptr(this, begin_Vector_const_u8(collection), end_Vector_const_u8(collection))
    }

    #[inline]
    pub unsafe fn AddRange_Vector_const_ValueType(this: *mut Self, collection: Vector_const_ValueType) -> *mut Self {
        Self::AddRange_const_ValueType_ptr(
            this,
            begin_Vector_const_ValueType(collection),
            end_Vector_const_ValueType(collection),
        )
    }

    #[inline]
    pub unsafe fn AddRange_iterator_range_const_bool_ptr(
        this: *mut Self,
        collection: iterator_range_const_bool_ptr,
    ) -> *mut Self {
        Self::AddRange_const_bool_ptr(
            this,
            begin_iterator_range_const_bool_ptr(collection),
            end_iterator_range_const_bool_ptr(collection),
        )
    }

    // Hash multiple values and combine their hashes.
    #[inline]
    pub unsafe fn Combine_bool_usize_ptr_usize(ts: bool, ts_2: *mut usize, ts_3: *const usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_bool(&raw mut hasher, ts);
        Self::Add_usize_ptr(&raw mut hasher, ts_2);
        Self::Add_usize(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_2e70(ts: *const ZoneVector_MachineType, ts_2: *const SparseInputMask) -> usize {
        let mut hasher = Self::new();
        Self::Add_const_ZoneVector_MachineType_ptr(&raw mut hasher, ts);
        Self::Add_SparseInputMask(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_const_Operator_ptr_usize(ts: *const Operator, ts_2: *const usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_const_Operator_ptr(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_const_ArrayType_ptr_bool(ts: *const ArrayType, ts_2: *const bool) -> usize {
        let mut hasher = Self::new();
        Self::Add_const_ArrayType_ptr(&raw mut hasher, ts);
        Self::Add_bool(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_i32_i8(ts: i32, ts_2: *const i8) -> usize {
        let mut hasher = Self::new();
        Self::Add_i32(&raw mut hasher, ts);
        Self::base_Add_i8_i8_ref_128_09522(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_i32_8ea3(
        ts: i32,
        ts_2: *const *const StructType,
        ts_3: *const bool,
        ts_4: *const CheckForNull,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_i32(&raw mut hasher, ts);
        Self::Add_const_StructType_ptr(&raw mut hasher, *ts_2);
        Self::Add_bool(&raw mut hasher, *ts_3);
        Self::Add_CheckForNull(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_i32_i32_i32(ts: i32, ts_2: *const i32, ts_3: *const i32) -> usize {
        let mut hasher = Self::new();
        Self::Add_i32(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, *ts_2);
        Self::Add_i32(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_i32_i32_BranchHint(ts: i32, ts_2: *const i32, ts_3: *const BranchHint) -> usize {
        let mut hasher = Self::new();
        Self::Add_i32(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, *ts_2);
        Self::Add_BranchHint(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_i32_i32(ts: i32, ts_2: *const i32) -> usize {
        let mut hasher = Self::new();
        Self::Add_i32(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_i32_usize(ts: i32, ts_2: *const usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_i32(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_i32_d008(
        ts: i32,
        ts_2: *const BytecodeOffset,
        ts_3: *const OutputFrameStateCombine,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_i32(&raw mut hasher, ts);
        Self::Add_BytecodeOffset(&raw mut hasher, *ts_2);
        Self::Add_OutputFrameStateCombine(&raw mut hasher, ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_i32_TrustedPointerTagRange(ts: i32, ts_2: *const TrustedPointerTagRange) -> usize {
        let mut hasher = Self::new();
        Self::Add_i32(&raw mut hasher, ts);
        Self::Add_TrustedPointerTagRange(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_isize_i8(ts: isize, ts_2: *const i8) -> usize {
        let mut hasher = Self::new();
        Self::Add_isize(&raw mut hasher, ts);
        Self::base_Add_i8_i8_ref_128_09522(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_isize_i8_Type(
        ts: isize,
        ts_2: *const i8,
        ts_3: *const RelocatablePtrConstantInfo_Type,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_isize(&raw mut hasher, ts);
        Self::base_Add_i8_i8_ref_128_c38f9(&raw mut hasher, *ts_2);
        Self::base_Add_Type_Type_ref_128_50d88(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_u8_MapRef_MapRef(ts: u8, ts_2: *const MapRef, ts_3: *const MapRef) -> usize {
        let mut hasher = Self::new();
        Self::Add_u8(&raw mut hasher, ts);
        Self::Add_MapRef(&raw mut hasher, ts_2);
        Self::Add_MapRef(&raw mut hasher, ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_u8_CanonicalTypeIndex_i32(ts: u8, ts_2: CanonicalTypeIndex, ts_3: i32) -> usize {
        let mut hasher = Self::new();
        Self::Add_u8(&raw mut hasher, ts);
        Self::Add_CanonicalTypeIndex(&raw mut hasher, ts_2);
        Self::Add_i32(&raw mut hasher, ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_u32_a431(ts: u32, ts_2: *const *const ZoneVector_MachineType) -> usize {
        let mut hasher = Self::new();
        Self::Add_u32(&raw mut hasher, ts);
        Self::Add_const_ZoneVector_MachineType_ptr(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_u32_i32(ts: u32, ts_2: *const i32) -> usize {
        let mut hasher = Self::new();
        Self::Add_u32(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_u32_u32_SubtypeCheckExactness(
        ts: u32,
        ts_2: *const u32,
        ts_3: *const SubtypeCheckExactness,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_u32(&raw mut hasher, ts);
        Self::Add_u32(&raw mut hasher, *ts_2);
        Self::Add_SubtypeCheckExactness(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_u32_u32(ts: u32, ts_2: *const u32) -> usize {
        let mut hasher = Self::new();
        Self::Add_u32(&raw mut hasher, ts);
        Self::Add_u32(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_u32_usize(ts: u32, ts_2: *const usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_u32(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_u32_CallFrequency_usize(ts: u32, ts_2: *const CallFrequency, ts_3: *const usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_u32(&raw mut hasher, ts);
        Self::Add_CallFrequency(&raw mut hasher, ts_2);
        Self::Add_usize(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_u32(ts: u32) -> usize {
        let mut hasher = Self::new();
        Self::Add_u32(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_ptr_i32_i32(ts: *mut usize, ts_2: *const i32, ts_3: *const i32) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize_ptr(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, *ts_2);
        Self::Add_i32(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_ptr_i32(ts: *mut usize, ts_2: *const i32) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize_ptr(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_ptr_usize_ptr_usize(
        ts: *mut usize,
        ts_2: *const *mut usize,
        ts_3: *const usize,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize_ptr(&raw mut hasher, ts);
        Self::Add_usize_ptr(&raw mut hasher, *ts_2);
        Self::Add_usize(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_ptr_usize_i32_i32(
        ts: *mut usize,
        ts_2: *const usize,
        ts_3: *const i32,
        ts_4: *const i32,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize_ptr(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        Self::Add_i32(&raw mut hasher, *ts_3);
        Self::Add_i32(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_ptr_LanguageMode_usize(
        ts: *mut usize,
        ts_2: *const LanguageMode,
        ts_3: *const usize,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize_ptr(&raw mut hasher, ts);
        Self::Add_LanguageMode(&raw mut hasher, *ts_2);
        Self::Add_usize(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_ptr_FeedbackSource(ts: *mut usize, ts_2: *const FeedbackSource) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize_ptr(&raw mut hasher, ts);
        Self::Add_FeedbackSource(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_ptr(ts: *mut usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize_ptr(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_bool(ts: usize, ts_2: *const bool) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_bool(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_const_CFunctionInfo_ptr(ts: usize, ts_2: *const *const CFunctionInfo) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_const_CFunctionInfo_ptr(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_i32_bool_usize(
        ts: usize,
        ts_2: *const i32,
        ts_3: *const bool,
        ts_4: *const usize,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, *ts_2);
        Self::Add_bool(&raw mut hasher, *ts_3);
        Self::Add_usize(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_i32_usize(ts: usize, ts_2: *const i32, ts_3: *const usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, *ts_2);
        Self::Add_usize(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_i32_Kind(ts: usize, ts_2: *const i32, ts_3: *const Representation_Kind) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, *ts_2);
        Self::Add_Kind(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_i32(ts: usize, ts_2: *const i32) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_u32_i32_i32_i32(
        ts: usize,
        ts_2: *const u32,
        ts_3: *const i32,
        ts_4: *const i32,
        ts_5: *const i32,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_u32(&raw mut hasher, *ts_2);
        Self::Add_i32(&raw mut hasher, *ts_3);
        Self::Add_i32(&raw mut hasher, *ts_4);
        Self::Add_i32(&raw mut hasher, *ts_5);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_u32_u32(ts: usize, ts_2: *const u32, ts_3: *const u32) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_u32(&raw mut hasher, *ts_2);
        Self::Add_u32(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_u32_usize_usize(
        ts: usize,
        ts_2: *const u32,
        ts_3: *const usize,
        ts_4: *const usize,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_u32(&raw mut hasher, *ts_2);
        Self::Add_usize(&raw mut hasher, *ts_3);
        Self::Add_usize(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_u32_usize(ts: usize, ts_2: *const u32, ts_3: *const usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_u32(&raw mut hasher, *ts_2);
        Self::Add_usize(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_u32_Value_i32(
        ts: usize,
        ts_2: *const u32,
        ts_3: *const IrOpcode_Value,
        ts_4: *const i32,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_u32(&raw mut hasher, *ts_2);
        Self::Add_Value(&raw mut hasher, *ts_3);
        Self::Add_i32(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_u32(ts: usize, ts_2: *const u32) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_u32(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_usize_ptr(ts: usize, ts_2: *const *mut usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_usize_ptr(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_usize_bool(ts: usize, ts_2: *const usize, ts_3: *const bool) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        Self::Add_bool(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_usize_usize_i32(
        ts: usize,
        ts_2: *const usize,
        ts_3: *const usize,
        ts_4: *const i32,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        Self::Add_usize(&raw mut hasher, *ts_3);
        Self::Add_i32(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_usize_usize_usize(
        ts: usize,
        ts_2: *const usize,
        ts_3: *const usize,
        ts_4: *const usize,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        Self::Add_usize(&raw mut hasher, *ts_3);
        Self::Add_usize(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_usize_usize(ts: usize, ts_2: *const usize, ts_3: *const usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        Self::Add_usize(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_usize_AccessMode_usize(
        ts: usize,
        ts_2: *const usize,
        ts_3: *const AccessMode,
        ts_4: *const usize,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        Self::Add_AccessMode(&raw mut hasher, *ts_3);
        Self::Add_usize(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_usize_CallDescriptor_ptr(
        ts: usize,
        ts_2: *const usize,
        ts_3: *const *mut CallDescriptor,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        Self::Add_CallDescriptor_ptr(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_CheckBoundsFlags(ts: usize, ts_2: *const CheckBoundsFlags) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_CheckBoundsFlags(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_ab57(
        ts: usize,
        ts_2: *const AtomicMemoryOrder,
        ts_3: *const MemoryAccessKind,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_AtomicMemoryOrder(&raw mut hasher, *ts_2);
        Self::Add_MemoryAccessKind(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_State(ts: usize, ts_2: *const ContextCell_State) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_State(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_FeedbackSlot(ts: usize, ts_2: *const FeedbackSlot) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_FeedbackSlot(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_MachineRepresentation(ts: usize, ts_2: *const MachineRepresentation) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_MachineRepresentation(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_ForInMode(ts: usize, ts_2: *const ForInMode) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_ForInMode(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_NameRef_usize_bool(
        ts: usize,
        ts_2: *const NameRef,
        ts_3: *const usize,
        ts_4: *const bool,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::Add_NameRef(&raw mut hasher, ts_2);
        Self::Add_usize(&raw mut hasher, *ts_3);
        Self::Add_bool(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize(ts: usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_u16_usize(ts: u16, ts_2: usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_u16(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_CheckMapsFlags_e1c7(ts: CheckMapsFlags, ts_2: ZoneCompactSet_MapRef, ts_3: usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_CheckMapsFlags(&raw mut hasher, ts);
        Self::Add_ZoneCompactSet_MapRef(&raw mut hasher, ts_2);
        Self::Add_usize(&raw mut hasher, ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_CreateArgumentsType_i32(ts: CreateArgumentsType, ts_2: i32) -> usize {
        let mut hasher = Self::new();
        Self::Add_CreateArgumentsType(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_DeoptimizeReason_usize(ts: DeoptimizeReason, ts_2: *const usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_DeoptimizeReason(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_LanguageMode_usize_ptr_usize(
        ts: LanguageMode,
        ts_2: *mut usize,
        ts_3: *const usize,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_LanguageMode(&raw mut hasher, ts);
        Self::Add_usize_ptr(&raw mut hasher, ts_2);
        Self::Add_usize(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_LanguageMode_usize(ts: LanguageMode, ts_2: usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_LanguageMode(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_1de7(ts: MachineRepresentation, ts_2: BranchHint, ts_3: BranchSemantics) -> usize {
        let mut hasher = Self::new();
        Self::Add_MachineRepresentation(&raw mut hasher, ts);
        Self::Add_BranchHint(&raw mut hasher, ts_2);
        Self::Add_BranchSemantics(&raw mut hasher, ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_080c(
        ts: MachineRepresentation,
        ts_2: Truncation,
        ts_3: TypeCheckKind,
        ts_4: *const FeedbackSource,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_MachineRepresentation(&raw mut hasher, ts);
        Self::Add_Truncation(&raw mut hasher, ts_2);
        Self::Add_TypeCheckKind(&raw mut hasher, ts_3);
        Self::Add_FeedbackSource(&raw mut hasher, ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_MachineRepresentation_Type(ts: MachineRepresentation, ts_2: Type) -> usize {
        let mut hasher = Self::new();
        Self::Add_MachineRepresentation(&raw mut hasher, ts);
        Self::base_Add_Type_Type_ref_128_d9612(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_611a(ts: MachineRepresentation, ts_2: WriteBarrierKind) -> usize {
        let mut hasher = Self::new();
        Self::Add_MachineRepresentation(&raw mut hasher, ts);
        Self::Add_WriteBarrierKind(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_MachineType_bd3f(ts: MachineType, ts_2: AtomicMemoryOrder, ts_3: MemoryAccessKind) -> usize {
        let mut hasher = Self::new();
        Self::Add_MachineType(&raw mut hasher, ts);
        Self::Add_AtomicMemoryOrder(&raw mut hasher, ts_2);
        Self::Add_MemoryAccessKind(&raw mut hasher, ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_MachineType_MemoryAccessKind(ts: MachineType, ts_2: MemoryAccessKind) -> usize {
        let mut hasher = Self::new();
        Self::Add_MachineType(&raw mut hasher, ts);
        Self::Add_MemoryAccessKind(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_MachineType_WriteBarrierKind(ts: MachineType, ts_2: WriteBarrierKind) -> usize {
        let mut hasher = Self::new();
        Self::Add_MachineType(&raw mut hasher, ts);
        Self::Add_WriteBarrierKind(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_FunctionId_usize(ts: Runtime_FunctionId, ts_2: *const usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_FunctionId(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_Flags_i32_i32(ts: ScopeInfo_Flags, ts_2: *const i32, ts_3: *const i32) -> usize {
        let mut hasher = Self::new();
        Self::Add_Flags(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, *ts_2);
        Self::Add_i32(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_CompilationDependencyKind_usize(ts: CompilationDependencyKind, ts_2: *const usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_CompilationDependencyKind(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_BaseTaggedness_508d(
        ts: BaseTaggedness,
        ts_2: *const i32,
        ts_3: *const MachineType,
        ts_4: *const ConstFieldInfo,
        ts_5: *const bool,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_BaseTaggedness(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, *ts_2);
        Self::Add_MachineType(&raw mut hasher, *ts_3);
        Self::Add_ConstFieldInfo(&raw mut hasher, ts_4);
        Self::Add_bool(&raw mut hasher, *ts_5);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_BaseTaggedness_i32_MachineType(
        ts: BaseTaggedness,
        ts_2: *const i32,
        ts_3: *const MachineType,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_BaseTaggedness(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, *ts_2);
        Self::Add_MachineType(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_BigIntOperationHint_usize(ts: BigIntOperationHint, ts_2: *const usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_BigIntOperationHint(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_BranchSemantics_usize_usize_i32(
        ts: BranchSemantics,
        ts_2: *const usize,
        ts_3: *const usize,
        ts_4: *const i32,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_BranchSemantics(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        Self::Add_usize(&raw mut hasher, *ts_3);
        Self::Add_i32(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_BranchSemantics_BranchHint(ts: BranchSemantics, ts_2: *const BranchHint) -> usize {
        let mut hasher = Self::new();
        Self::Add_BranchSemantics(&raw mut hasher, ts);
        Self::Add_BranchHint(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_CheckFloat64HoleMode_usize(ts: CheckFloat64HoleMode, ts_2: *const usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_CheckFloat64HoleMode(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_CheckForMinusZeroMode_usize(ts: CheckForMinusZeroMode, ts_2: usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_CheckForMinusZeroMode(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_CheckTaggedInputMode_usize(ts: CheckTaggedInputMode, ts_2: *const usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_CheckTaggedInputMode(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_GrowFastElementsMode_usize(ts: GrowFastElementsMode, ts_2: usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_GrowFastElementsMode(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_MapRef_ZoneCompactSet_MapRef(ts: *const MapRef, ts_2: *const ZoneCompactSet_MapRef) -> usize {
        let mut hasher = Self::new();
        Self::Add_MapRef(&raw mut hasher, ts);
        Self::Add_ZoneCompactSet_MapRef(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_MapRef_MapRef(ts: *const MapRef, ts_2: *const MapRef) -> usize {
        let mut hasher = Self::new();
        Self::Add_MapRef(&raw mut hasher, ts);
        Self::Add_MapRef(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_MapRef_Type(ts: *const MapRef, ts_2: *const Type) -> usize {
        let mut hasher = Self::new();
        Self::Add_MapRef(&raw mut hasher, ts);
        Self::base_Add_Type_Type_ref_128_d9612(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_MapRef(ts: *const MapRef) -> usize {
        let mut hasher = Self::new();
        Self::Add_MapRef(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_MemoryAccessKind_e713(
        ts: MemoryAccessKind,
        ts_2: *const MachineRepresentation,
        ts_3: *const u8,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_MemoryAccessKind(&raw mut hasher, ts);
        Self::Add_MachineRepresentation(&raw mut hasher, *ts_2);
        Self::Add_u8(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_MemoryAccessKind_MachineType_u8(
        ts: MemoryAccessKind,
        ts_2: *const MachineType,
        ts_3: *const u8,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_MemoryAccessKind(&raw mut hasher, ts);
        Self::Add_MachineType(&raw mut hasher, *ts_2);
        Self::Add_u8(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_MemoryAccessKind_d60a(ts: MemoryAccessKind, ts_2: *const LoadTransformation) -> usize {
        let mut hasher = Self::new();
        Self::Add_MemoryAccessKind(&raw mut hasher, ts);
        Self::Add_LoadTransformation(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_NameRef_f962(
        ts: *const NameRef,
        ts_2: *const WeakHomomorphicFixedArrayRef,
        ts_3: *const i32,
        ts_4: *const bool,
        ts_5: *const usize,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_NameRef(&raw mut hasher, ts);
        Self::Add_WeakHomomorphicFixedArrayRef(&raw mut hasher, ts_2);
        Self::Add_i32(&raw mut hasher, *ts_3);
        Self::Add_bool(&raw mut hasher, *ts_4);
        Self::Add_usize(&raw mut hasher, *ts_5);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_Node_ptr_usize(ts: *mut Node, ts_2: *const usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_Node_ptr(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_NumberOperationHint_usize(ts: NumberOperationHint, ts_2: *const usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_NumberOperationHint(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_4ad5(ts: StoreRepresentation, ts_2: *const StoreRepresentation) -> usize {
        let mut hasher = Self::new();
        Self::Add_StoreRepresentation(&raw mut hasher, ts);
        Self::Add_StoreRepresentation(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_TruncationKind_IdentifyZeros(ts: Truncation_TruncationKind, ts_2: IdentifyZeros) -> usize {
        let mut hasher = Self::new();
        Self::Add_TruncationKind(&raw mut hasher, ts);
        Self::Add_IdentifyZeros(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_Type_i32(ts: Type, ts_2: i32) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_Type_Type_ref_128_d9612(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_ValueNode_ptr_i32(ts: *mut ValueNode, ts_2: *const i32) -> usize {
        let mut hasher = Self::new();
        Self::Add_ValueNode_ptr(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_NativeModule_ptr_da89(
        ts: *mut NativeModule,
        ts_2: *const i32,
        ts_3: *const *mut usize,
        ts_4: *const usize,
        ts_5: *const *mut usize,
    ) -> usize {
        let mut hasher = Self::new();
        Self::Add_NativeModule_ptr(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, *ts_2);
        Self::Add_usize_ptr(&raw mut hasher, *ts_3);
        Self::Add_usize(&raw mut hasher, *ts_4);
        Self::Add_usize_ptr(&raw mut hasher, *ts_5);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_ValueType_TrapId(ts: ValueType, ts_2: TrapId) -> usize {
        let mut hasher = Self::new();
        Self::Add_ValueType(&raw mut hasher, ts);
        Self::Add_TrapId(&raw mut hasher, ts_2);
        hasher.hash()
    }
}

#[inline(always)]
pub unsafe fn hash_value_const_i8(v: *const i8) -> usize { crate::src::base::hashing::hash_value_usize(v as usize) }

#[inline(always)]
pub unsafe fn hash_value_const_CFunctionInfo(v: *const CFunctionInfo) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_const_Scope(v: *const Scope) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_const_ZoneVector_MachineType(v: *const ZoneVector_MachineType) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_const_CallDescriptor(v: *const CallDescriptor) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_const_DeoptimizeParameters(v: *const DeoptimizeParameters) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_const_Operator(v: *const Operator) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_const_Block(v: *const Block) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_const_FastApiCallParameters(v: *const FastApiCallParameters) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_const_LoadOp(v: *const LoadOp) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_const_Operation(v: *const Operation) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_const_Simd128ReplaceLaneOp(v: *const Simd128ReplaceLaneOp) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_const_TSCallDescriptor(v: *const TSCallDescriptor) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_const_BasicBlock(v: *const BasicBlock) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_const_NodeBase(v: *const NodeBase) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_const_ArrayType(v: *const ArrayType) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_const_StructType(v: *const StructType) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_const_WasmGlobal(v: *const WasmGlobal) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_BasePage(v: *mut BasePage) -> usize { crate::src::base::hashing::hash_value_usize(v as usize) }

#[inline(always)]
pub unsafe fn hash_value_usize(v: *mut usize) -> usize { crate::src::base::hashing::hash_value_usize(v as usize) }

#[inline(always)]
pub unsafe fn hash_value_CallDescriptor(v: *mut CallDescriptor) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_Node(v: *mut Node) -> usize { crate::src::base::hashing::hash_value_usize(v as usize) }

#[inline(always)]
pub unsafe fn hash_value_Block(v: *mut Block) -> usize { crate::src::base::hashing::hash_value_usize(v as usize) }

#[inline(always)]
pub unsafe fn hash_value_InlinedAllocation(v: *mut InlinedAllocation) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_ValueNode(v: *mut ValueNode) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_NativeModule(v: *mut NativeModule) -> usize {
    crate::src::base::hashing::hash_value_usize(v as usize)
}

#[inline(always)]
pub unsafe fn hash_value_i32_i8(v: *const pair_i32_i8) -> usize {
    Hasher::Combine_i32_i8((*v).first, &raw const (*v).second)
}

#[inline(always)]
pub unsafe fn hash_value_i32_i32(v: *const pair_i32_i32) -> usize {
    Hasher::Combine_i32_i32((*v).first, &raw const (*v).second)
}

#[inline(always)]
pub unsafe fn hash_value_isize_i8(v: *const pair_isize_i8) -> usize {
    Hasher::Combine_isize_i8((*v).first, &raw const (*v).second)
}

#[inline(always)]
pub unsafe fn hash_value_Node_ptr_usize(v: *const pair_Node_ptr_usize) -> usize {
    Hasher::Combine_Node_ptr_usize((*v).first, &raw const (*v).second)
}

#[inline(always)]
pub unsafe fn hash_value_990a(v: *const pair_bce9) -> usize { Hasher::Combine_4ad5((*v).first, &raw const (*v).second) }

#[inline(always)]
pub unsafe fn hash_value_impl_ValueNode_ptr_i32_0_1(
    v: *const tuple_ValueNode_ptr_i32,
    p2: integer_sequence_usize_0_1,
) -> usize {
    Hasher::Combine_ValueNode_ptr_i32(*get_0_ValueNode_ptr_i32_1094(v), get_1_ValueNode_ptr_i32_1094(v))
}

#[inline(always)]
pub unsafe fn hash_value_ValueNode_ptr_i32(v: *const tuple_ValueNode_ptr_i32) -> usize {
    hash_value_impl_ValueNode_ptr_i32_0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline(always)]
pub unsafe fn hash_value_Operation(v: crate::src::common::operation::Operation) -> usize { hash_value_u8(v) }

#[inline(always)]
pub unsafe fn hash_value_AbortReason(v: AbortReason) -> usize { hash_value_u8(v) }

#[inline(always)]
pub unsafe fn hash_value_BranchHint(v: BranchHint) -> usize { hash_value_u8(v) }

#[inline(always)]
pub unsafe fn hash_value_State(v: ContextCell_State) -> usize { hash_value_i32(v) }

#[inline(always)]
pub unsafe fn hash_value_DeoptimizeReason(v: DeoptimizeReason) -> usize { hash_value_u8(v) }

#[inline(always)]
pub unsafe fn hash_value_ElementsKind(v: ElementsKind) -> usize { hash_value_u8(v) }

#[inline(always)]
pub unsafe fn hash_value_ExternalArrayType(v: ExternalArrayType) -> usize { hash_value_u32(v) }

#[inline(always)]
pub unsafe fn hash_value_InstanceType(v: InstanceType) -> usize { hash_value_u16(v) }

#[inline(always)]
pub unsafe fn hash_value_MaybeAssignedFlag(v: MaybeAssignedFlag) -> usize { hash_value_u8(v) }

#[inline(always)]
pub unsafe fn hash_value_Conversion(v: Object_Conversion) -> usize { hash_value_i32(v) }

#[inline(always)]
pub unsafe fn hash_value_PropertyConstness(v: PropertyConstness) -> usize { hash_value_i32(v) }

#[inline(always)]
pub unsafe fn base_hash_value_Kind_Kind_296_0168f(v: Representation_Kind) -> usize { hash_value_u32(v) }

#[inline(always)]
pub unsafe fn hash_value_FunctionId(v: Runtime_FunctionId) -> usize { hash_value_i32(v) }

#[inline(always)]
pub unsafe fn hash_value_SilenceNanMode(v: SilenceNanMode) -> usize { hash_value_i32(v) }

#[inline(always)]
pub unsafe fn hash_value_TypedArrayAccessMode(v: TypedArrayAccessMode) -> usize { hash_value_i32(v) }

#[inline(always)]
pub unsafe fn hash_value_CompilationDependencyKind(v: CompilationDependencyKind) -> usize { hash_value_u32(v) }

#[inline(always)]
pub unsafe fn hash_value_AccessMode(v: AccessMode) -> usize { hash_value_u8(v) }

#[inline(always)]
pub unsafe fn hash_value_BranchSemantics(v: BranchSemantics) -> usize { hash_value_i32(v) }

#[inline(always)]
pub unsafe fn hash_value_CheckForNull(v: CheckForNull) -> usize { hash_value_bool(v) }

#[inline(always)]
pub unsafe fn hash_value_IdentifyZeros(v: IdentifyZeros) -> usize { hash_value_u8(v) }

#[inline(always)]
pub unsafe fn hash_value_Value(v: IrOpcode_Value) -> usize { hash_value_u32(v) }

#[inline(always)]
pub unsafe fn hash_value_Type(v: RelocatablePtrConstantInfo_Type) -> usize { hash_value_u32(v) }

#[inline(always)]
pub unsafe fn hash_value_SubtypeCheckExactness(v: SubtypeCheckExactness) -> usize { hash_value_u8(v) }

#[inline(always)]
pub unsafe fn hash_value_TruncationKind(v: Truncation_TruncationKind) -> usize { hash_value_u8(v) }

#[inline(always)]
pub unsafe fn hash_value_TypeCheckKind(v: TypeCheckKind) -> usize { hash_value_u8(v) }

#[inline(always)]
pub unsafe fn hash_value_LiteralFlag(v: TestTypeOfFlags_LiteralFlag) -> usize { hash_value_u8(v) }

#[inline(always)]
pub unsafe fn hash_value_AssertCondition(v: AssertCondition) -> usize { hash_value_i32(v) }

#[inline(always)]
pub unsafe fn hash_value_Mode(v: BuiltinStringPrototypeCharCodeOrCodePointAt_Mode) -> usize { hash_value_u32(v) }

#[inline(always)]
pub unsafe fn hash_value_CheckType(v: CheckType) -> usize { hash_value_i32(v) }

#[inline(always)]
pub unsafe fn base_hash_value_Ieee754Function_Ieee754Function_296_948ce(
    v: Float64Ieee754Binary_Ieee754Function,
) -> usize {
    hash_value_u8(v)
}

#[inline(always)]
pub unsafe fn base_hash_value_Ieee754Function_Ieee754Function_296_8b2f8(
    v: Float64Ieee754Unary_Ieee754Function,
) -> usize {
    hash_value_u8(v)
}

#[inline(always)]
pub unsafe fn base_hash_value_Kind_Kind_296_de29f(v: Float64Round_Kind) -> usize { hash_value_i32(v) }

#[inline(always)]
pub unsafe fn hash_value_IsArrayLength(v: IsArrayLength) -> usize { hash_value_i32(v) }

#[inline(always)]
pub unsafe fn hash_value_LoadType(v: LoadType) -> usize { hash_value_i32(v) }

#[inline(always)]
pub unsafe fn hash_value_NodeType(v: NodeType) -> usize { hash_value_u32(v) }

#[inline(always)]
pub unsafe fn hash_value_NumberConversionMode(v: NumberConversionMode) -> usize { hash_value_i32(v) }

#[inline(always)]
pub unsafe fn hash_value_Opcode(v: Opcode) -> usize { hash_value_u16(v) }

#[inline(always)]
pub unsafe fn hash_value_StringEqualInputMode(v: StringEqualInputMode) -> usize { hash_value_i32(v) }

// Provide a hash_value function for each T with a hash_value member function.
#[inline(always)]
pub unsafe fn hash_value_Float64(v: Float64) -> usize { v.hash_value() }

#[inline(always)]
pub unsafe fn hash_value_ExternalPointerTagRange(v: ExternalPointerTagRange) -> usize { v.hash_value() }

#[inline(always)]
pub unsafe fn hash_value_TrustedPointerTagRange(v: TrustedPointerTagRange) -> usize { v.hash_value() }

#[inline(always)]
pub unsafe fn hash_value_HeapObjectRef(v: *const HeapObjectRef) -> usize {
    ObjectRef::hash_value(v as *const ObjectRef)
}

#[inline(always)]
pub unsafe fn hash_value_InternalizedStringRef(v: *const InternalizedStringRef) -> usize {
    ObjectRef::hash_value(&raw const (*v).base.base.base.base)
}

#[inline(always)]
pub unsafe fn hash_value_JSTypedArrayRef(v: *const JSTypedArrayRef) -> usize {
    ObjectRef::hash_value(&raw const (*v).base.base.base.base)
}

#[inline(always)]
pub unsafe fn hash_value_MapRef(v: *const MapRef) -> usize { ObjectRef::hash_value(&raw const (*v).base.base) }

#[inline(always)]
pub unsafe fn hash_value_NameRef(v: *const NameRef) -> usize { ObjectRef::hash_value(&raw const (*v).base.base) }

#[inline(always)]
pub unsafe fn hash_value_OptionalMapRef(v: OptionalMapRef) -> usize { v.hash_value() }

#[inline(always)]
pub unsafe fn hash_value_SharedFunctionInfoRef(v: *const SharedFunctionInfoRef) -> usize {
    ObjectRef::hash_value(&raw const (*v).base.base)
}

#[inline(always)]
pub unsafe fn hash_value_WeakHomomorphicFixedArrayRef(v: *const WeakHomomorphicFixedArrayRef) -> usize {
    ObjectRef::hash_value(&raw const (*v).base.base)
}

#[inline(always)]
pub unsafe fn hash_value_CanonicalTypeIndex(v: CanonicalTypeIndex) -> usize { v.base.hash_value() }

#[inline(always)]
pub unsafe fn hash_value_CanonicalValueType(v: CanonicalValueType) -> usize { v.base.hash_value() }

#[inline(always)]
pub unsafe fn hash_value_ModuleTypeIndex(v: ModuleTypeIndex) -> usize { v.base.hash_value() }

#[inline(always)]
pub unsafe fn hash_value_CanonicalGroup(v: *const TypeCanonicalizer_CanonicalGroup) -> usize {
    TypeCanonicalizer_CanonicalGroup::hash_value(v)
}

#[inline(always)]
pub unsafe fn hash_value_CanonicalSingletonGroup(v: *const TypeCanonicalizer_CanonicalSingletonGroup) -> usize {
    TypeCanonicalizer_CanonicalSingletonGroup::hash_value(v)
}

#[inline(always)]
pub unsafe fn hash_value_ValueType(v: ValueType) -> usize { v.base.hash_value() }

// Define base::hash to call the hash_value function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_hash_i8_6b831 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_i8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_CFunctionInfo_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_ZoneVector_MachineType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_CallDescriptor_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_DeoptimizeParameters_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_Operator_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_Block_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_FastApiCallParameters_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_LoadOp_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_Operation_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_Simd128ReplaceLaneOp_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_TSCallDescriptor_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_BasicBlock_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_NodeBase_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_ArrayType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_StructType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_WasmGlobal_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_BasePage_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_hash_i8_77ba9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_pair_i32_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_pair_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_pair_isize_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_pair_Node_ptr_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_tuple_ValueNode_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_usize_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Flags_Flag_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CheckBoundsFlags {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CheckMapsFlags {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_SharedFlag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_LazyDeoptOnThrow {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_AtomicMemoryOrder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_BranchHint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_BytecodeOffset {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_State {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ConvertReceiverMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CreateArgumentsType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_DeoptimizeReason {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ElementsKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ExternalArrayType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ExternalReference {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_FeedbackSlot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Float64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_LanguageMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_MachineRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_MachineType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_hash_Kind_2efb4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_FunctionId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Flags {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_FunctionSig {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_SilenceNanMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ExternalPointerTagRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_TrustedPointerTagRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ZoneCompactSet_MapRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CompilationDependencyKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_0075 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_1d32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_458f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_AccessMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_AllocateParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_AssertNotNullParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_AssertParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_AtomicLoadParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_AtomicOpParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_AtomicStoreParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_BaseTaggedness {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_BigIntOperationHint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_BigIntOperationParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_BranchParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_BranchSemantics {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CallDescriptor_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CallForwardVarargsParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CallFrequency {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CallParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CallRuntimeParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CheckBoundsParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CheckFloat64HoleMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CheckFloat64HoleParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CheckForMinusZeroMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CheckForNull {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CheckHomomorphicParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CheckIfParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CheckMapsParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CheckMinusZeroParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CheckParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CheckTaggedInputMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CheckTaggedInputParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CloneObjectParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ConstFieldInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_965a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ConstructParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ContextAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CreateArrayIteratorParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CreateArrayParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CreateBoundFunctionParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_1700 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CreateFunctionContextParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CreateGeneratorObjectParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CreateLiteralParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_DefineNamedOwnPropertyParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_DeoptimizeParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ElementAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ElementsTransition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_17e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_EmbeddedHintParameter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ExitMachineGraphParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_FastApiCallParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_FeedbackParameter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_FeedbackSource {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_FieldAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ForInMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ForInParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ForOfNextParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_FrameStateInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_GetIteratorParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_GetTemplateObjectParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_GrowFastElementsMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_GrowFastElementsParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_IdentifyZeros {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_IfValueParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Value {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_JSWasmCallParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_LoadDictionaryFieldParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_LoadGlobalParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_LoadLaneParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_LoadTransformParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_LoadTransformation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_LoadTrustedPointerParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_MapRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_MemoryAccessKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_NameRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_NamedAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_NewArgumentsElementsParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_NumberOperationHint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_NumberOperationParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ObjectAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ObjectStateInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_OutputFrameStateCombine {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ParameterInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_PropertyAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_RegionObservability {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_hash_Type_05f09 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_RelocatablePtrConstantInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_SLVerifierHintParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ScopeInfoRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_SelectParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_SetPrototypePropertiesParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_SharedFunctionInfoRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ShiftKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_S128ImmediateParameter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_SparseInputMask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_SpeculativeBigIntAsNParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_StackCheckKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_StackSlotRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_StoreGlobalParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_StoreLaneParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_StorePairRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_StoreRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_SubtypeCheckExactness {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ToObjectMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_TrapId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_TruncateKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_TruncationKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Truncation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_hash_Type_1e161 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_TypeCheckKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_TypedObjectStateInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_TypedStateValueInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_UseInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Variable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_WasmElementInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_WasmFieldInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_WasmTypeCheckConfig {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_WeakHomomorphicFixedArrayRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_WriteBarrierKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Block_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_FloatRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_hash_Kind_44542 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_MemoryRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_OpEffects {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_OpIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_RegisterRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_V_Word32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_WordRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_WasmMemoryAddress {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_InlinedAllocation_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ValueNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CanonicalTypeIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CanonicalValueType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ModuleTypeIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_NativeModule_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CanonicalGroup {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_CanonicalSingletonGroup {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_ValueType {
    pub _empty: u8,
}

impl hash_bool {
    #[inline(always)]
    pub unsafe fn call(self, v: bool) -> usize { hash_value_bool(v) }
}

impl base_hash_i8_6b831 {
    #[inline(always)]
    pub unsafe fn call(self, v: i8) -> usize { hash_value_i32(v as i32) }
}

impl hash_const_i8_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const i8) -> usize { hash_value_const_i8(v) }
}

impl hash_const_CFunctionInfo_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CFunctionInfo) -> usize { hash_value_const_CFunctionInfo(v) }
}

impl hash_const_ZoneVector_MachineType_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const ZoneVector_MachineType) -> usize { hash_value_const_ZoneVector_MachineType(v) }
}

impl hash_const_CallDescriptor_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CallDescriptor) -> usize { hash_value_const_CallDescriptor(v) }
}

impl hash_const_DeoptimizeParameters_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const DeoptimizeParameters) -> usize { hash_value_const_DeoptimizeParameters(v) }
}

impl hash_const_Operator_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const Operator) -> usize { hash_value_const_Operator(v) }
}

impl hash_const_Block_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const Block) -> usize { hash_value_const_Block(v) }
}

impl hash_const_FastApiCallParameters_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const FastApiCallParameters) -> usize { hash_value_const_FastApiCallParameters(v) }
}

impl hash_const_LoadOp_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const LoadOp) -> usize { hash_value_const_LoadOp(v) }
}

impl hash_const_Operation_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const Operation) -> usize { hash_value_const_Operation(v) }
}

impl hash_const_Simd128ReplaceLaneOp_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const Simd128ReplaceLaneOp) -> usize { hash_value_const_Simd128ReplaceLaneOp(v) }
}

impl hash_const_TSCallDescriptor_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const TSCallDescriptor) -> usize { hash_value_const_TSCallDescriptor(v) }
}

impl hash_const_BasicBlock_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const BasicBlock) -> usize { hash_value_const_BasicBlock(v) }
}

impl hash_const_NodeBase_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const NodeBase) -> usize { hash_value_const_NodeBase(v) }
}

impl hash_const_ArrayType_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const ArrayType) -> usize { hash_value_const_ArrayType(v) }
}

impl hash_const_StructType_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const StructType) -> usize { hash_value_const_StructType(v) }
}

impl hash_const_WasmGlobal_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *const WasmGlobal) -> usize { hash_value_const_WasmGlobal(v) }
}

impl hash_BasePage_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *mut BasePage) -> usize { hash_value_BasePage(v) }
}

impl hash_f64 {
    #[inline(always)]
    pub unsafe fn call(self, v: f64) -> usize { hash_value_f64(v) }
}

impl hash_i32 {
    #[inline(always)]
    pub unsafe fn call(self, v: i32) -> usize { hash_value_i32(v) }
}

impl hash_isize {
    #[inline(always)]
    pub unsafe fn call(self, v: isize) -> usize { hash_value_isize(v) }
}

impl base_hash_i8_77ba9 {
    #[inline(always)]
    pub unsafe fn call(self, v: i8) -> usize { hash_value(v) }
}

impl hash_pair_i32_i8 {
    #[inline(always)]
    pub unsafe fn call(self, v: *const pair_i32_i8) -> usize { hash_value_i32_i8(v) }
}

impl hash_pair_i32_i32 {
    #[inline(always)]
    pub unsafe fn call(self, v: *const pair_i32_i32) -> usize { hash_value_i32_i32(v) }
}

impl hash_pair_isize_i8 {
    #[inline(always)]
    pub unsafe fn call(self, v: *const pair_isize_i8) -> usize { hash_value_isize_i8(v) }
}

impl hash_pair_Node_ptr_usize {
    #[inline(always)]
    pub unsafe fn call(self, v: *const pair_Node_ptr_usize) -> usize { hash_value_Node_ptr_usize(v) }
}

impl hash_tuple_ValueNode_ptr_i32 {
    #[inline(always)]
    pub unsafe fn call(self, v: *const tuple_ValueNode_ptr_i32) -> usize { hash_value_ValueNode_ptr_i32(v) }
}

impl hash_u8 {
    #[inline(always)]
    pub unsafe fn call(self, v: u8) -> usize { hash_value_u8(v) }
}

impl hash_u32 {
    #[inline(always)]
    pub unsafe fn call(self, v: u32) -> usize { hash_value_u32(v) }
}

impl hash_usize_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *mut usize) -> usize { hash_value_usize(v) }
}

impl hash_u16 {
    #[inline(always)]
    pub unsafe fn call(self, v: u16) -> usize { hash_value_u16(v) }
}

impl hash_Flags_Flag_u32 {
    #[inline(always)]
    pub unsafe fn call(self, v: base_Flags_Flag_u32_e813d) -> usize { hash_value_Flags_Flag_u32(v) }
}

impl hash_CheckBoundsFlags {
    #[inline(always)]
    pub unsafe fn call(self, v: CheckBoundsFlags) -> usize { hash_value_CheckBoundsFlags(v) }
}

impl hash_CheckMapsFlags {
    #[inline(always)]
    pub unsafe fn call(self, v: CheckMapsFlags) -> usize { crate::src::copies::base::flags::hash_value(v) }
}

impl hash_SharedFlag {
    #[inline(always)]
    pub unsafe fn call(self, v: *const SharedFlag) -> usize { hash_value_SharedFlagTag_bool(v) }
}

impl hash_LazyDeoptOnThrow {
    #[inline(always)]
    pub unsafe fn call(self, v: *const LazyDeoptOnThrow) -> usize { hash_value_LazyDeoptOnThrowTag_bool(v) }
}

impl hash_AtomicMemoryOrder {
    #[inline(always)]
    pub unsafe fn call(self, v: AtomicMemoryOrder) -> usize { crate::src::codegen::atomic_memory_order::hash_value(v) }
}

impl hash_BranchHint {
    #[inline(always)]
    pub unsafe fn call(self, v: BranchHint) -> usize { hash_value_BranchHint(v) }
}

impl hash_BytecodeOffset {
    #[inline(always)]
    pub unsafe fn call(self, v: BytecodeOffset) -> usize { hash_value_BytecodeOffset(v) }
}

impl hash_State {
    #[inline(always)]
    pub unsafe fn call(self, v: ContextCell_State) -> usize { hash_value_State(v) }
}

impl hash_ConvertReceiverMode {
    #[inline(always)]
    pub unsafe fn call(self, v: ConvertReceiverMode) -> usize { hash_value_ConvertReceiverMode(v) }
}

impl hash_CreateArgumentsType {
    #[inline(always)]
    pub unsafe fn call(self, v: CreateArgumentsType) -> usize { hash_value_CreateArgumentsType(v) }
}

impl hash_DeoptimizeReason {
    #[inline(always)]
    pub unsafe fn call(self, v: DeoptimizeReason) -> usize { crate::src::deoptimizer::deoptimize_reason::hash_value(v) }
}

impl hash_ElementsKind {
    #[inline(always)]
    pub unsafe fn call(self, v: ElementsKind) -> usize { hash_value_ElementsKind(v) }
}

impl hash_ExternalArrayType {
    #[inline(always)]
    pub unsafe fn call(self, v: ExternalArrayType) -> usize { hash_value_ExternalArrayType(v) }
}

impl hash_ExternalReference {
    #[inline(always)]
    pub unsafe fn call(self, v: ExternalReference) -> usize { crate::src::codegen::external_reference::hash_value(v) }
}

impl hash_FeedbackSlot {
    #[inline(always)]
    pub unsafe fn call(self, v: FeedbackSlot) -> usize { crate::src::utils::utils::hash_value(v) }
}

impl hash_Float64 {
    #[inline(always)]
    pub unsafe fn call(self, v: Float64) -> usize { hash_value_Float64(v) }
}

impl hash_LanguageMode {
    #[inline(always)]
    pub unsafe fn call(self, v: LanguageMode) -> usize { crate::src::common::globals::hash_value(v) }
}

impl hash_MachineRepresentation {
    #[inline(always)]
    pub unsafe fn call(self, v: MachineRepresentation) -> usize { hash_value_MachineRepresentation(v) }
}

impl hash_MachineType {
    #[inline(always)]
    pub unsafe fn call(self, v: MachineType) -> usize { crate::src::codegen::machine_type::hash_value(v) }
}

impl base_hash_Kind_2efb4 {
    #[inline(always)]
    pub unsafe fn call(self, v: Representation_Kind) -> usize { base_hash_value_Kind_Kind_296_0168f(v) }
}

impl hash_FunctionId {
    #[inline(always)]
    pub unsafe fn call(self, v: Runtime_FunctionId) -> usize { hash_value_FunctionId(v) }
}

impl hash_Flags {
    #[inline(always)]
    pub unsafe fn call(self, v: ScopeInfo_Flags) -> usize { hash_value_u32(v.base.to_u32()) }
}

impl hash_FunctionSig {
    #[inline(always)]
    pub unsafe fn call(self, v: *const FunctionSig) -> usize { crate::src::codegen::signature::hash_value_ValueType(v) }
}

impl hash_SilenceNanMode {
    #[inline(always)]
    pub unsafe fn call(self, v: SilenceNanMode) -> usize { hash_value_SilenceNanMode(v) }
}

impl hash_ExternalPointerTagRange {
    #[inline(always)]
    pub unsafe fn call(self, v: ExternalPointerTagRange) -> usize { hash_value_ExternalPointerTagRange(v) }
}

impl hash_TrustedPointerTagRange {
    #[inline(always)]
    pub unsafe fn call(self, v: TrustedPointerTagRange) -> usize { hash_value_TrustedPointerTagRange(v) }
}

impl hash_ZoneCompactSet_MapRef {
    #[inline(always)]
    pub unsafe fn call(self, v: ZoneCompactSet_MapRef) -> usize { crate::src::zone::zone_compact_set::hash_value(v) }
}

impl hash_CompilationDependencyKind {
    #[inline(always)]
    pub unsafe fn call(self, v: CompilationDependencyKind) -> usize { hash_value_CompilationDependencyKind(v) }
}

impl hash_0075 {
    #[inline(always)]
    pub unsafe fn call(self, v: TransitionAndStoreElementParameters) -> usize {
        hash_value_TransitionAndStoreElementParameters(v)
    }
}

impl hash_1d32 {
    #[inline(always)]
    pub unsafe fn call(self, v: TransitionAndStoreNonNumberElementParameters) -> usize {
        hash_value_TransitionAndStoreNonNumberElementParameters(v)
    }
}

impl hash_458f {
    #[inline(always)]
    pub unsafe fn call(self, v: TransitionAndStoreNumberElementParameters) -> usize {
        hash_value_TransitionAndStoreNumberElementParameters(v)
    }
}

impl hash_AccessMode {
    #[inline(always)]
    pub unsafe fn call(self, v: AccessMode) -> usize { hash_value_AccessMode(v) }
}

impl hash_AllocateParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: AllocateParameters) -> usize { hash_value_AllocateParameters(v) }
}

impl hash_AssertNotNullParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const AssertNotNullParameters) -> usize { hash_value_AssertNotNullParameters_ref(v) }
}

impl hash_AssertParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const AssertParameters) -> usize { hash_value_AssertParameters_ref(v) }
}

impl hash_AtomicLoadParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: AtomicLoadParameters) -> usize { hash_value_AtomicLoadParameters(v) }
}

impl hash_AtomicOpParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: AtomicOpParameters) -> usize { hash_value_AtomicOpParameters(v) }
}

impl hash_AtomicStoreParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: AtomicStoreParameters) -> usize { hash_value_AtomicStoreParameters(v) }
}

impl hash_BaseTaggedness {
    #[inline(always)]
    pub unsafe fn call(self, v: BaseTaggedness) -> usize { crate::src::compiler::simplified_operator::hash_value(v) }
}

impl hash_BigIntOperationHint {
    #[inline(always)]
    pub unsafe fn call(self, v: BigIntOperationHint) -> usize { hash_value_BigIntOperationHint(v) }
}

impl hash_BigIntOperationParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const BigIntOperationParameters) -> usize {
        hash_value_BigIntOperationParameters_ref(v)
    }
}

impl hash_BranchParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const BranchParameters) -> usize { hash_value_BranchParameters_ref(v) }
}

impl hash_BranchSemantics {
    #[inline(always)]
    pub unsafe fn call(self, v: BranchSemantics) -> usize { hash_value_BranchSemantics(v) }
}

impl hash_CallDescriptor_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *mut CallDescriptor) -> usize { hash_value_CallDescriptor(v) }
}

impl hash_CallForwardVarargsParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: CallForwardVarargsParameters) -> usize {
        hash_value_CallForwardVarargsParameters_ref(v)
    }
}

impl hash_CallFrequency {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CallFrequency) -> usize { hash_value_CallFrequency_ref(v) }
}

impl hash_CallParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CallParameters) -> usize { hash_value_CallParameters_ref(v) }
}

impl hash_CallRuntimeParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CallRuntimeParameters) -> usize { hash_value_CallRuntimeParameters_ref(v) }
}

impl hash_CheckBoundsParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CheckBoundsParameters) -> usize { hash_value_CheckBoundsParameters_ref(v) }
}

impl hash_CheckFloat64HoleMode {
    #[inline(always)]
    pub unsafe fn call(self, v: CheckFloat64HoleMode) -> usize { hash_value_CheckFloat64HoleMode(v) }
}

impl hash_CheckFloat64HoleParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CheckFloat64HoleParameters) -> usize {
        hash_value_CheckFloat64HoleParameters_ref(v)
    }
}

impl hash_CheckForMinusZeroMode {
    #[inline(always)]
    pub unsafe fn call(self, v: CheckForMinusZeroMode) -> usize { hash_value_CheckForMinusZeroMode(v) }
}

impl hash_CheckForNull {
    #[inline(always)]
    pub unsafe fn call(self, v: CheckForNull) -> usize { hash_value_CheckForNull(v) }
}

impl hash_CheckHomomorphicParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CheckHomomorphicParameters) -> usize {
        hash_value_CheckHomomorphicParameters_ref(v)
    }
}

impl hash_CheckIfParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CheckIfParameters) -> usize { hash_value_CheckIfParameters_ref(v) }
}

impl hash_CheckMapsParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CheckMapsParameters) -> usize { hash_value_CheckMapsParameters_ref(v) }
}

impl hash_CheckMinusZeroParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CheckMinusZeroParameters) -> usize { hash_value_CheckMinusZeroParameters_ref(v) }
}

impl hash_CheckParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CheckParameters) -> usize { hash_value_CheckParameters_ref(v) }
}

impl hash_CheckTaggedInputMode {
    #[inline(always)]
    pub unsafe fn call(self, v: CheckTaggedInputMode) -> usize { hash_value_CheckTaggedInputMode(v) }
}

impl hash_CheckTaggedInputParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CheckTaggedInputParameters) -> usize {
        hash_value_CheckTaggedInputParameters_ref(v)
    }
}

impl hash_CloneObjectParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CloneObjectParameters) -> usize { hash_value_CloneObjectParameters_ref(v) }
}

impl hash_ConstFieldInfo {
    #[inline(always)]
    pub unsafe fn call(self, v: *const ConstFieldInfo) -> usize { hash_value_ConstFieldInfo_ref(v) }
}

impl hash_965a {
    #[inline(always)]
    pub unsafe fn call(self, v: ConstructForwardVarargsParameters) -> usize {
        hash_value_ConstructForwardVarargsParameters_ref(v)
    }
}

impl hash_ConstructParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const ConstructParameters) -> usize { hash_value_ConstructParameters_ref(v) }
}

impl hash_ContextAccess {
    #[inline(always)]
    pub unsafe fn call(self, v: *const ContextAccess) -> usize { hash_value_ContextAccess_ref(v) }
}

impl hash_CreateArrayIteratorParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CreateArrayIteratorParameters) -> usize {
        hash_value_CreateArrayIteratorParameters_ref(v)
    }
}

impl hash_CreateArrayParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CreateArrayParameters) -> usize { hash_value_CreateArrayParameters_ref(v) }
}

impl hash_CreateBoundFunctionParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CreateBoundFunctionParameters) -> usize {
        hash_value_CreateBoundFunctionParameters_ref(v)
    }
}

impl hash_1700 {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CreateCollectionIteratorParameters) -> usize {
        hash_value_CreateCollectionIteratorParameters_ref(v)
    }
}

impl hash_CreateFunctionContextParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CreateFunctionContextParameters) -> usize {
        hash_value_CreateFunctionContextParameters_ref(v)
    }
}

impl hash_CreateGeneratorObjectParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CreateGeneratorObjectParameters) -> usize {
        hash_value_CreateGeneratorObjectParameters_ref(v)
    }
}

impl hash_CreateLiteralParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const CreateLiteralParameters) -> usize { hash_value_CreateLiteralParameters_ref(v) }
}

impl hash_DefineNamedOwnPropertyParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const DefineNamedOwnPropertyParameters) -> usize {
        hash_value_DefineNamedOwnPropertyParameters_ref(v)
    }
}

impl hash_DeoptimizeParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const DeoptimizeParameters) -> usize { hash_value_DeoptimizeParameters(*v) }
}

impl hash_ElementAccess {
    #[inline(always)]
    pub unsafe fn call(self, v: *const ElementAccess) -> usize { hash_value_ElementAccess_ref(v) }
}

impl hash_ElementsTransition {
    #[inline(always)]
    pub unsafe fn call(self, v: *const ElementsTransition) -> usize { hash_value_ElementsTransition(*v) }
}

impl hash_17e8 {
    #[inline(always)]
    pub unsafe fn call(self, v: *const ElementsTransitionWithMultipleSources) -> usize {
        hash_value_ElementsTransitionWithMultipleSources(*v)
    }
}

impl hash_EmbeddedHintParameter {
    #[inline(always)]
    pub unsafe fn call(self, v: *const EmbeddedHintParameter) -> usize { hash_value_EmbeddedHintParameter_ref(v) }
}

impl hash_ExitMachineGraphParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const ExitMachineGraphParameters) -> usize {
        hash_value_ExitMachineGraphParameters_ref(v)
    }
}

impl hash_FastApiCallParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const crate::src::compiler::simplified_operator::FastApiCallParameters) -> usize {
        hash_value_FastApiCallParameters_ref(v)
    }
}

impl hash_FeedbackParameter {
    #[inline(always)]
    pub unsafe fn call(self, v: *const FeedbackParameter) -> usize { hash_value_FeedbackParameter_ref(v) }
}

impl hash_FeedbackSource {
    #[inline(always)]
    pub unsafe fn call(self, v: *const FeedbackSource) -> usize { crate::src::compiler::feedback_source::hash_value(v) }
}

impl hash_FieldAccess {
    #[inline(always)]
    pub unsafe fn call(self, v: *const FieldAccess) -> usize { hash_value_FieldAccess_ref(v) }
}

impl hash_ForInMode {
    #[inline(always)]
    pub unsafe fn call(self, v: *const ForInMode) -> usize { hash_value_ForInMode_ref(v) }
}

impl hash_ForInParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const ForInParameters) -> usize { hash_value_ForInParameters_ref(v) }
}

impl hash_ForOfNextParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const ForOfNextParameters) -> usize { hash_value_ForOfNextParameters_ref(v) }
}

impl hash_FrameStateInfo {
    #[inline(always)]
    pub unsafe fn call(self, v: *const FrameStateInfo) -> usize { crate::src::compiler::frame_states::hash_value(v) }
}

impl hash_GetIteratorParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const GetIteratorParameters) -> usize { hash_value_GetIteratorParameters_ref(v) }
}

impl hash_GetTemplateObjectParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const GetTemplateObjectParameters) -> usize {
        hash_value_GetTemplateObjectParameters_ref(v)
    }
}

impl hash_GrowFastElementsMode {
    #[inline(always)]
    pub unsafe fn call(self, v: GrowFastElementsMode) -> usize { hash_value_GrowFastElementsMode(v) }
}

impl hash_GrowFastElementsParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const GrowFastElementsParameters) -> usize {
        hash_value_GrowFastElementsParameters_ref(v)
    }
}

impl hash_IdentifyZeros {
    #[inline(always)]
    pub unsafe fn call(self, v: IdentifyZeros) -> usize { hash_value_IdentifyZeros(v) }
}

impl hash_IfValueParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const IfValueParameters) -> usize { hash_value_IfValueParameters_ref(v) }
}

impl hash_Value {
    #[inline(always)]
    pub unsafe fn call(self, v: IrOpcode_Value) -> usize { hash_value_Value(v) }
}

impl hash_JSWasmCallParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const JSWasmCallParameters) -> usize { hash_value_JSWasmCallParameters_ref(v) }
}

impl hash_LoadDictionaryFieldParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const LoadDictionaryFieldParameters) -> usize {
        hash_value_LoadDictionaryFieldParameters_ref(v)
    }
}

impl hash_LoadGlobalParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const LoadGlobalParameters) -> usize { hash_value_LoadGlobalParameters_ref(v) }
}

impl hash_LoadLaneParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: LoadLaneParameters) -> usize { hash_value_LoadLaneParameters(v) }
}

impl hash_LoadTransformParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: LoadTransformParameters) -> usize { hash_value_LoadTransformParameters(v) }
}

impl hash_LoadTransformation {
    #[inline(always)]
    pub unsafe fn call(self, v: LoadTransformation) -> usize { hash_value_LoadTransformation(v) }
}

impl hash_LoadTrustedPointerParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const LoadTrustedPointerParameters) -> usize {
        hash_value_LoadTrustedPointerParameters_ref(v)
    }
}

impl hash_MapRef {
    #[inline(always)]
    pub unsafe fn call(self, v: *const MapRef) -> usize { hash_value_MapRef(v) }
}

impl hash_MemoryAccessKind {
    #[inline(always)]
    pub unsafe fn call(self, v: MemoryAccessKind) -> usize { hash_value_MemoryAccessKind(v) }
}

impl hash_NameRef {
    #[inline(always)]
    pub unsafe fn call(self, v: *const NameRef) -> usize { hash_value_NameRef(v) }
}

impl hash_NamedAccess {
    #[inline(always)]
    pub unsafe fn call(self, v: *const NamedAccess) -> usize { hash_value_NamedAccess_ref(v) }
}

impl hash_NewArgumentsElementsParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const NewArgumentsElementsParameters) -> usize {
        hash_value_NewArgumentsElementsParameters_ref(v)
    }
}

impl hash_Node_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *mut Node) -> usize { hash_value_Node(v) }
}

impl hash_NumberOperationHint {
    #[inline(always)]
    pub unsafe fn call(self, v: NumberOperationHint) -> usize { hash_value_NumberOperationHint(v) }
}

impl hash_NumberOperationParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const NumberOperationParameters) -> usize {
        hash_value_NumberOperationParameters_ref(v)
    }
}

impl hash_ObjectAccess {
    #[inline(always)]
    pub unsafe fn call(self, v: *const ObjectAccess) -> usize { hash_value_ObjectAccess_ref(v) }
}

impl hash_ObjectStateInfo {
    #[inline(always)]
    pub unsafe fn call(self, v: *const ObjectStateInfo) -> usize { hash_value_ObjectStateInfo_ref(v) }
}

impl hash_OutputFrameStateCombine {
    #[inline(always)]
    pub unsafe fn call(self, v: *const OutputFrameStateCombine) -> usize { hash_value_OutputFrameStateCombine_ref(v) }
}

impl hash_ParameterInfo {
    #[inline(always)]
    pub unsafe fn call(self, v: *const ParameterInfo) -> usize { hash_value_ParameterInfo_ref(v) }
}

impl hash_PropertyAccess {
    #[inline(always)]
    pub unsafe fn call(self, v: *const PropertyAccess) -> usize { hash_value_PropertyAccess_ref(v) }
}

impl hash_RegionObservability {
    #[inline(always)]
    pub unsafe fn call(self, v: RegionObservability) -> usize { hash_value_RegionObservability(v) }
}

impl base_hash_Type_05f09 {
    #[inline(always)]
    pub unsafe fn call(self, v: RelocatablePtrConstantInfo_Type) -> usize { hash_value_Type(v) }
}

impl hash_RelocatablePtrConstantInfo {
    #[inline(always)]
    pub unsafe fn call(self, v: *const RelocatablePtrConstantInfo) -> usize {
        hash_value_RelocatablePtrConstantInfo_ref(v)
    }
}

impl hash_SLVerifierHintParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const SLVerifierHintParameters) -> usize { hash_value_SLVerifierHintParameters_ref(v) }
}

impl hash_ScopeInfoRef {
    #[inline(always)]
    pub unsafe fn call(self, v: ScopeInfoRef) -> usize { crate::src::compiler::js_operator::hash_value(v) }
}

impl hash_SelectParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const SelectParameters) -> usize { hash_value_SelectParameters_ref(v) }
}

impl hash_SetPrototypePropertiesParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const SetPrototypePropertiesParameters) -> usize {
        hash_value_SetPrototypePropertiesParameters_ref(v)
    }
}

impl hash_SharedFunctionInfoRef {
    #[inline(always)]
    pub unsafe fn call(self, v: *const SharedFunctionInfoRef) -> usize { hash_value_SharedFunctionInfoRef(v) }
}

impl hash_ShiftKind {
    #[inline(always)]
    pub unsafe fn call(self, v: ShiftKind) -> usize { crate::src::compiler::machine_operator::hash_value(v) }
}

impl hash_S128ImmediateParameter {
    #[inline(always)]
    pub unsafe fn call(self, v: *const S128ImmediateParameter) -> usize { hash_value_16(v) }
}

impl hash_SparseInputMask {
    #[inline(always)]
    pub unsafe fn call(self, v: *const SparseInputMask) -> usize { hash_value_SparseInputMask_ref(v) }
}

impl hash_SpeculativeBigIntAsNParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const SpeculativeBigIntAsNParameters) -> usize {
        hash_value_SpeculativeBigIntAsNParameters_ref(v)
    }
}

impl hash_StackCheckKind {
    #[inline(always)]
    pub unsafe fn call(self, v: StackCheckKind) -> usize { crate::src::compiler::globals::hash_value(v) }
}

impl hash_StackSlotRepresentation {
    #[inline(always)]
    pub unsafe fn call(self, v: StackSlotRepresentation) -> usize { hash_value_StackSlotRepresentation(v) }
}

impl hash_StoreGlobalParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: *const StoreGlobalParameters) -> usize { hash_value_StoreGlobalParameters_ref(v) }
}

impl hash_StoreLaneParameters {
    #[inline(always)]
    pub unsafe fn call(self, v: StoreLaneParameters) -> usize { hash_value_StoreLaneParameters(v) }
}

impl hash_StorePairRepresentation {
    #[inline(always)]
    pub unsafe fn call(self, v: *const StorePairRepresentation) -> usize { hash_value_990a(v as *const pair_bce9) }
}

impl hash_StoreRepresentation {
    #[inline(always)]
    pub unsafe fn call(self, v: StoreRepresentation) -> usize { hash_value_StoreRepresentation(v) }
}

impl hash_SubtypeCheckExactness {
    #[inline(always)]
    pub unsafe fn call(self, v: SubtypeCheckExactness) -> usize { hash_value_SubtypeCheckExactness(v) }
}

impl hash_ToObjectMode {
    #[inline(always)]
    pub unsafe fn call(self, v: ToObjectMode) -> usize { hash_value_ToObjectMode(v) }
}

impl hash_TrapId {
    #[inline(always)]
    pub unsafe fn call(self, v: TrapId) -> usize { crate::src::compiler::common_operator::hash_value(v) }
}

impl hash_TruncateKind {
    #[inline(always)]
    pub unsafe fn call(self, v: TruncateKind) -> usize { hash_value_TruncateKind(v) }
}

impl hash_TruncationKind {
    #[inline(always)]
    pub unsafe fn call(self, v: Truncation_TruncationKind) -> usize { hash_value_TruncationKind(v) }
}

impl hash_Truncation {
    #[inline(always)]
    pub unsafe fn call(self, v: Truncation) -> usize { hash_value_Truncation_ref(v) }
}

impl base_hash_Type_1e161 {
    #[inline(always)]
    pub unsafe fn call(self, v: Type) -> usize { crate::src::compiler::turbofan_types::hash_value(v) }
}

impl hash_TypeCheckKind {
    #[inline(always)]
    pub unsafe fn call(self, v: TypeCheckKind) -> usize { hash_value_TypeCheckKind(v) }
}

impl hash_TypedObjectStateInfo {
    #[inline(always)]
    pub unsafe fn call(self, v: *const TypedObjectStateInfo) -> usize { hash_value_TypedObjectStateInfo_ref(v) }
}

impl hash_TypedStateValueInfo {
    #[inline(always)]
    pub unsafe fn call(self, v: *const TypedStateValueInfo) -> usize { hash_value_TypedStateValueInfo_ref(v) }
}

impl hash_UseInfo {
    #[inline(always)]
    pub unsafe fn call(self, v: *const UseInfo) -> usize { crate::src::compiler::use_info::hash_value(v) }
}

impl hash_Variable {
    #[inline(always)]
    pub unsafe fn call(self, v: Variable) -> usize { crate::src::compiler::escape_analysis::hash_value(v) }
}

impl hash_WasmElementInfo {
    #[inline(always)]
    pub unsafe fn call(self, v: *const WasmElementInfo) -> usize { hash_value_WasmElementInfo_ref(v) }
}

impl hash_WasmFieldInfo {
    #[inline(always)]
    pub unsafe fn call(self, v: *const WasmFieldInfo) -> usize { hash_value_WasmFieldInfo_ref(v) }
}

impl hash_WasmTypeCheckConfig {
    #[inline(always)]
    pub unsafe fn call(self, v: *const WasmTypeCheckConfig) -> usize {
        crate::src::compiler::wasm_compiler_definitions::hash_value(v)
    }
}

impl hash_WeakHomomorphicFixedArrayRef {
    #[inline(always)]
    pub unsafe fn call(self, v: *const WeakHomomorphicFixedArrayRef) -> usize {
        hash_value_WeakHomomorphicFixedArrayRef(v)
    }
}

impl hash_WriteBarrierKind {
    #[inline(always)]
    pub unsafe fn call(self, v: WriteBarrierKind) -> usize { crate::src::compiler::write_barrier_kind::hash_value(v) }
}

impl hash_Block_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *mut Block) -> usize { hash_value_Block(v) }
}

impl hash_FloatRepresentation {
    #[inline(always)]
    pub unsafe fn call(self, v: FloatRepresentation) -> usize { hash_value_MaybeRegisterRepresentation(v.base.base) }
}

impl base_hash_Kind_44542 {
    #[inline(always)]
    pub unsafe fn call(self, v: LoadOp_Kind) -> usize { crate::src::compiler::turboshaft::operations::hash_value(v) }
}

impl hash_MemoryRepresentation {
    #[inline(always)]
    pub unsafe fn call(self, v: MemoryRepresentation) -> usize {
        crate::src::compiler::turboshaft::representations::hash_value(v)
    }
}

impl hash_OpEffects {
    #[inline(always)]
    pub unsafe fn call(self, v: OpEffects) -> usize { hash_value_OpEffects(v) }
}

impl hash_OpIndex {
    #[inline(always)]
    pub unsafe fn call(self, v: OpIndex) -> usize { crate::src::compiler::turboshaft::index::hash_value(v) }
}

impl hash_RegisterRepresentation {
    #[inline(always)]
    pub unsafe fn call(self, v: RegisterRepresentation) -> usize { hash_value_MaybeRegisterRepresentation(v.base) }
}

impl hash_V_Word32 {
    #[inline(always)]
    pub unsafe fn call(self, v: V_Word32) -> usize { crate::src::compiler::turboshaft::index::hash_value(v.base) }
}

impl hash_WordRepresentation {
    #[inline(always)]
    pub unsafe fn call(self, v: WordRepresentation) -> usize { hash_value_MaybeRegisterRepresentation(v.base.base) }
}

impl hash_WasmMemoryAddress {
    #[inline(always)]
    pub unsafe fn call(self, v: *const WasmMemoryAddress) -> usize {
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::hash_value(v)
    }
}

impl hash_InlinedAllocation_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *mut InlinedAllocation) -> usize { hash_value_InlinedAllocation(v) }
}

impl hash_ValueNode_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *mut ValueNode) -> usize { hash_value_ValueNode(v) }
}

impl hash_CanonicalTypeIndex {
    #[inline(always)]
    pub unsafe fn call(self, v: CanonicalTypeIndex) -> usize { hash_value_CanonicalTypeIndex(v) }
}

impl hash_CanonicalValueType {
    #[inline(always)]
    pub unsafe fn call(self, v: CanonicalValueType) -> usize { hash_value_CanonicalValueType(v) }
}

impl hash_ModuleTypeIndex {
    #[inline(always)]
    pub unsafe fn call(self, v: ModuleTypeIndex) -> usize { hash_value_ModuleTypeIndex(v) }
}

impl hash_NativeModule_ptr {
    #[inline(always)]
    pub unsafe fn call(self, v: *mut NativeModule) -> usize { hash_value_NativeModule(v) }
}

impl hash_CanonicalGroup {
    #[inline(always)]
    pub unsafe fn call(self, v: *const TypeCanonicalizer_CanonicalGroup) -> usize { hash_value_CanonicalGroup(v) }
}

impl hash_CanonicalSingletonGroup {
    #[inline(always)]
    pub unsafe fn call(self, v: *const TypeCanonicalizer_CanonicalSingletonGroup) -> usize {
        hash_value_CanonicalSingletonGroup(v)
    }
}

impl hash_ValueType {
    #[inline(always)]
    pub unsafe fn call(self, v: ValueType) -> usize { hash_value_ValueType(v) }
}

// TODO(clemensb): Depending on the types in this template the compiler might
// pick {hash_combine(size_t, size_t)} instead. Thus remove this template and
// switch callers to {Hasher::Combine}.
#[inline(always)]
pub unsafe fn hash_combine_bool_usize_ptr_usize(vs: bool, vs_2: *mut usize, vs_3: *const usize) -> usize {
    Hasher::Combine_bool_usize_ptr_usize(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_13bb(vs: *const ZoneVector_MachineType, vs_2: *const SparseInputMask) -> usize {
    Hasher::Combine_2e70(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_const_Operator_ptr_usize(vs: *const Operator, vs_2: *const usize) -> usize {
    Hasher::Combine_const_Operator_ptr_usize(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_const_ArrayType_ptr_bool(vs: *const ArrayType, vs_2: *const bool) -> usize {
    Hasher::Combine_const_ArrayType_ptr_bool(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_i32_89f5(
    vs: i32,
    vs_2: *const *const StructType,
    vs_3: *const bool,
    vs_4: *const CheckForNull,
) -> usize {
    Hasher::Combine_i32_8ea3(vs, vs_2, vs_3, vs_4)
}

#[inline(always)]
pub unsafe fn hash_combine_i32_i32_BranchHint(vs: i32, vs_2: *const i32, vs_3: *const BranchHint) -> usize {
    Hasher::Combine_i32_i32_BranchHint(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_i32_i32(vs: i32, vs_2: *const i32) -> usize { Hasher::Combine_i32_i32(vs, vs_2) }

#[inline(always)]
pub unsafe fn hash_combine_i32_usize(vs: i32, vs_2: *const usize) -> usize { Hasher::Combine_i32_usize(vs, vs_2) }

#[inline(always)]
pub unsafe fn hash_combine_i32_ae29(
    vs: i32,
    vs_2: *const BytecodeOffset,
    vs_3: *const OutputFrameStateCombine,
) -> usize {
    Hasher::Combine_i32_d008(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_i32_TrustedPointerTagRange(vs: i32, vs_2: *const TrustedPointerTagRange) -> usize {
    Hasher::Combine_i32_TrustedPointerTagRange(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_isize_i8_Type(
    vs: isize,
    vs_2: *const i8,
    vs_3: *const RelocatablePtrConstantInfo_Type,
) -> usize {
    Hasher::Combine_isize_i8_Type(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_u8_MapRef_MapRef(vs: u8, vs_2: *const MapRef, vs_3: *const MapRef) -> usize {
    Hasher::Combine_u8_MapRef_MapRef(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_u8_CanonicalTypeIndex_i32(vs: u8, vs_2: CanonicalTypeIndex, vs_3: i32) -> usize {
    Hasher::Combine_u8_CanonicalTypeIndex_i32(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_u32_a80f(vs: u32, vs_2: *const *const ZoneVector_MachineType) -> usize {
    Hasher::Combine_u32_a431(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_u32_i32(vs: u32, vs_2: *const i32) -> usize { Hasher::Combine_u32_i32(vs, vs_2) }

#[inline(always)]
pub unsafe fn hash_combine_u32_u32_SubtypeCheckExactness(
    vs: u32,
    vs_2: *const u32,
    vs_3: *const SubtypeCheckExactness,
) -> usize {
    Hasher::Combine_u32_u32_SubtypeCheckExactness(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_u32_u32(vs: u32, vs_2: *const u32) -> usize { Hasher::Combine_u32_u32(vs, vs_2) }

#[inline(always)]
pub unsafe fn hash_combine_u32_usize(vs: u32, vs_2: *const usize) -> usize { Hasher::Combine_u32_usize(vs, vs_2) }

#[inline(always)]
pub unsafe fn hash_combine_u32_CallFrequency_usize(vs: u32, vs_2: *const CallFrequency, vs_3: *const usize) -> usize {
    Hasher::Combine_u32_CallFrequency_usize(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_u32(vs: u32) -> usize { Hasher::Combine_u32(vs) }

#[inline(always)]
pub unsafe fn hash_combine_usize_ptr_i32_i32(vs: *mut usize, vs_2: *const i32, vs_3: *const i32) -> usize {
    Hasher::Combine_usize_ptr_i32_i32(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_ptr_i32(vs: *mut usize, vs_2: *const i32) -> usize {
    Hasher::Combine_usize_ptr_i32(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_ptr_usize_ptr_usize(
    vs: *mut usize,
    vs_2: *const *mut usize,
    vs_3: *const usize,
) -> usize {
    Hasher::Combine_usize_ptr_usize_ptr_usize(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_ptr_usize_i32_i32(
    vs: *mut usize,
    vs_2: *const usize,
    vs_3: *const i32,
    vs_4: *const i32,
) -> usize {
    Hasher::Combine_usize_ptr_usize_i32_i32(vs, vs_2, vs_3, vs_4)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_ptr_LanguageMode_usize(
    vs: *mut usize,
    vs_2: *const LanguageMode,
    vs_3: *const usize,
) -> usize {
    Hasher::Combine_usize_ptr_LanguageMode_usize(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_ptr_FeedbackSource(vs: *mut usize, vs_2: *const FeedbackSource) -> usize {
    Hasher::Combine_usize_ptr_FeedbackSource(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_ptr(vs: *mut usize) -> usize { Hasher::Combine_usize_ptr(vs) }

#[inline(always)]
pub unsafe fn hash_combine_usize_bool(vs: usize, vs_2: *const bool) -> usize { Hasher::Combine_usize_bool(vs, vs_2) }

#[inline(always)]
pub unsafe fn hash_combine_usize_const_CFunctionInfo_ptr(vs: usize, vs_2: *const *const CFunctionInfo) -> usize {
    Hasher::Combine_usize_const_CFunctionInfo_ptr(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_i32_bool_usize(
    vs: usize,
    vs_2: *const i32,
    vs_3: *const bool,
    vs_4: *const usize,
) -> usize {
    Hasher::Combine_usize_i32_bool_usize(vs, vs_2, vs_3, vs_4)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_i32_usize(vs: usize, vs_2: *const i32, vs_3: *const usize) -> usize {
    Hasher::Combine_usize_i32_usize(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_i32_Kind(vs: usize, vs_2: *const i32, vs_3: *const Representation_Kind) -> usize {
    Hasher::Combine_usize_i32_Kind(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_i32(vs: usize, vs_2: *const i32) -> usize { Hasher::Combine_usize_i32(vs, vs_2) }

#[inline(always)]
pub unsafe fn hash_combine_usize_u32_i32_i32_i32(
    vs: usize,
    vs_2: *const u32,
    vs_3: *const i32,
    vs_4: *const i32,
    vs_5: *const i32,
) -> usize {
    Hasher::Combine_usize_u32_i32_i32_i32(vs, vs_2, vs_3, vs_4, vs_5)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_u32_u32(vs: usize, vs_2: *const u32, vs_3: *const u32) -> usize {
    Hasher::Combine_usize_u32_u32(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_u32_usize_usize(
    vs: usize,
    vs_2: *const u32,
    vs_3: *const usize,
    vs_4: *const usize,
) -> usize {
    Hasher::Combine_usize_u32_usize_usize(vs, vs_2, vs_3, vs_4)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_u32_usize(vs: usize, vs_2: *const u32, vs_3: *const usize) -> usize {
    Hasher::Combine_usize_u32_usize(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_u32_Value_i32(
    vs: usize,
    vs_2: *const u32,
    vs_3: *const IrOpcode_Value,
    vs_4: *const i32,
) -> usize {
    Hasher::Combine_usize_u32_Value_i32(vs, vs_2, vs_3, vs_4)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_u32(vs: usize, vs_2: *const u32) -> usize { Hasher::Combine_usize_u32(vs, vs_2) }

#[inline(always)]
pub unsafe fn hash_combine_usize_usize_ptr(vs: usize, vs_2: *const *mut usize) -> usize {
    Hasher::Combine_usize_usize_ptr(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_usize_bool(vs: usize, vs_2: *const usize, vs_3: *const bool) -> usize {
    Hasher::Combine_usize_usize_bool(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_usize_usize_i32(
    vs: usize,
    vs_2: *const usize,
    vs_3: *const usize,
    vs_4: *const i32,
) -> usize {
    Hasher::Combine_usize_usize_usize_i32(vs, vs_2, vs_3, vs_4)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_usize_usize_usize(
    vs: usize,
    vs_2: *const usize,
    vs_3: *const usize,
    vs_4: *const usize,
) -> usize {
    Hasher::Combine_usize_usize_usize_usize(vs, vs_2, vs_3, vs_4)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_usize_usize(vs: usize, vs_2: *const usize, vs_3: *const usize) -> usize {
    Hasher::Combine_usize_usize_usize(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_usize_CallDescriptor_ptr(
    vs: usize,
    vs_2: *const usize,
    vs_3: *const *mut CallDescriptor,
) -> usize {
    Hasher::Combine_usize_usize_CallDescriptor_ptr(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_CheckBoundsFlags(vs: usize, vs_2: *const CheckBoundsFlags) -> usize {
    Hasher::Combine_usize_CheckBoundsFlags(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_66e3(
    vs: usize,
    vs_2: *const AtomicMemoryOrder,
    vs_3: *const MemoryAccessKind,
) -> usize {
    Hasher::Combine_usize_ab57(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_State(vs: usize, vs_2: *const ContextCell_State) -> usize {
    Hasher::Combine_usize_State(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_FeedbackSlot(vs: usize, vs_2: *const FeedbackSlot) -> usize {
    Hasher::Combine_usize_FeedbackSlot(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_MachineRepresentation(vs: usize, vs_2: *const MachineRepresentation) -> usize {
    Hasher::Combine_usize_MachineRepresentation(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_ForInMode(vs: usize, vs_2: *const ForInMode) -> usize {
    Hasher::Combine_usize_ForInMode(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_usize_NameRef_usize_bool(
    vs: usize,
    vs_2: *const NameRef,
    vs_3: *const usize,
    vs_4: *const bool,
) -> usize {
    Hasher::Combine_usize_NameRef_usize_bool(vs, vs_2, vs_3, vs_4)
}

#[inline(always)]
pub unsafe fn hash_combine_usize(vs: usize) -> usize { Hasher::Combine_usize(vs) }

#[inline(always)]
pub unsafe fn hash_combine_u16_usize(vs: u16, vs_2: usize) -> usize { Hasher::Combine_u16_usize(vs, vs_2) }

#[inline(always)]
pub unsafe fn hash_combine_CheckMapsFlags_7005(vs: CheckMapsFlags, vs_2: ZoneCompactSet_MapRef, vs_3: usize) -> usize {
    Hasher::Combine_CheckMapsFlags_e1c7(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_CreateArgumentsType_i32(vs: CreateArgumentsType, vs_2: i32) -> usize {
    Hasher::Combine_CreateArgumentsType_i32(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_DeoptimizeReason_usize(vs: DeoptimizeReason, vs_2: *const usize) -> usize {
    Hasher::Combine_DeoptimizeReason_usize(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_LanguageMode_usize_ptr_usize(
    vs: LanguageMode,
    vs_2: *mut usize,
    vs_3: *const usize,
) -> usize {
    Hasher::Combine_LanguageMode_usize_ptr_usize(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_LanguageMode_usize(vs: LanguageMode, vs_2: usize) -> usize {
    Hasher::Combine_LanguageMode_usize(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_fe54(vs: MachineRepresentation, vs_2: BranchHint, vs_3: BranchSemantics) -> usize {
    Hasher::Combine_1de7(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_b58a(
    vs: MachineRepresentation,
    vs_2: Truncation,
    vs_3: TypeCheckKind,
    vs_4: *const FeedbackSource,
) -> usize {
    Hasher::Combine_080c(vs, vs_2, vs_3, vs_4)
}

#[inline(always)]
pub unsafe fn hash_combine_MachineRepresentation_Type(vs: MachineRepresentation, vs_2: Type) -> usize {
    Hasher::Combine_MachineRepresentation_Type(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_1033(vs: MachineRepresentation, vs_2: WriteBarrierKind) -> usize {
    Hasher::Combine_611a(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_MachineType_9638(vs: MachineType, vs_2: AtomicMemoryOrder, vs_3: MemoryAccessKind) -> usize {
    Hasher::Combine_MachineType_bd3f(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_MachineType_MemoryAccessKind(vs: MachineType, vs_2: MemoryAccessKind) -> usize {
    Hasher::Combine_MachineType_MemoryAccessKind(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_MachineType_WriteBarrierKind(vs: MachineType, vs_2: WriteBarrierKind) -> usize {
    Hasher::Combine_MachineType_WriteBarrierKind(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_FunctionId_usize(vs: Runtime_FunctionId, vs_2: *const usize) -> usize {
    Hasher::Combine_FunctionId_usize(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_Flags_i32_i32(vs: ScopeInfo_Flags, vs_2: *const i32, vs_3: *const i32) -> usize {
    Hasher::Combine_Flags_i32_i32(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_CompilationDependencyKind_usize(vs: CompilationDependencyKind, vs_2: *const usize) -> usize {
    Hasher::Combine_CompilationDependencyKind_usize(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_BaseTaggedness_cf28(
    vs: BaseTaggedness,
    vs_2: *const i32,
    vs_3: *const MachineType,
    vs_4: *const ConstFieldInfo,
    vs_5: *const bool,
) -> usize {
    Hasher::Combine_BaseTaggedness_508d(vs, vs_2, vs_3, vs_4, vs_5)
}

#[inline(always)]
pub unsafe fn hash_combine_BaseTaggedness_i32_MachineType(
    vs: BaseTaggedness,
    vs_2: *const i32,
    vs_3: *const MachineType,
) -> usize {
    Hasher::Combine_BaseTaggedness_i32_MachineType(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_BigIntOperationHint_usize(vs: BigIntOperationHint, vs_2: *const usize) -> usize {
    Hasher::Combine_BigIntOperationHint_usize(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_BranchSemantics_usize_usize_i32(
    vs: BranchSemantics,
    vs_2: *const usize,
    vs_3: *const usize,
    vs_4: *const i32,
) -> usize {
    Hasher::Combine_BranchSemantics_usize_usize_i32(vs, vs_2, vs_3, vs_4)
}

#[inline(always)]
pub unsafe fn hash_combine_BranchSemantics_BranchHint(vs: BranchSemantics, vs_2: *const BranchHint) -> usize {
    Hasher::Combine_BranchSemantics_BranchHint(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_CheckFloat64HoleMode_usize(vs: CheckFloat64HoleMode, vs_2: *const usize) -> usize {
    Hasher::Combine_CheckFloat64HoleMode_usize(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_CheckForMinusZeroMode_usize(vs: CheckForMinusZeroMode, vs_2: usize) -> usize {
    Hasher::Combine_CheckForMinusZeroMode_usize(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_CheckTaggedInputMode_usize(vs: CheckTaggedInputMode, vs_2: *const usize) -> usize {
    Hasher::Combine_CheckTaggedInputMode_usize(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_GrowFastElementsMode_usize(vs: GrowFastElementsMode, vs_2: usize) -> usize {
    Hasher::Combine_GrowFastElementsMode_usize(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_MapRef_ZoneCompactSet_MapRef(
    vs: *const MapRef,
    vs_2: *const ZoneCompactSet_MapRef,
) -> usize {
    Hasher::Combine_MapRef_ZoneCompactSet_MapRef(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_MapRef_MapRef(vs: *const MapRef, vs_2: *const MapRef) -> usize {
    Hasher::Combine_MapRef_MapRef(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_MapRef_Type(vs: *const MapRef, vs_2: *const Type) -> usize {
    Hasher::Combine_MapRef_Type(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_MapRef(vs: *const MapRef) -> usize { Hasher::Combine_MapRef(vs) }

#[inline(always)]
pub unsafe fn hash_combine_MemoryAccessKind_9b2e(
    vs: MemoryAccessKind,
    vs_2: *const MachineRepresentation,
    vs_3: *const u8,
) -> usize {
    Hasher::Combine_MemoryAccessKind_e713(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_MemoryAccessKind_MachineType_u8(
    vs: MemoryAccessKind,
    vs_2: *const MachineType,
    vs_3: *const u8,
) -> usize {
    Hasher::Combine_MemoryAccessKind_MachineType_u8(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_MemoryAccessKind_4d5c(vs: MemoryAccessKind, vs_2: *const LoadTransformation) -> usize {
    Hasher::Combine_MemoryAccessKind_d60a(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_NameRef_bb53(
    vs: *const NameRef,
    vs_2: *const WeakHomomorphicFixedArrayRef,
    vs_3: *const i32,
    vs_4: *const bool,
    vs_5: *const usize,
) -> usize {
    Hasher::Combine_NameRef_f962(vs, vs_2, vs_3, vs_4, vs_5)
}

#[inline(always)]
pub unsafe fn hash_combine_NumberOperationHint_usize(vs: NumberOperationHint, vs_2: *const usize) -> usize {
    Hasher::Combine_NumberOperationHint_usize(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_TruncationKind_IdentifyZeros(vs: Truncation_TruncationKind, vs_2: IdentifyZeros) -> usize {
    Hasher::Combine_TruncationKind_IdentifyZeros(vs, vs_2)
}

#[inline(always)]
pub unsafe fn hash_combine_Type_i32(vs: Type, vs_2: i32) -> usize { Hasher::Combine_Type_i32(vs, vs_2) }

#[inline(always)]
pub unsafe fn hash_combine_NativeModule_ptr_9720(
    vs: *mut NativeModule,
    vs_2: *const i32,
    vs_3: *const *mut usize,
    vs_4: *const usize,
    vs_5: *const *mut usize,
) -> usize {
    Hasher::Combine_NativeModule_ptr_da89(vs, vs_2, vs_3, vs_4, vs_5)
}

#[inline(always)]
pub unsafe fn hash_combine_ValueType_TrapId(vs: ValueType, vs_2: TrapId) -> usize {
    Hasher::Combine_ValueType_TrapId(vs, vs_2)
}

// TODO(clemensb): Switch users to {Hasher{}.AddRange(first, last).hash()}.
#[inline(always)]
pub unsafe fn hash_range_const_i8_ptr(first: *const i8, last: *const i8) -> usize {
    (*Hasher::AddRange_const_i8_ptr(&mut Hasher::new(), first, last)).hash()
}

#[inline(always)]
pub unsafe fn hash_range___wrap_iter_const_u8_ptr(
    first: __wrap_iter_const_u8_ptr,
    last: __wrap_iter_const_u8_ptr,
) -> usize {
    (*Hasher::AddRange___wrap_iter_const_u8_ptr(&mut Hasher::new(), first, last)).hash()
}
