// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use crate::include::v8_fast_api_calls::CFunctionInfo;
use crate::include::v8_internal::TagRange;
use crate::lib::__iterator::access::{__Cr_begin_T_35_e94f3, __Cr_end_T_50_0357b};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__utility::integer_sequence::__Cr_integer_sequence_9525d;
use crate::lib::__utility::pair::pair;
use crate::lib::tuple::tuple_ValueNode_ptr_i32;
use crate::src::base::flags::Flags;
use crate::src::base::hashing::{
    Hasher, hash, hash_Flags_Flag_u32, hash_V_Word32, hash_pair_Node_ptr_usize, hash_pair_i32_i32, hash_pair_i32_i8,
    hash_pair_isize_i8, hash_value_bool, hash_value_f64, hash_value_i32, hash_value_isize, hash_value_u16,
    hash_value_u32, hash_value_u8,
};
use crate::src::base::iterator::iterator_range;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, hash_value_MachineRepresentation};
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::{
    BranchHint, ConvertReceiverMode, CreateArgumentsType, LanguageMode, hash_value, hash_value_ConvertReceiverMode,
    hash_value_CreateArgumentsType,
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
    AccessMode, MapRef, NameRef, OptionalRef, ScopeInfoRef, WeakHomomorphicFixedArrayRef,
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
    ConstFieldInfo, ElementAccess, ElementsTransition, ElementsTransitionWithMultipleSources, FastApiCallParameters,
    FieldAccess, GrowFastElementsMode, GrowFastElementsParameters, LoadDictionaryFieldParameters,
    NewArgumentsElementsParameters, NumberOperationHint, NumberOperationParameters, ObjectAccess,
    SpeculativeBigIntAsNParameters, TransitionAndStoreElementParameters, TransitionAndStoreNonNumberElementParameters,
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
use crate::src::compiler::turboshaft::index::{OpIndex, V, WordWithBits};
use crate::src::compiler::turboshaft::operations::{LoadOp_Kind, OpEffects, hash_value_OpEffects};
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
use crate::src::copies::lib::__iterator::access::{begin_iterator_range_const_bool_ptr, end_iterator_range_const_bool_ptr};
use crate::src::copies::lib::tuple::{get_0_ValueNode_ptr_i32_1094, get_1_ValueNode_ptr_i32_1094};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::objects::contexts::ContextCell_State;
use crate::src::objects::property_details::Representation_Kind;
use crate::src::objects::scope_info::ScopeInfo_Flags;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot, hash_value_BytecodeOffset};
use crate::src::wasm::canonical_types::{TypeCanonicalizer_CanonicalGroup, TypeCanonicalizer_CanonicalSingletonGroup};
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::ZoneVector;

impl Hasher {
    /// Hash a value {t} and combine its hash into this hasher's hash.
    #[inline]
    pub unsafe fn Add_bool(this: *mut Self, t: bool) -> *mut Self {
        Self::AddHash(this, hash::<bool> { _empty: 0, _of: std::marker::PhantomData }.call_bool_ref(t))
    }

    #[inline]
    pub unsafe fn base_Add_i8_i8_ref_128_09522(this: *mut Self, t: i8) -> *mut Self {
        Self::AddHash(this, hash::<i8> { _empty: 0, _of: std::marker::PhantomData }.base_call_i8_ref_const_140f4(t))
    }

    #[inline]
    pub unsafe fn Add_f64(this: *mut Self, t: f64) -> *mut Self {
        Self::AddHash(this, hash::<f64> { _empty: 0, _of: std::marker::PhantomData }.call_f64_ref(t))
    }

    #[inline]
    pub unsafe fn Add_i32(this: *mut Self, t: i32) -> *mut Self {
        Self::AddHash(this, hash::<i32> { _empty: 0, _of: std::marker::PhantomData }.call_i32_ref(t))
    }

    #[inline]
    pub unsafe fn Add_isize(this: *mut Self, t: isize) -> *mut Self {
        Self::AddHash(this, hash::<isize> { _empty: 0, _of: std::marker::PhantomData }.call_isize_ref(t))
    }

    #[inline]
    pub unsafe fn base_Add_i8_i8_ref_128_c38f9(this: *mut Self, t: i8) -> *mut Self {
        Self::AddHash(this, hash::<i8> { _empty: 0, _of: std::marker::PhantomData }.base_call_i8_ref_const_8d0f3(t))
    }

    #[inline]
    pub unsafe fn Add_u8(this: *mut Self, t: u8) -> *mut Self {
        Self::AddHash(this, hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_u8_ref(t))
    }

    #[inline]
    pub unsafe fn Add_u32(this: *mut Self, t: u32) -> *mut Self {
        Self::AddHash(this, hash::<u32> { _empty: 0, _of: std::marker::PhantomData }.call_u32_ref(t))
    }

    #[inline]
    pub unsafe fn Add_u16(this: *mut Self, t: u16) -> *mut Self {
        Self::AddHash(this, hash::<u16> { _empty: 0, _of: std::marker::PhantomData }.call_u16_ref(t))
    }

    #[inline]
    pub unsafe fn Add_AtomicMemoryOrder(this: *mut Self, t: AtomicMemoryOrder) -> *mut Self {
        Self::AddHash(this, hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_AtomicMemoryOrder_ref(t))
    }

    #[inline]
    pub unsafe fn Add_BytecodeOffset(this: *mut Self, t: BytecodeOffset) -> *mut Self {
        Self::AddHash(
            this,
            hash::<BytecodeOffset> { _empty: 0, _of: std::marker::PhantomData }.call_BytecodeOffset_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_CreateArgumentsType(this: *mut Self, t: CreateArgumentsType) -> *mut Self {
        Self::AddHash(this, hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_CreateArgumentsType_ref(t))
    }

    #[inline]
    pub unsafe fn Add_DeoptimizeReason(this: *mut Self, t: DeoptimizeReason) -> *mut Self {
        Self::AddHash(this, hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_DeoptimizeReason_ref(t))
    }

    #[inline]
    pub unsafe fn Add_FeedbackSlot(this: *mut Self, t: FeedbackSlot) -> *mut Self {
        Self::AddHash(this, hash::<FeedbackSlot> { _empty: 0, _of: std::marker::PhantomData }.call_FeedbackSlot_ref(t))
    }

    #[inline]
    pub unsafe fn Add_LanguageMode(this: *mut Self, t: LanguageMode) -> *mut Self {
        Self::AddHash(this, hash::<bool> { _empty: 0, _of: std::marker::PhantomData }.call_LanguageMode_ref(t))
    }

    #[inline]
    pub unsafe fn Add_MachineRepresentation(this: *mut Self, t: MachineRepresentation) -> *mut Self {
        Self::AddHash(this, hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_MachineRepresentation_ref(t))
    }

    #[inline]
    pub unsafe fn Add_MachineType(this: *mut Self, t: MachineType) -> *mut Self {
        Self::AddHash(this, hash::<MachineType> { _empty: 0, _of: std::marker::PhantomData }.call_MachineType_ref(t))
    }

    #[inline]
    pub unsafe fn Add_Flags(this: *mut Self, t: ScopeInfo_Flags) -> *mut Self {
        Self::AddHash(this, hash::<ScopeInfo_Flags> { _empty: 0, _of: std::marker::PhantomData }.call_Flags_ref(t))
    }

    #[inline]
    pub unsafe fn Add_TrustedPointerTagRange(this: *mut Self, t: TagRange) -> *mut Self {
        Self::AddHash(this, hash::<TagRange> { _empty: 0, _of: std::marker::PhantomData }.base_call_T_const_11a49(t))
    }

    #[inline]
    pub unsafe fn Add_ZoneCompactSet_MapRef(this: *mut Self, t: ZoneCompactSet<MapRef>) -> *mut Self {
        Self::AddHash(
            this,
            hash::<ZoneCompactSet<MapRef>> { _empty: 0, _of: std::marker::PhantomData }
                .call_ZoneCompactSet_MapRef_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_BaseTaggedness(this: *mut Self, t: BaseTaggedness) -> *mut Self {
        Self::AddHash(this, hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_BaseTaggedness_ref(t))
    }

    #[inline]
    pub unsafe fn Add_BigIntOperationHint(this: *mut Self, t: BigIntOperationHint) -> *mut Self {
        Self::AddHash(this, hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_BigIntOperationHint_ref(t))
    }

    #[inline]
    pub unsafe fn Add_CallFrequency(this: *mut Self, t: *const CallFrequency) -> *mut Self {
        Self::AddHash(
            this,
            hash::<CallFrequency> { _empty: 0, _of: std::marker::PhantomData }.call_CallFrequency_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_CheckFloat64HoleMode(this: *mut Self, t: CheckFloat64HoleMode) -> *mut Self {
        Self::AddHash(this, hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_CheckFloat64HoleMode_ref(t))
    }

    #[inline]
    pub unsafe fn Add_CheckForMinusZeroMode(this: *mut Self, t: CheckForMinusZeroMode) -> *mut Self {
        Self::AddHash(this, hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_CheckForMinusZeroMode_ref(t))
    }

    #[inline]
    pub unsafe fn Add_CheckForNull(this: *mut Self, t: CheckForNull) -> *mut Self {
        Self::AddHash(this, hash::<bool> { _empty: 0, _of: std::marker::PhantomData }.call_CheckForNull_ref(t))
    }

    #[inline]
    pub unsafe fn Add_CheckTaggedInputMode(this: *mut Self, t: CheckTaggedInputMode) -> *mut Self {
        Self::AddHash(this, hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_CheckTaggedInputMode_ref(t))
    }

    #[inline]
    pub unsafe fn Add_ConstFieldInfo(this: *mut Self, t: *const ConstFieldInfo) -> *mut Self {
        Self::AddHash(
            this,
            hash::<ConstFieldInfo> { _empty: 0, _of: std::marker::PhantomData }.call_ConstFieldInfo_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_FeedbackSource(this: *mut Self, t: *const FeedbackSource) -> *mut Self {
        Self::AddHash(
            this,
            hash::<FeedbackSource> { _empty: 0, _of: std::marker::PhantomData }.call_FeedbackSource_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_ForInMode(this: *mut Self, t: *const ForInMode) -> *mut Self {
        Self::AddHash(this, hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_ForInMode_ref(t))
    }

    #[inline]
    pub unsafe fn Add_GrowFastElementsMode(this: *mut Self, t: GrowFastElementsMode) -> *mut Self {
        Self::AddHash(this, hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_GrowFastElementsMode_ref(t))
    }

    #[inline]
    pub unsafe fn Add_LoadTransformation(this: *mut Self, t: LoadTransformation) -> *mut Self {
        Self::AddHash(this, hash::<i32> { _empty: 0, _of: std::marker::PhantomData }.call_LoadTransformation_ref(t))
    }

    #[inline]
    pub unsafe fn Add_MemoryAccessKind(this: *mut Self, t: MemoryAccessKind) -> *mut Self {
        Self::AddHash(this, hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_MemoryAccessKind_ref(t))
    }

    #[inline]
    pub unsafe fn Add_NumberOperationHint(this: *mut Self, t: NumberOperationHint) -> *mut Self {
        Self::AddHash(this, hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_NumberOperationHint_ref(t))
    }

    #[inline]
    pub unsafe fn Add_OutputFrameStateCombine(this: *mut Self, t: *const OutputFrameStateCombine) -> *mut Self {
        Self::AddHash(
            this,
            hash::<OutputFrameStateCombine> { _empty: 0, _of: std::marker::PhantomData }
                .call_OutputFrameStateCombine_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_SparseInputMask(this: *mut Self, t: *const SparseInputMask) -> *mut Self {
        Self::AddHash(
            this,
            hash::<SparseInputMask> { _empty: 0, _of: std::marker::PhantomData }.call_SparseInputMask_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_StoreRepresentation(this: *mut Self, t: StoreRepresentation) -> *mut Self {
        Self::AddHash(
            this,
            hash::<StoreRepresentation> { _empty: 0, _of: std::marker::PhantomData }.call_StoreRepresentation_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_TrapId(this: *mut Self, t: TrapId) -> *mut Self {
        Self::AddHash(this, hash::<i32> { _empty: 0, _of: std::marker::PhantomData }.call_TrapId_ref(t))
    }

    #[inline]
    pub unsafe fn Add_Truncation(this: *mut Self, t: Truncation) -> *mut Self {
        Self::AddHash(this, hash::<Truncation> { _empty: 0, _of: std::marker::PhantomData }.call_Truncation_ref(t))
    }

    #[inline]
    pub unsafe fn Add_Type(this: *mut Self, t: Type) -> *mut Self {
        Self::AddHash(this, hash::<Type> { _empty: 0, _of: std::marker::PhantomData }.call_Type_ref(t))
    }

    #[inline]
    pub unsafe fn Add_WriteBarrierKind(this: *mut Self, t: WriteBarrierKind) -> *mut Self {
        Self::AddHash(this, hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_WriteBarrierKind_ref(t))
    }

    #[inline]
    pub unsafe fn Add_CanonicalTypeIndex(this: *mut Self, t: CanonicalTypeIndex) -> *mut Self {
        Self::AddHash(
            this,
            hash::<CanonicalTypeIndex> { _empty: 0, _of: std::marker::PhantomData }.call_CanonicalTypeIndex_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_CanonicalValueType(this: *mut Self, t: CanonicalValueType) -> *mut Self {
        Self::AddHash(
            this,
            hash::<CanonicalValueType> { _empty: 0, _of: std::marker::PhantomData }.call_CanonicalValueType_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_ValueType(this: *mut Self, t: ValueType) -> *mut Self {
        Self::AddHash(this, hash::<ValueType> { _empty: 0, _of: std::marker::PhantomData }.call_ValueType_ref(t))
    }

    /// Hash a range of values and combine the hashes into this hasher's hash.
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
        mut first: __wrap_iter<*const u8>,
        last: __wrap_iter<*const u8>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_1f82b::<u8>(first, last) {
            Self::Add_u8(this, *first.op_deref());
            __wrap_iter::<*const u8>::__Cr_op_inc_9f5ff(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_u8_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*mut u8>,
        last: __wrap_iter<*mut u8>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_bc68b::<u8>(first, last) {
            Self::Add_u8(this, *first.op_deref());
            __wrap_iter::<*mut u8>::__Cr_op_inc_0be8d(&raw mut first);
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

    /// Hash a collection of values and combine the hashes into this hasher's hash.
    #[inline]
    pub unsafe fn AddRange_Vector_const_u8(this: *mut Self, collection: base_Vector_d161b<u8>) -> *mut Self {
        Self::AddRange_const_u8_ptr(
            this,
            __Cr_begin_T_35_e94f3::<u8>(collection),
            __Cr_end_T_50_0357b::<u8>(collection),
        )
    }

    #[inline]
    pub unsafe fn AddRange_Vector_const_ValueType(
        this: *mut Self,
        collection: base_Vector_d161b<ValueType>,
    ) -> *mut Self {
        Self::AddRange_const_ValueType_ptr(
            this,
            __Cr_begin_T_35_e94f3::<ValueType>(collection),
            __Cr_end_T_50_0357b::<ValueType>(collection),
        )
    }

    #[inline]
    pub unsafe fn AddRange_iterator_range_const_bool_ptr(
        this: *mut Self,
        collection: iterator_range<*const bool>,
    ) -> *mut Self {
        Self::AddRange_const_bool_ptr(
            this,
            begin_iterator_range_const_bool_ptr(collection),
            end_iterator_range_const_bool_ptr(collection),
        )
    }

    /// Hash multiple values and combine their hashes.
    #[inline]
    pub unsafe fn Combine_bool_usize_ptr_usize(ts: bool, ts_2: *mut usize, ts_3: *const usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_bool(&raw mut hasher, ts);
        Self::base_Add_T_128_32fbd::<usize>(&raw mut hasher, ts_2);
        Self::Add_usize(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_2e70(ts: *const ZoneVector<MachineType>, ts_2: *const SparseInputMask) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_02531::<ZoneVector<MachineType>>(&raw mut hasher, ts);
        Self::Add_SparseInputMask(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_const_Operator_ptr_usize(ts: *const Operator, ts_2: *const usize) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_02531::<Operator>(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_const_ArrayType_ptr_bool(ts: *const ArrayType, ts_2: *const bool) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_02531::<ArrayType>(&raw mut hasher, ts);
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
        Self::base_Add_T_128_02531::<StructType>(&raw mut hasher, *ts_2);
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
        Self::base_Add_T_128_d0915(&raw mut hasher, *ts_3);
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
    pub unsafe fn Combine_i32_TrustedPointerTagRange(ts: i32, ts_2: *const TagRange) -> usize {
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
        Self::base_Add_T_128_d4607(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_u8_MapRef_MapRef(ts: u8, ts_2: *const MapRef, ts_3: *const MapRef) -> usize {
        let mut hasher = Self::new();
        Self::Add_u8(&raw mut hasher, ts);
        Self::base_Add_T_128_4464b::<MapRef>(&raw mut hasher, ts_2);
        Self::base_Add_T_128_4464b::<MapRef>(&raw mut hasher, ts_3);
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
    pub unsafe fn Combine_u32_a431(ts: u32, ts_2: *const *const ZoneVector<MachineType>) -> usize {
        let mut hasher = Self::new();
        Self::Add_u32(&raw mut hasher, ts);
        Self::base_Add_T_128_02531::<ZoneVector<MachineType>>(&raw mut hasher, *ts_2);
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
        Self::base_Add_T_128_d0915(&raw mut hasher, *ts_3);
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
        Self::base_Add_T_128_32fbd::<usize>(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, *ts_2);
        Self::Add_i32(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_ptr_usize_ptr_usize(
        ts: *mut usize,
        ts_2: *const *mut usize,
        ts_3: *const usize,
    ) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_32fbd::<usize>(&raw mut hasher, ts);
        Self::base_Add_T_128_32fbd::<usize>(&raw mut hasher, *ts_2);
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
        Self::base_Add_T_128_32fbd::<usize>(&raw mut hasher, ts);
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
        Self::base_Add_T_128_32fbd::<usize>(&raw mut hasher, ts);
        Self::Add_LanguageMode(&raw mut hasher, *ts_2);
        Self::Add_usize(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_ptr_FeedbackSource(ts: *mut usize, ts_2: *const FeedbackSource) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_32fbd::<usize>(&raw mut hasher, ts);
        Self::Add_FeedbackSource(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_ptr(ts: *mut usize) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_32fbd::<usize>(&raw mut hasher, ts);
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
        Self::base_Add_T_128_02531::<CFunctionInfo>(&raw mut hasher, *ts_2);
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
        Self::base_Add_T_128_d4607(&raw mut hasher, *ts_3);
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
        Self::base_Add_T_128_d4607(&raw mut hasher, *ts_3);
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
        Self::base_Add_T_128_32fbd::<usize>(&raw mut hasher, *ts_2);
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
        Self::base_Add_T_128_d0915(&raw mut hasher, *ts_3);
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
        Self::base_Add_T_128_32fbd::<CallDescriptor>(&raw mut hasher, *ts_3);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_usize_CheckBoundsFlags(ts: usize, ts_2: *const Flags<u8, u8>) -> usize {
        let mut hasher = Self::new();
        Self::Add_usize(&raw mut hasher, ts);
        Self::base_Add_T_128_b4525(&raw mut hasher, *ts_2);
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
        Self::base_Add_T_128_23c47(&raw mut hasher, *ts_2);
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
        Self::base_Add_T_128_4464b::<NameRef>(&raw mut hasher, ts_2);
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
    pub unsafe fn Combine_CheckMapsFlags_e1c7(ts: Flags<u8, u8>, ts_2: ZoneCompactSet<MapRef>, ts_3: usize) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_b4525(&raw mut hasher, ts);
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
        Self::base_Add_T_128_32fbd::<usize>(&raw mut hasher, ts_2);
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
        Self::base_Add_T_128_d0915(&raw mut hasher, ts_2);
        Self::base_Add_T_128_23c47(&raw mut hasher, ts_3);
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
        Self::base_Add_T_128_d0915(&raw mut hasher, ts_3);
        Self::Add_FeedbackSource(&raw mut hasher, ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_MachineRepresentation_Type(ts: MachineRepresentation, ts_2: Type) -> usize {
        let mut hasher = Self::new();
        Self::Add_MachineRepresentation(&raw mut hasher, ts);
        Self::Add_Type(&raw mut hasher, ts_2);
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
        Self::base_Add_T_128_23c47(&raw mut hasher, ts);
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
        Self::base_Add_T_128_d4607(&raw mut hasher, ts);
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
        Self::base_Add_T_128_23c47(&raw mut hasher, ts);
        Self::Add_usize(&raw mut hasher, *ts_2);
        Self::Add_usize(&raw mut hasher, *ts_3);
        Self::Add_i32(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_BranchSemantics_BranchHint(ts: BranchSemantics, ts_2: *const BranchHint) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_23c47(&raw mut hasher, ts);
        Self::base_Add_T_128_d0915(&raw mut hasher, *ts_2);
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
    pub unsafe fn Combine_MapRef_ZoneCompactSet_MapRef(
        ts: *const MapRef,
        ts_2: *const ZoneCompactSet<MapRef>,
    ) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_4464b::<MapRef>(&raw mut hasher, ts);
        Self::Add_ZoneCompactSet_MapRef(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_MapRef_MapRef(ts: *const MapRef, ts_2: *const MapRef) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_4464b::<MapRef>(&raw mut hasher, ts);
        Self::base_Add_T_128_4464b::<MapRef>(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_MapRef_Type(ts: *const MapRef, ts_2: *const Type) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_4464b::<MapRef>(&raw mut hasher, ts);
        Self::Add_Type(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_MapRef(ts: *const MapRef) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_4464b::<MapRef>(&raw mut hasher, ts);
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
        Self::base_Add_T_128_4464b::<NameRef>(&raw mut hasher, ts);
        Self::base_Add_T_128_4464b::<WeakHomomorphicFixedArrayRef>(&raw mut hasher, ts_2);
        Self::Add_i32(&raw mut hasher, *ts_3);
        Self::Add_bool(&raw mut hasher, *ts_4);
        Self::Add_usize(&raw mut hasher, *ts_5);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_Node_ptr_usize(ts: *mut Node, ts_2: *const usize) -> usize {
        let mut hasher = Self::new();
        Self::base_Add_T_128_32fbd::<Node>(&raw mut hasher, ts);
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
        Self::base_Add_T_128_d0915(&raw mut hasher, ts);
        Self::base_Add_T_128_d0915(&raw mut hasher, ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_Type_i32(ts: Type, ts_2: i32) -> usize {
        let mut hasher = Self::new();
        Self::Add_Type(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, ts_2);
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
        Self::base_Add_T_128_32fbd::<NativeModule>(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, *ts_2);
        Self::base_Add_T_128_32fbd::<usize>(&raw mut hasher, *ts_3);
        Self::Add_usize(&raw mut hasher, *ts_4);
        Self::base_Add_T_128_32fbd::<usize>(&raw mut hasher, *ts_5);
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
pub unsafe fn hash_value_i32_i8(v: *const pair<i32, i8>) -> usize {
    Hasher::Combine_i32_i8((*v).first, &raw const (*v).second)
}

#[inline(always)]
pub unsafe fn hash_value_i32_i32(v: *const pair<i32, i32>) -> usize {
    Hasher::Combine_i32_i32((*v).first, &raw const (*v).second)
}

#[inline(always)]
pub unsafe fn hash_value_isize_i8(v: *const pair<isize, i8>) -> usize {
    Hasher::Combine_isize_i8((*v).first, &raw const (*v).second)
}

#[inline(always)]
pub unsafe fn hash_value_Node_ptr_usize(v: *const pair<*mut Node, usize>) -> usize {
    Hasher::Combine_Node_ptr_usize((*v).first, &raw const (*v).second)
}

#[inline(always)]
pub unsafe fn hash_value_990a(v: *const pair<StoreRepresentation, StoreRepresentation>) -> usize {
    Hasher::Combine_4ad5((*v).first, &raw const (*v).second)
}

#[inline(always)]
pub unsafe fn hash_value_impl_ValueNode_ptr_i32_0_1(
    v: *const tuple_ValueNode_ptr_i32,
    p2: __Cr_integer_sequence_9525d<usize>,
) -> usize {
    Hasher::Combine_i32_ref::<ValueNode>(*get_0_ValueNode_ptr_i32_1094(v), get_1_ValueNode_ptr_i32_1094(v))
}

#[inline(always)]
pub unsafe fn hash_value_ValueNode_ptr_i32(v: *const tuple_ValueNode_ptr_i32) -> usize {
    hash_value_impl_ValueNode_ptr_i32_0_1(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

#[inline(always)]
pub unsafe fn hash_value_CheckForNull(v: CheckForNull) -> usize { hash_value_bool(v) }

/// Provide a hash_value function for each T with a hash_value member function.
#[inline(always)]
pub unsafe fn hash_value_Float64(v: Float64) -> usize { v.hash_value() }

#[inline(always)]
pub unsafe fn hash_value_OptionalMapRef(v: OptionalRef<MapRef>) -> usize { v.hash_value() }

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

impl hash<bool> {
    #[inline(always)]
    pub unsafe fn call_bool_ref(self, v: bool) -> usize { hash_value_bool(v) }

    #[inline(always)]
    pub unsafe fn call_LanguageMode_ref(self, v: LanguageMode) -> usize { hash_value(v) }

    #[inline(always)]
    pub unsafe fn call_CheckForNull_ref(self, v: CheckForNull) -> usize { hash_value_CheckForNull(v) }
}

impl hash<i8> {
    #[inline(always)]
    pub unsafe fn base_call_i8_ref_const_140f4(self, v: i8) -> usize { hash_value_i32(v as i32) }

    #[inline(always)]
    pub unsafe fn base_call_i8_ref_const_8d0f3(self, v: i8) -> usize { crate::src::base::hashing::hash_value(v) }
}

impl hash<f64> {
    #[inline(always)]
    pub unsafe fn call_f64_ref(self, v: f64) -> usize { hash_value_f64(v) }
}

impl hash<i32> {
    #[inline(always)]
    pub unsafe fn call_i32_ref(self, v: i32) -> usize { hash_value_i32(v) }

    #[inline(always)]
    pub unsafe fn call_LoadTransformation_ref(self, v: LoadTransformation) -> usize { hash_value_LoadTransformation(v) }

    #[inline(always)]
    pub unsafe fn call_ShiftKind_ref(self, v: ShiftKind) -> usize {
        crate::src::compiler::machine_operator::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_TrapId_ref(self, v: TrapId) -> usize { crate::src::compiler::common_operator::hash_value(v) }

    #[inline(always)]
    pub unsafe fn call_TruncateKind_ref(self, v: TruncateKind) -> usize { hash_value_TruncateKind(v) }
}

impl hash<isize> {
    #[inline(always)]
    pub unsafe fn call_isize_ref(self, v: isize) -> usize { hash_value_isize(v) }
}

impl hash_pair_i32_i8 {
    #[inline(always)]
    pub unsafe fn call_pair_i32_i8_ref(self, v: *const pair<i32, i8>) -> usize { hash_value_i32_i8(v) }
}

impl hash_pair_i32_i32 {
    #[inline(always)]
    pub unsafe fn call_pair_i32_i32_ref(self, v: *const pair<i32, i32>) -> usize { hash_value_i32_i32(v) }
}

impl hash_pair_isize_i8 {
    #[inline(always)]
    pub unsafe fn call_pair_isize_i8_ref(self, v: *const pair<isize, i8>) -> usize { hash_value_isize_i8(v) }
}

impl hash_pair_Node_ptr_usize {
    #[inline(always)]
    pub unsafe fn call_pair_Node_ptr_usize_ref(self, v: *const pair<*mut Node, usize>) -> usize {
        hash_value_Node_ptr_usize(v)
    }
}

impl hash<tuple_ValueNode_ptr_i32> {
    #[inline(always)]
    pub unsafe fn call_tuple_ValueNode_ptr_i32_ref(self, v: *const tuple_ValueNode_ptr_i32) -> usize {
        hash_value_ValueNode_ptr_i32(v)
    }
}

impl hash<u8> {
    #[inline(always)]
    pub unsafe fn call_u8_ref(self, v: u8) -> usize { hash_value_u8(v) }

    #[inline(always)]
    pub unsafe fn call_AtomicMemoryOrder_ref(self, v: AtomicMemoryOrder) -> usize {
        crate::src::codegen::atomic_memory_order::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_CreateArgumentsType_ref(self, v: CreateArgumentsType) -> usize {
        hash_value_CreateArgumentsType(v)
    }

    #[inline(always)]
    pub unsafe fn call_DeoptimizeReason_ref(self, v: DeoptimizeReason) -> usize {
        crate::src::deoptimizer::deoptimize_reason::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_MachineRepresentation_ref(self, v: MachineRepresentation) -> usize {
        hash_value_MachineRepresentation(v)
    }

    #[inline(always)]
    pub unsafe fn call_BaseTaggedness_ref(self, v: BaseTaggedness) -> usize {
        crate::src::compiler::simplified_operator::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_BigIntOperationHint_ref(self, v: BigIntOperationHint) -> usize {
        hash_value_BigIntOperationHint(v)
    }

    #[inline(always)]
    pub unsafe fn call_CheckFloat64HoleMode_ref(self, v: CheckFloat64HoleMode) -> usize {
        hash_value_CheckFloat64HoleMode(v)
    }

    #[inline(always)]
    pub unsafe fn call_CheckForMinusZeroMode_ref(self, v: CheckForMinusZeroMode) -> usize {
        hash_value_CheckForMinusZeroMode(v)
    }

    #[inline(always)]
    pub unsafe fn call_CheckTaggedInputMode_ref(self, v: CheckTaggedInputMode) -> usize {
        hash_value_CheckTaggedInputMode(v)
    }

    #[inline(always)]
    pub unsafe fn call_ForInMode_ref(self, v: *const ForInMode) -> usize { hash_value_ForInMode_ref(v) }

    #[inline(always)]
    pub unsafe fn call_GrowFastElementsMode_ref(self, v: GrowFastElementsMode) -> usize {
        hash_value_GrowFastElementsMode(v)
    }

    #[inline(always)]
    pub unsafe fn call_MemoryAccessKind_ref(self, v: MemoryAccessKind) -> usize { hash_value_MemoryAccessKind(v) }

    #[inline(always)]
    pub unsafe fn call_NumberOperationHint_ref(self, v: NumberOperationHint) -> usize {
        hash_value_NumberOperationHint(v)
    }

    #[inline(always)]
    pub unsafe fn call_RegionObservability_ref(self, v: RegionObservability) -> usize {
        hash_value_RegionObservability(v)
    }

    #[inline(always)]
    pub unsafe fn call_StackCheckKind_ref(self, v: StackCheckKind) -> usize {
        crate::src::compiler::globals::hash_value(v)
    }

    #[inline(always)]
    pub unsafe fn call_ToObjectMode_ref(self, v: ToObjectMode) -> usize { hash_value_ToObjectMode(v) }

    #[inline(always)]
    pub unsafe fn call_WriteBarrierKind_ref(self, v: WriteBarrierKind) -> usize {
        crate::src::compiler::write_barrier_kind::hash_value(v)
    }
}

impl hash<u32> {
    #[inline(always)]
    pub unsafe fn call_u32_ref(self, v: u32) -> usize { hash_value_u32(v) }

    #[inline(always)]
    pub unsafe fn call_ConvertReceiverMode_ref(self, v: ConvertReceiverMode) -> usize {
        hash_value_ConvertReceiverMode(v)
    }
}

impl hash<u16> {
    #[inline(always)]
    pub unsafe fn call_u16_ref(self, v: u16) -> usize { hash_value_u16(v) }
}

impl hash_Flags_Flag_u32 {
    #[inline(always)]
    pub unsafe fn call_Flags_Flag_u32_ref(self, v: Flags<u32, u32>) -> usize {
        crate::src::copies::base::flags::hash_value(v)
    }
}

impl hash<BytecodeOffset> {
    #[inline(always)]
    pub unsafe fn call_BytecodeOffset_ref(self, v: BytecodeOffset) -> usize { hash_value_BytecodeOffset(v) }
}

impl hash<ExternalReference> {
    #[inline(always)]
    pub unsafe fn call_ExternalReference_ref(self, v: ExternalReference) -> usize {
        crate::src::codegen::external_reference::hash_value(v)
    }
}

impl hash<FeedbackSlot> {
    #[inline(always)]
    pub unsafe fn call_FeedbackSlot_ref(self, v: FeedbackSlot) -> usize { crate::src::utils::utils::hash_value(v) }
}

impl hash<Float64> {
    #[inline(always)]
    pub unsafe fn call_Float64_ref(self, v: Float64) -> usize { hash_value_Float64(v) }
}

impl hash<MachineType> {
    #[inline(always)]
    pub unsafe fn call_MachineType_ref(self, v: MachineType) -> usize {
        crate::src::codegen::machine_type::hash_value(v)
    }
}

impl hash<ScopeInfo_Flags> {
    #[inline(always)]
    pub unsafe fn call_Flags_ref(self, v: ScopeInfo_Flags) -> usize { hash_value_u32(v.base.to_u32()) }
}

impl hash<Signature<ValueType>> {
    #[inline(always)]
    pub unsafe fn call_FunctionSig_ref(self, v: *const Signature<ValueType>) -> usize {
        crate::src::codegen::signature::hash_value_ValueType(v)
    }
}

impl hash<ZoneCompactSet<MapRef>> {
    #[inline(always)]
    pub unsafe fn call_ZoneCompactSet_MapRef_ref(self, v: ZoneCompactSet<MapRef>) -> usize {
        crate::src::zone::zone_compact_set::hash_value(v)
    }
}

impl hash<TransitionAndStoreElementParameters> {
    #[inline(always)]
    pub unsafe fn call_TransitionAndStoreElementParameters_ref(self, v: TransitionAndStoreElementParameters) -> usize {
        hash_value_TransitionAndStoreElementParameters(v)
    }
}

impl hash<TransitionAndStoreNonNumberElementParameters> {
    #[inline(always)]
    pub unsafe fn call_TransitionAndStoreNonNumberElementParameters_ref(
        self,
        v: TransitionAndStoreNonNumberElementParameters,
    ) -> usize {
        hash_value_TransitionAndStoreNonNumberElementParameters(v)
    }
}

impl hash<TransitionAndStoreNumberElementParameters> {
    #[inline(always)]
    pub unsafe fn call_TransitionAndStoreNumberElementParameters_ref(
        self,
        v: TransitionAndStoreNumberElementParameters,
    ) -> usize {
        hash_value_TransitionAndStoreNumberElementParameters(v)
    }
}

impl hash<AllocateParameters> {
    #[inline(always)]
    pub unsafe fn call_AllocateParameters_ref(self, v: AllocateParameters) -> usize { hash_value_AllocateParameters(v) }
}

impl hash<AssertNotNullParameters> {
    #[inline(always)]
    pub unsafe fn call_AssertNotNullParameters_ref(self, v: *const AssertNotNullParameters) -> usize {
        hash_value_AssertNotNullParameters_ref(v)
    }
}

impl hash<AssertParameters> {
    #[inline(always)]
    pub unsafe fn call_AssertParameters_ref(self, v: *const AssertParameters) -> usize {
        hash_value_AssertParameters_ref(v)
    }
}

impl hash<AtomicLoadParameters> {
    #[inline(always)]
    pub unsafe fn call_AtomicLoadParameters_ref(self, v: AtomicLoadParameters) -> usize {
        hash_value_AtomicLoadParameters(v)
    }
}

impl hash<AtomicOpParameters> {
    #[inline(always)]
    pub unsafe fn call_AtomicOpParameters_ref(self, v: AtomicOpParameters) -> usize { hash_value_AtomicOpParameters(v) }
}

impl hash<AtomicStoreParameters> {
    #[inline(always)]
    pub unsafe fn call_AtomicStoreParameters_ref(self, v: AtomicStoreParameters) -> usize {
        hash_value_AtomicStoreParameters(v)
    }
}

impl hash<BigIntOperationParameters> {
    #[inline(always)]
    pub unsafe fn call_BigIntOperationParameters_ref(self, v: *const BigIntOperationParameters) -> usize {
        hash_value_BigIntOperationParameters_ref(v)
    }
}

impl hash<BranchParameters> {
    #[inline(always)]
    pub unsafe fn call_BranchParameters_ref(self, v: *const BranchParameters) -> usize {
        hash_value_BranchParameters_ref(v)
    }
}

impl hash<CallForwardVarargsParameters> {
    #[inline(always)]
    pub unsafe fn call_CallForwardVarargsParameters_ref(self, v: CallForwardVarargsParameters) -> usize {
        hash_value_CallForwardVarargsParameters_ref(v)
    }
}

impl hash<CallFrequency> {
    #[inline(always)]
    pub unsafe fn call_CallFrequency_ref(self, v: *const CallFrequency) -> usize { hash_value_CallFrequency_ref(v) }
}

impl hash<CallParameters> {
    #[inline(always)]
    pub unsafe fn call_CallParameters_ref(self, v: *const CallParameters) -> usize { hash_value_CallParameters_ref(v) }
}

impl hash<CallRuntimeParameters> {
    #[inline(always)]
    pub unsafe fn call_CallRuntimeParameters_ref(self, v: *const CallRuntimeParameters) -> usize {
        hash_value_CallRuntimeParameters_ref(v)
    }
}

impl hash<CheckBoundsParameters> {
    #[inline(always)]
    pub unsafe fn call_CheckBoundsParameters_ref(self, v: *const CheckBoundsParameters) -> usize {
        hash_value_CheckBoundsParameters_ref(v)
    }
}

impl hash<CheckFloat64HoleParameters> {
    #[inline(always)]
    pub unsafe fn call_CheckFloat64HoleParameters_ref(self, v: *const CheckFloat64HoleParameters) -> usize {
        hash_value_CheckFloat64HoleParameters_ref(v)
    }
}

impl hash<CheckHomomorphicParameters> {
    #[inline(always)]
    pub unsafe fn call_CheckHomomorphicParameters_ref(self, v: *const CheckHomomorphicParameters) -> usize {
        hash_value_CheckHomomorphicParameters_ref(v)
    }
}

impl hash<CheckIfParameters> {
    #[inline(always)]
    pub unsafe fn call_CheckIfParameters_ref(self, v: *const CheckIfParameters) -> usize {
        hash_value_CheckIfParameters_ref(v)
    }
}

impl hash<CheckMapsParameters> {
    #[inline(always)]
    pub unsafe fn call_CheckMapsParameters_ref(self, v: *const CheckMapsParameters) -> usize {
        hash_value_CheckMapsParameters_ref(v)
    }
}

impl hash<CheckMinusZeroParameters> {
    #[inline(always)]
    pub unsafe fn call_CheckMinusZeroParameters_ref(self, v: *const CheckMinusZeroParameters) -> usize {
        hash_value_CheckMinusZeroParameters_ref(v)
    }
}

impl hash<CheckParameters> {
    #[inline(always)]
    pub unsafe fn call_CheckParameters_ref(self, v: *const CheckParameters) -> usize {
        hash_value_CheckParameters_ref(v)
    }
}

impl hash<CheckTaggedInputParameters> {
    #[inline(always)]
    pub unsafe fn call_CheckTaggedInputParameters_ref(self, v: *const CheckTaggedInputParameters) -> usize {
        hash_value_CheckTaggedInputParameters_ref(v)
    }
}

impl hash<CloneObjectParameters> {
    #[inline(always)]
    pub unsafe fn call_CloneObjectParameters_ref(self, v: *const CloneObjectParameters) -> usize {
        hash_value_CloneObjectParameters_ref(v)
    }
}

impl hash<ConstFieldInfo> {
    #[inline(always)]
    pub unsafe fn call_ConstFieldInfo_ref(self, v: *const ConstFieldInfo) -> usize { hash_value_ConstFieldInfo_ref(v) }
}

impl hash<ConstructForwardVarargsParameters> {
    #[inline(always)]
    pub unsafe fn call_ConstructForwardVarargsParameters_ref(self, v: ConstructForwardVarargsParameters) -> usize {
        hash_value_ConstructForwardVarargsParameters_ref(v)
    }
}

impl hash<ConstructParameters> {
    #[inline(always)]
    pub unsafe fn call_ConstructParameters_ref(self, v: *const ConstructParameters) -> usize {
        hash_value_ConstructParameters_ref(v)
    }
}

impl hash<ContextAccess> {
    #[inline(always)]
    pub unsafe fn call_ContextAccess_ref(self, v: *const ContextAccess) -> usize { hash_value_ContextAccess_ref(v) }
}

impl hash<CreateArrayIteratorParameters> {
    #[inline(always)]
    pub unsafe fn call_CreateArrayIteratorParameters_ref(self, v: *const CreateArrayIteratorParameters) -> usize {
        hash_value_CreateArrayIteratorParameters_ref(v)
    }
}

impl hash<CreateArrayParameters> {
    #[inline(always)]
    pub unsafe fn call_CreateArrayParameters_ref(self, v: *const CreateArrayParameters) -> usize {
        hash_value_CreateArrayParameters_ref(v)
    }
}

impl hash<CreateBoundFunctionParameters> {
    #[inline(always)]
    pub unsafe fn call_CreateBoundFunctionParameters_ref(self, v: *const CreateBoundFunctionParameters) -> usize {
        hash_value_CreateBoundFunctionParameters_ref(v)
    }
}

impl hash<CreateCollectionIteratorParameters> {
    #[inline(always)]
    pub unsafe fn call_CreateCollectionIteratorParameters_ref(
        self,
        v: *const CreateCollectionIteratorParameters,
    ) -> usize {
        hash_value_CreateCollectionIteratorParameters_ref(v)
    }
}

impl hash<CreateFunctionContextParameters> {
    #[inline(always)]
    pub unsafe fn call_CreateFunctionContextParameters_ref(self, v: *const CreateFunctionContextParameters) -> usize {
        hash_value_CreateFunctionContextParameters_ref(v)
    }
}

impl hash<CreateGeneratorObjectParameters> {
    #[inline(always)]
    pub unsafe fn call_CreateGeneratorObjectParameters_ref(self, v: *const CreateGeneratorObjectParameters) -> usize {
        hash_value_CreateGeneratorObjectParameters_ref(v)
    }
}

impl hash<CreateLiteralParameters> {
    #[inline(always)]
    pub unsafe fn call_CreateLiteralParameters_ref(self, v: *const CreateLiteralParameters) -> usize {
        hash_value_CreateLiteralParameters_ref(v)
    }
}

impl hash<DefineNamedOwnPropertyParameters> {
    #[inline(always)]
    pub unsafe fn call_DefineNamedOwnPropertyParameters_ref(self, v: *const DefineNamedOwnPropertyParameters) -> usize {
        hash_value_DefineNamedOwnPropertyParameters_ref(v)
    }
}

impl hash<DeoptimizeParameters> {
    #[inline(always)]
    pub unsafe fn call_DeoptimizeParameters_ref(self, v: *const DeoptimizeParameters) -> usize {
        hash_value_DeoptimizeParameters(*v)
    }
}

impl hash<ElementAccess> {
    #[inline(always)]
    pub unsafe fn call_ElementAccess_ref(self, v: *const ElementAccess) -> usize { hash_value_ElementAccess_ref(v) }
}

impl hash<ElementsTransition> {
    #[inline(always)]
    pub unsafe fn call_ElementsTransition_ref(self, v: *const ElementsTransition) -> usize {
        hash_value_ElementsTransition(*v)
    }
}

impl hash<ElementsTransitionWithMultipleSources> {
    #[inline(always)]
    pub unsafe fn call_ElementsTransitionWithMultipleSources_ref(
        self,
        v: *const ElementsTransitionWithMultipleSources,
    ) -> usize {
        hash_value_ElementsTransitionWithMultipleSources(*v)
    }
}

impl hash<EmbeddedHintParameter> {
    #[inline(always)]
    pub unsafe fn call_EmbeddedHintParameter_ref(self, v: *const EmbeddedHintParameter) -> usize {
        hash_value_EmbeddedHintParameter_ref(v)
    }
}

impl hash<ExitMachineGraphParameters> {
    #[inline(always)]
    pub unsafe fn call_ExitMachineGraphParameters_ref(self, v: *const ExitMachineGraphParameters) -> usize {
        hash_value_ExitMachineGraphParameters_ref(v)
    }
}

impl hash<FastApiCallParameters> {
    #[inline(always)]
    pub unsafe fn call_FastApiCallParameters_ref(self, v: *const FastApiCallParameters) -> usize {
        hash_value_FastApiCallParameters_ref(v)
    }
}

impl hash<FeedbackParameter> {
    #[inline(always)]
    pub unsafe fn call_FeedbackParameter_ref(self, v: *const FeedbackParameter) -> usize {
        hash_value_FeedbackParameter_ref(v)
    }
}

impl hash<FeedbackSource> {
    #[inline(always)]
    pub unsafe fn call_FeedbackSource_ref(self, v: *const FeedbackSource) -> usize {
        crate::src::compiler::feedback_source::hash_value(v)
    }
}

impl hash<FieldAccess> {
    #[inline(always)]
    pub unsafe fn call_FieldAccess_ref(self, v: *const FieldAccess) -> usize { hash_value_FieldAccess_ref(v) }
}

impl hash<ForInParameters> {
    #[inline(always)]
    pub unsafe fn call_ForInParameters_ref(self, v: *const ForInParameters) -> usize {
        hash_value_ForInParameters_ref(v)
    }
}

impl hash<ForOfNextParameters> {
    #[inline(always)]
    pub unsafe fn call_ForOfNextParameters_ref(self, v: *const ForOfNextParameters) -> usize {
        hash_value_ForOfNextParameters_ref(v)
    }
}

impl hash<FrameStateInfo> {
    #[inline(always)]
    pub unsafe fn call_FrameStateInfo_ref(self, v: *const FrameStateInfo) -> usize {
        crate::src::compiler::frame_states::hash_value(v)
    }
}

impl hash<GetIteratorParameters> {
    #[inline(always)]
    pub unsafe fn call_GetIteratorParameters_ref(self, v: *const GetIteratorParameters) -> usize {
        hash_value_GetIteratorParameters_ref(v)
    }
}

impl hash<GetTemplateObjectParameters> {
    #[inline(always)]
    pub unsafe fn call_GetTemplateObjectParameters_ref(self, v: *const GetTemplateObjectParameters) -> usize {
        hash_value_GetTemplateObjectParameters_ref(v)
    }
}

impl hash<GrowFastElementsParameters> {
    #[inline(always)]
    pub unsafe fn call_GrowFastElementsParameters_ref(self, v: *const GrowFastElementsParameters) -> usize {
        hash_value_GrowFastElementsParameters_ref(v)
    }
}

impl hash<IfValueParameters> {
    #[inline(always)]
    pub unsafe fn call_IfValueParameters_ref(self, v: *const IfValueParameters) -> usize {
        hash_value_IfValueParameters_ref(v)
    }
}

impl hash<JSWasmCallParameters> {
    #[inline(always)]
    pub unsafe fn call_JSWasmCallParameters_ref(self, v: *const JSWasmCallParameters) -> usize {
        hash_value_JSWasmCallParameters_ref(v)
    }
}

impl hash<LoadDictionaryFieldParameters> {
    #[inline(always)]
    pub unsafe fn call_LoadDictionaryFieldParameters_ref(self, v: *const LoadDictionaryFieldParameters) -> usize {
        hash_value_LoadDictionaryFieldParameters_ref(v)
    }
}

impl hash<LoadGlobalParameters> {
    #[inline(always)]
    pub unsafe fn call_LoadGlobalParameters_ref(self, v: *const LoadGlobalParameters) -> usize {
        hash_value_LoadGlobalParameters_ref(v)
    }
}

impl hash<LoadLaneParameters> {
    #[inline(always)]
    pub unsafe fn call_LoadLaneParameters_ref(self, v: LoadLaneParameters) -> usize { hash_value_LoadLaneParameters(v) }
}

impl hash<LoadTransformParameters> {
    #[inline(always)]
    pub unsafe fn call_LoadTransformParameters_ref(self, v: LoadTransformParameters) -> usize {
        hash_value_LoadTransformParameters(v)
    }
}

impl hash<LoadTrustedPointerParameters> {
    #[inline(always)]
    pub unsafe fn call_LoadTrustedPointerParameters_ref(self, v: *const LoadTrustedPointerParameters) -> usize {
        hash_value_LoadTrustedPointerParameters_ref(v)
    }
}

impl hash<NamedAccess> {
    #[inline(always)]
    pub unsafe fn call_NamedAccess_ref(self, v: *const NamedAccess) -> usize { hash_value_NamedAccess_ref(v) }
}

impl hash<NewArgumentsElementsParameters> {
    #[inline(always)]
    pub unsafe fn call_NewArgumentsElementsParameters_ref(self, v: *const NewArgumentsElementsParameters) -> usize {
        hash_value_NewArgumentsElementsParameters_ref(v)
    }
}

impl hash<NumberOperationParameters> {
    #[inline(always)]
    pub unsafe fn call_NumberOperationParameters_ref(self, v: *const NumberOperationParameters) -> usize {
        hash_value_NumberOperationParameters_ref(v)
    }
}

impl hash<ObjectAccess> {
    #[inline(always)]
    pub unsafe fn call_ObjectAccess_ref(self, v: *const ObjectAccess) -> usize { hash_value_ObjectAccess_ref(v) }
}

impl hash<ObjectStateInfo> {
    #[inline(always)]
    pub unsafe fn call_ObjectStateInfo_ref(self, v: *const ObjectStateInfo) -> usize {
        hash_value_ObjectStateInfo_ref(v)
    }
}

impl hash<OutputFrameStateCombine> {
    #[inline(always)]
    pub unsafe fn call_OutputFrameStateCombine_ref(self, v: *const OutputFrameStateCombine) -> usize {
        hash_value_OutputFrameStateCombine_ref(v)
    }
}

impl hash<ParameterInfo> {
    #[inline(always)]
    pub unsafe fn call_ParameterInfo_ref(self, v: *const ParameterInfo) -> usize { hash_value_ParameterInfo_ref(v) }
}

impl hash<PropertyAccess> {
    #[inline(always)]
    pub unsafe fn call_PropertyAccess_ref(self, v: *const PropertyAccess) -> usize { hash_value_PropertyAccess_ref(v) }
}

impl hash<RelocatablePtrConstantInfo> {
    #[inline(always)]
    pub unsafe fn call_RelocatablePtrConstantInfo_ref(self, v: *const RelocatablePtrConstantInfo) -> usize {
        hash_value_RelocatablePtrConstantInfo_ref(v)
    }
}

impl hash<SLVerifierHintParameters> {
    #[inline(always)]
    pub unsafe fn call_SLVerifierHintParameters_ref(self, v: *const SLVerifierHintParameters) -> usize {
        hash_value_SLVerifierHintParameters_ref(v)
    }
}

impl hash<ScopeInfoRef> {
    #[inline(always)]
    pub unsafe fn call_ScopeInfoRef_ref(self, v: ScopeInfoRef) -> usize {
        crate::src::compiler::js_operator::hash_value(v)
    }
}

impl hash<SelectParameters> {
    #[inline(always)]
    pub unsafe fn call_SelectParameters_ref(self, v: *const SelectParameters) -> usize {
        hash_value_SelectParameters_ref(v)
    }
}

impl hash<SetPrototypePropertiesParameters> {
    #[inline(always)]
    pub unsafe fn call_SetPrototypePropertiesParameters_ref(self, v: *const SetPrototypePropertiesParameters) -> usize {
        hash_value_SetPrototypePropertiesParameters_ref(v)
    }
}

impl hash<S128ImmediateParameter> {
    #[inline(always)]
    pub unsafe fn call_S128ImmediateParameter_ref(self, v: *const S128ImmediateParameter) -> usize { hash_value_16(v) }
}

impl hash<SparseInputMask> {
    #[inline(always)]
    pub unsafe fn call_SparseInputMask_ref(self, v: *const SparseInputMask) -> usize {
        hash_value_SparseInputMask_ref(v)
    }
}

impl hash<SpeculativeBigIntAsNParameters> {
    #[inline(always)]
    pub unsafe fn call_SpeculativeBigIntAsNParameters_ref(self, v: *const SpeculativeBigIntAsNParameters) -> usize {
        hash_value_SpeculativeBigIntAsNParameters_ref(v)
    }
}

impl hash<StackSlotRepresentation> {
    #[inline(always)]
    pub unsafe fn call_StackSlotRepresentation_ref(self, v: StackSlotRepresentation) -> usize {
        hash_value_StackSlotRepresentation(v)
    }
}

impl hash<StoreGlobalParameters> {
    #[inline(always)]
    pub unsafe fn call_StoreGlobalParameters_ref(self, v: *const StoreGlobalParameters) -> usize {
        hash_value_StoreGlobalParameters_ref(v)
    }
}

impl hash<StoreLaneParameters> {
    #[inline(always)]
    pub unsafe fn call_StoreLaneParameters_ref(self, v: StoreLaneParameters) -> usize {
        hash_value_StoreLaneParameters(v)
    }
}

impl hash<StorePairRepresentation> {
    #[inline(always)]
    pub unsafe fn call_StorePairRepresentation_ref(self, v: *const StorePairRepresentation) -> usize {
        hash_value_990a(v as *const pair<StoreRepresentation, StoreRepresentation>)
    }
}

impl hash<StoreRepresentation> {
    #[inline(always)]
    pub unsafe fn call_StoreRepresentation_ref(self, v: StoreRepresentation) -> usize {
        hash_value_StoreRepresentation(v)
    }
}

impl hash<Truncation> {
    #[inline(always)]
    pub unsafe fn call_Truncation_ref(self, v: Truncation) -> usize { hash_value_Truncation_ref(v) }
}

impl hash<Type> {
    #[inline(always)]
    pub unsafe fn call_Type_ref(self, v: Type) -> usize { crate::src::compiler::turbofan_types::hash_value(v) }
}

impl hash<TypedObjectStateInfo> {
    #[inline(always)]
    pub unsafe fn call_TypedObjectStateInfo_ref(self, v: *const TypedObjectStateInfo) -> usize {
        hash_value_TypedObjectStateInfo_ref(v)
    }
}

impl hash<TypedStateValueInfo> {
    #[inline(always)]
    pub unsafe fn call_TypedStateValueInfo_ref(self, v: *const TypedStateValueInfo) -> usize {
        hash_value_TypedStateValueInfo_ref(v)
    }
}

impl hash<UseInfo> {
    #[inline(always)]
    pub unsafe fn call_UseInfo_ref(self, v: *const UseInfo) -> usize { crate::src::compiler::use_info::hash_value(v) }
}

impl hash<Variable> {
    #[inline(always)]
    pub unsafe fn call_Variable_ref(self, v: Variable) -> usize { crate::src::compiler::escape_analysis::hash_value(v) }
}

impl hash<WasmElementInfo> {
    #[inline(always)]
    pub unsafe fn call_WasmElementInfo_ref(self, v: *const WasmElementInfo) -> usize {
        hash_value_WasmElementInfo_ref(v)
    }
}

impl hash<WasmFieldInfo> {
    #[inline(always)]
    pub unsafe fn call_WasmFieldInfo_ref(self, v: *const WasmFieldInfo) -> usize { hash_value_WasmFieldInfo_ref(v) }
}

impl hash<WasmTypeCheckConfig> {
    #[inline(always)]
    pub unsafe fn call_WasmTypeCheckConfig_ref(self, v: *const WasmTypeCheckConfig) -> usize {
        crate::src::compiler::wasm_compiler_definitions::hash_value(v)
    }
}

impl hash<FloatRepresentation> {
    #[inline(always)]
    pub unsafe fn call_FloatRepresentation_ref(self, v: FloatRepresentation) -> usize {
        hash_value_MaybeRegisterRepresentation(v.base.base)
    }
}

impl hash<LoadOp_Kind> {
    #[inline(always)]
    pub unsafe fn call_Kind_ref(self, v: LoadOp_Kind) -> usize {
        crate::src::compiler::turboshaft::operations::hash_value(v)
    }
}

impl hash<MemoryRepresentation> {
    #[inline(always)]
    pub unsafe fn call_MemoryRepresentation_ref(self, v: MemoryRepresentation) -> usize {
        crate::src::compiler::turboshaft::representations::hash_value(v)
    }
}

impl hash<OpEffects> {
    #[inline(always)]
    pub unsafe fn call_OpEffects_ref(self, v: OpEffects) -> usize { hash_value_OpEffects(v) }
}

impl hash<OpIndex> {
    #[inline(always)]
    pub unsafe fn call_OpIndex_ref(self, v: OpIndex) -> usize { crate::src::compiler::turboshaft::index::hash_value(v) }
}

impl hash<RegisterRepresentation> {
    #[inline(always)]
    pub unsafe fn call_RegisterRepresentation_ref(self, v: RegisterRepresentation) -> usize {
        hash_value_MaybeRegisterRepresentation(v.base)
    }
}

impl hash_V_Word32 {
    #[inline(always)]
    pub unsafe fn call_V_Word32_ref(self, v: V<WordWithBits<32>>) -> usize {
        crate::src::compiler::turboshaft::index::hash_value(v.base)
    }
}

impl hash<WordRepresentation> {
    #[inline(always)]
    pub unsafe fn call_WordRepresentation_ref(self, v: WordRepresentation) -> usize {
        hash_value_MaybeRegisterRepresentation(v.base.base)
    }
}

impl hash<WasmMemoryAddress> {
    #[inline(always)]
    pub unsafe fn call_WasmMemoryAddress_ref(self, v: *const WasmMemoryAddress) -> usize {
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::hash_value(v)
    }
}

impl hash<CanonicalTypeIndex> {
    #[inline(always)]
    pub unsafe fn call_CanonicalTypeIndex_ref(self, v: CanonicalTypeIndex) -> usize { hash_value_CanonicalTypeIndex(v) }
}

impl hash<CanonicalValueType> {
    #[inline(always)]
    pub unsafe fn call_CanonicalValueType_ref(self, v: CanonicalValueType) -> usize { hash_value_CanonicalValueType(v) }
}

impl hash<ModuleTypeIndex> {
    #[inline(always)]
    pub unsafe fn call_ModuleTypeIndex_ref(self, v: ModuleTypeIndex) -> usize { hash_value_ModuleTypeIndex(v) }
}

impl hash<TypeCanonicalizer_CanonicalGroup> {
    #[inline(always)]
    pub unsafe fn call_CanonicalGroup_ref(self, v: *const TypeCanonicalizer_CanonicalGroup) -> usize {
        hash_value_CanonicalGroup(v)
    }
}

impl hash<TypeCanonicalizer_CanonicalSingletonGroup> {
    #[inline(always)]
    pub unsafe fn call_CanonicalSingletonGroup_ref(self, v: *const TypeCanonicalizer_CanonicalSingletonGroup) -> usize {
        hash_value_CanonicalSingletonGroup(v)
    }
}

impl hash<ValueType> {
    #[inline(always)]
    pub unsafe fn call_ValueType_ref(self, v: ValueType) -> usize { hash_value_ValueType(v) }
}

/// TODO(clemensb): Depending on the types in this template the compiler might
/// pick {hash_combine(size_t, size_t)} instead. Thus remove this template and
/// switch callers to {Hasher::Combine}.
#[inline(always)]
pub unsafe fn hash_combine_bool_usize_ptr_usize(vs: bool, vs_2: *mut usize, vs_3: *const usize) -> usize {
    Hasher::Combine_bool_usize_ptr_usize(vs, vs_2, vs_3)
}

#[inline(always)]
pub unsafe fn hash_combine_13bb(vs: *const ZoneVector<MachineType>, vs_2: *const SparseInputMask) -> usize {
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
pub unsafe fn hash_combine_i32_TrustedPointerTagRange(vs: i32, vs_2: *const TagRange) -> usize {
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
pub unsafe fn hash_combine_u32_a80f(vs: u32, vs_2: *const *const ZoneVector<MachineType>) -> usize {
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
    Hasher::Combine_i32_ref::<usize>(vs, vs_2)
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
pub unsafe fn hash_combine_usize_CheckBoundsFlags(vs: usize, vs_2: *const Flags<u8, u8>) -> usize {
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
pub unsafe fn hash_combine_CheckMapsFlags_7005(vs: Flags<u8, u8>, vs_2: ZoneCompactSet<MapRef>, vs_3: usize) -> usize {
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
    vs_2: *const ZoneCompactSet<MapRef>,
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

/// TODO(clemensb): Switch users to {Hasher{}.AddRange(first, last).hash()}.
#[inline(always)]
pub unsafe fn hash_range_const_i8_ptr(first: *const i8, last: *const i8) -> usize {
    (*Hasher::AddRange_const_i8_ptr(&mut Hasher::new(), first, last)).hash()
}

#[inline(always)]
pub unsafe fn hash_range___wrap_iter_const_u8_ptr(
    first: __wrap_iter<*const u8>,
    last: __wrap_iter<*const u8>,
) -> usize {
    (*Hasher::AddRange___wrap_iter_const_u8_ptr(&mut Hasher::new(), first, last)).hash()
}
