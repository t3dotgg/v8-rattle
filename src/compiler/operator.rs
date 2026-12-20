// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/operator.cc, src/compiler/operator.h

use crate::lib::__functional::operations::equal_to_usize;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::string::string;
use crate::src::base::hashing::{bit_equal_to_f32, bit_equal_to_f64, bit_hash_f32, bit_hash_f64, hash_usize};
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, op_shl_MachineRepresentation};
use crate::src::common::globals::{
    BranchHint, ConvertReceiverMode, CreateArgumentsType, ExternalArrayType, SilenceNanMode, kMaxInt,
    op_shl_ConvertReceiverMode, op_shl_CreateArgumentsType, op_shl_SilenceNanMode,
};
use crate::src::compiler::common_operator::{
    AssertParameters, BranchParameters, DeoptimizeParameters, ExitMachineGraphParameters, IfValueParameters,
    LoadTrustedPointerParameters, ObjectStateInfo, ParameterInfo, RegionObservability, RelocatablePtrConstantInfo,
    SLVerifierHintParameters, SelectParameters, SparseInputMask, TrapId, TypedObjectStateInfo, TypedStateValueInfo,
    op_shl_AssertParameters_ref, op_shl_BranchHint, op_shl_BranchParameters_ref, op_shl_DeoptimizeParameters,
    op_shl_ExitMachineGraphParameters_ref, op_shl_IfValueParameters_ref, op_shl_LoadTrustedPointerParameters,
    op_shl_ObjectStateInfo_ref, op_shl_ParameterInfo_ref, op_shl_RegionObservability,
    op_shl_RelocatablePtrConstantInfo_ref, op_shl_SLVerifierHintParameters_ref, op_shl_SelectParameters_ref,
    op_shl_SparseInputMask_ref, op_shl_TypedObjectStateInfo_ref, op_shl_TypedStateValueInfo_ref,
};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{FrameStateInfo, op_shl_FrameStateInfo_ref};
use crate::src::compiler::globals::{CheckForMinusZeroMode, StackCheckKind, op_shl_CheckForMinusZeroMode};
use crate::src::compiler::heap_refs::{ScopeInfoRef, SharedFunctionInfoRef};
use crate::src::compiler::js_operator::{
    CallForwardVarargsParameters, CallParameters, CallRuntimeParameters, CloneObjectParameters,
    ConstructForwardVarargsParameters, ConstructParameters, ContextAccess, CreateArrayIteratorParameters,
    CreateArrayParameters, CreateBoundFunctionParameters, CreateCollectionIteratorParameters,
    CreateFunctionContextParameters, CreateGeneratorObjectParameters, CreateLiteralParameters,
    DefineNamedOwnPropertyParameters, EmbeddedHintParameter, FeedbackParameter, ForInParameters, ForOfNextParameters,
    GetIteratorParameters, GetTemplateObjectParameters, JSWasmCallParameters, LoadGlobalParameters, NamedAccess,
    PropertyAccess, SetPrototypePropertiesParameters, StoreGlobalParameters, ToObjectMode,
    op_shl_CallForwardVarargsParameters_ref, op_shl_CallParameters_ref, op_shl_CallRuntimeParameters_ref,
    op_shl_CloneObjectParameters_ref, op_shl_ConstructForwardVarargsParameters_ref, op_shl_ConstructParameters_ref,
    op_shl_ContextAccess_ref, op_shl_CreateArrayIteratorParameters_ref, op_shl_CreateArrayParameters_ref,
    op_shl_CreateBoundFunctionParameters_ref, op_shl_CreateCollectionIteratorParameters_ref,
    op_shl_CreateFunctionContextParameters_ref, op_shl_CreateGeneratorObjectParameters_ref,
    op_shl_CreateLiteralParameters_ref, op_shl_DefineNamedOwnPropertyParameters_ref, op_shl_EmbeddedHintParameter_ref,
    op_shl_FeedbackParameter_ref, op_shl_ForInParameters_ref, op_shl_ForOfNextParameters_ref,
    op_shl_GetIteratorParameters_ref, op_shl_GetTemplateObjectParameters_ref, op_shl_JSWasmCallParameters_ref,
    op_shl_LoadGlobalParameters_ref, op_shl_NamedAccess_ref, op_shl_PropertyAccess_ref,
    op_shl_SetPrototypePropertiesParameters_ref, op_shl_StoreGlobalParameters_ref, op_shl_ToObjectMode,
};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{
    AtomicLoadParameters, AtomicOpParameters, AtomicStoreParameters, LoadLaneParameters, LoadTransformParameters,
    S128ImmediateParameter, ShiftKind, StackSlotRepresentation, StoreLaneParameters, StorePairRepresentation,
    StoreRepresentation, TruncateKind, op_shl_16, op_shl_AtomicLoadParameters, op_shl_AtomicOpParameters,
    op_shl_AtomicStoreParameters, op_shl_LoadLaneParameters, op_shl_LoadTransformParameters,
    op_shl_StackSlotRepresentation, op_shl_StoreLaneParameters, op_shl_StorePairRepresentation,
    op_shl_StoreRepresentation, op_shl_TruncateKind,
};
use crate::src::compiler::simplified_operator::{
    AllocateParameters, AssertNotNullParameters, BigIntOperationHint, BigIntOperationParameters, CheckBoundsParameters,
    CheckFloat64HoleParameters, CheckHomomorphicParameters, CheckIfParameters, CheckMapsParameters,
    CheckMinusZeroParameters, CheckParameters, CheckTaggedInputParameters, ElementAccess, ElementsTransition,
    ElementsTransitionWithMultipleSources, FastApiCallParameters, FieldAccess, GrowFastElementsParameters,
    LoadDictionaryFieldParameters, NewArgumentsElementsParameters, NumberOperationHint, NumberOperationParameters,
    ObjectAccess, SpeculativeBigIntAsNParameters, TransitionAndStoreElementParameters,
    TransitionAndStoreNonNumberElementParameters, TransitionAndStoreNumberElementParameters, WasmElementInfo,
    WasmFieldInfo, op_shl_AllocateParameters, op_shl_AssertNotNullParameters_ref, op_shl_BigIntOperationHint,
    op_shl_BigIntOperationParameters_ref, op_shl_CheckBoundsParameters_ref, op_shl_CheckFloat64HoleParameters_ref,
    op_shl_CheckHomomorphicParameters_ref, op_shl_CheckIfParameters_ref, op_shl_CheckMapsParameters_ref,
    op_shl_CheckMinusZeroParameters_ref, op_shl_CheckParameters_ref, op_shl_CheckTaggedInputParameters_ref,
    op_shl_ElementAccess_ref, op_shl_ElementsTransition, op_shl_ElementsTransitionWithMultipleSources,
    op_shl_FastApiCallParameters_ref, op_shl_GrowFastElementsParameters_ref, op_shl_LoadDictionaryFieldParameters_ref,
    op_shl_NewArgumentsElementsParameters_ref, op_shl_NumberOperationHint, op_shl_NumberOperationParameters_ref,
    op_shl_ObjectAccess_ref, op_shl_SpeculativeBigIntAsNParameters_ref, op_shl_TransitionAndStoreElementParameters,
    op_shl_TransitionAndStoreNonNumberElementParameters, op_shl_TransitionAndStoreNumberElementParameters,
    op_shl_WasmElementInfo_ref, op_shl_WasmFieldInfo_ref,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::use_info::UseInfo;
use crate::src::compiler::wasm_compiler_definitions::{WasmTypeCheckConfig, op_shl_WasmTypeCheckConfig_ref};
use crate::src::copies::base::flags::{
    Flags_Property_u8, op_and_Flags_Property_u8_ref_Property, op_or_Flags_Property_u8_ref_Property,
};
use crate::src::copies::base::hashing::{
    base_hash_Type_1e161, hash_0075, hash_1700, hash_17e8, hash_1d32, hash_458f, hash_965a, hash_AllocateParameters,
    hash_AssertNotNullParameters, hash_AssertParameters, hash_AtomicLoadParameters, hash_AtomicMemoryOrder,
    hash_AtomicOpParameters, hash_AtomicStoreParameters, hash_BigIntOperationHint, hash_BigIntOperationParameters,
    hash_BranchHint, hash_BranchParameters, hash_CallForwardVarargsParameters, hash_CallParameters,
    hash_CallRuntimeParameters, hash_CheckBoundsParameters, hash_CheckFloat64HoleParameters,
    hash_CheckForMinusZeroMode, hash_CheckHomomorphicParameters, hash_CheckIfParameters, hash_CheckMapsParameters,
    hash_CheckMinusZeroParameters, hash_CheckParameters, hash_CheckTaggedInputParameters, hash_CloneObjectParameters,
    hash_ConstructParameters, hash_ContextAccess, hash_ConvertReceiverMode, hash_CreateArgumentsType,
    hash_CreateArrayIteratorParameters, hash_CreateArrayParameters, hash_CreateBoundFunctionParameters,
    hash_CreateFunctionContextParameters, hash_CreateGeneratorObjectParameters, hash_CreateLiteralParameters,
    hash_DefineNamedOwnPropertyParameters, hash_DeoptimizeParameters, hash_ElementAccess, hash_ElementsKind,
    hash_ElementsTransition, hash_EmbeddedHintParameter, hash_ExitMachineGraphParameters, hash_ExternalArrayType,
    hash_ExternalReference, hash_FastApiCallParameters, hash_FeedbackParameter, hash_FeedbackSource, hash_FieldAccess,
    hash_Float64, hash_ForInParameters, hash_ForOfNextParameters, hash_FrameStateInfo, hash_GetIteratorParameters,
    hash_GetTemplateObjectParameters, hash_GrowFastElementsParameters, hash_IfValueParameters,
    hash_JSWasmCallParameters, hash_LoadDictionaryFieldParameters, hash_LoadGlobalParameters, hash_LoadLaneParameters,
    hash_LoadTransformParameters, hash_LoadTrustedPointerParameters, hash_MachineRepresentation, hash_MachineType,
    hash_NamedAccess, hash_NewArgumentsElementsParameters, hash_NumberOperationHint, hash_NumberOperationParameters,
    hash_ObjectAccess, hash_ObjectStateInfo, hash_ParameterInfo, hash_PropertyAccess, hash_RegionObservability,
    hash_RelocatablePtrConstantInfo, hash_S128ImmediateParameter, hash_SLVerifierHintParameters, hash_ScopeInfoRef,
    hash_SelectParameters, hash_SetPrototypePropertiesParameters, hash_SharedFunctionInfoRef, hash_ShiftKind,
    hash_SilenceNanMode, hash_SparseInputMask, hash_SpeculativeBigIntAsNParameters, hash_StackCheckKind,
    hash_StackSlotRepresentation, hash_StoreGlobalParameters, hash_StoreLaneParameters, hash_StorePairRepresentation,
    hash_StoreRepresentation, hash_ToObjectMode, hash_TrapId, hash_TruncateKind, hash_TypedObjectStateInfo,
    hash_TypedStateValueInfo, hash_UseInfo, hash_ValueType, hash_WasmElementInfo, hash_WasmFieldInfo,
    hash_WasmTypeCheckConfig, hash_ZoneCompactSet_MapRef, hash_bool, hash_combine_u16_usize, hash_const_ArrayType_ptr,
    hash_const_CallDescriptor_ptr, hash_const_i8_ptr, hash_i32, hash_isize, hash_u16, hash_u32,
};
use crate::src::copies::lib::__functional::operations::{
    equal_to_22e6, equal_to_3ffc, equal_to_426c, equal_to_47d2, equal_to_75ca, equal_to_AllocateParameters,
    equal_to_AssertNotNullParameters, equal_to_AssertParameters, equal_to_AtomicLoadParameters,
    equal_to_AtomicMemoryOrder, equal_to_AtomicOpParameters, equal_to_AtomicStoreParameters,
    equal_to_BigIntOperationHint, equal_to_BigIntOperationParameters, equal_to_BranchHint, equal_to_BranchParameters,
    equal_to_CallForwardVarargsParameters, equal_to_CallParameters, equal_to_CallRuntimeParameters,
    equal_to_CheckBoundsParameters, equal_to_CheckFloat64HoleParameters, equal_to_CheckForMinusZeroMode,
    equal_to_CheckHomomorphicParameters, equal_to_CheckIfParameters, equal_to_CheckMapsParameters,
    equal_to_CheckMinusZeroParameters, equal_to_CheckParameters, equal_to_CheckTaggedInputParameters,
    equal_to_CloneObjectParameters, equal_to_ConstructParameters, equal_to_ContextAccess, equal_to_ConvertReceiverMode,
    equal_to_CreateArgumentsType, equal_to_CreateArrayIteratorParameters, equal_to_CreateArrayParameters,
    equal_to_CreateBoundFunctionParameters, equal_to_CreateFunctionContextParameters,
    equal_to_CreateGeneratorObjectParameters, equal_to_CreateLiteralParameters,
    equal_to_DefineNamedOwnPropertyParameters, equal_to_DeoptimizeParameters, equal_to_ElementAccess,
    equal_to_ElementsKind, equal_to_ElementsTransition, equal_to_EmbeddedHintParameter,
    equal_to_ExitMachineGraphParameters, equal_to_ExternalArrayType, equal_to_ExternalReference,
    equal_to_FastApiCallParameters, equal_to_FeedbackParameter, equal_to_FeedbackSource, equal_to_FieldAccess,
    equal_to_Float64, equal_to_ForInParameters, equal_to_ForOfNextParameters, equal_to_FrameStateInfo,
    equal_to_GetIteratorParameters, equal_to_GetTemplateObjectParameters, equal_to_GrowFastElementsParameters,
    equal_to_IfValueParameters, equal_to_JSWasmCallParameters, equal_to_LoadDictionaryFieldParameters,
    equal_to_LoadGlobalParameters, equal_to_LoadLaneParameters, equal_to_LoadTransformParameters,
    equal_to_LoadTrustedPointerParameters, equal_to_MachineRepresentation, equal_to_MachineType, equal_to_NamedAccess,
    equal_to_NewArgumentsElementsParameters, equal_to_NumberOperationHint, equal_to_NumberOperationParameters,
    equal_to_ObjectAccess, equal_to_ObjectStateInfo, equal_to_ParameterInfo, equal_to_PropertyAccess,
    equal_to_RegionObservability, equal_to_RelocatablePtrConstantInfo, equal_to_S128ImmediateParameter,
    equal_to_SLVerifierHintParameters, equal_to_ScopeInfoRef, equal_to_SelectParameters,
    equal_to_SetPrototypePropertiesParameters, equal_to_SharedFunctionInfoRef, equal_to_ShiftKind,
    equal_to_SilenceNanMode, equal_to_SparseInputMask, equal_to_SpeculativeBigIntAsNParameters,
    equal_to_StackCheckKind, equal_to_StackSlotRepresentation, equal_to_StoreGlobalParameters,
    equal_to_StoreLaneParameters, equal_to_StorePairRepresentation, equal_to_StoreRepresentation,
    equal_to_ToObjectMode, equal_to_TrapId, equal_to_TruncateKind, equal_to_Type, equal_to_TypedObjectStateInfo,
    equal_to_TypedStateValueInfo, equal_to_UseInfo, equal_to_ValueType, equal_to_WasmElementInfo,
    equal_to_WasmFieldInfo, equal_to_WasmTypeCheckConfig, equal_to_ZoneCompactSet_MapRef, equal_to_bd0b, equal_to_bool,
    equal_to_const_ArrayType_ptr, equal_to_const_CallDescriptor_ptr, equal_to_const_i8_ptr, equal_to_i32,
    equal_to_isize, equal_to_u32,
};
use crate::src::handles::handles::{
    Handle_FeedbackCell, Handle_FeedbackCell_equal_to, Handle_FeedbackCell_hash, Handle_HeapObject,
    Handle_HeapObject_equal_to, Handle_HeapObject_hash, op_shl_FeedbackCell, op_shl_HeapObject,
};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::utils::boxed_float::{Float64, op_shl_Float64_ref};
use crate::src::wasm::struct_types::ArrayType;
use crate::src::wasm::value_type::{ValueType, op_shl_ValueType};
use crate::src::zone::zone::ZoneObject;
use crate::src::zone::zone_compact_set::{ZoneCompactSet_MapRef, op_shl_MapRef};

#[inline(always)]
pub unsafe fn CheckRange_u8(val: usize) -> u8 {
    let _cmp = CmpLEImpl_usize_usize(val, (u8::MAX as usize).min(kMaxInt as usize));
    rt::check!(
        _cmp,
        V8_Fatal,
        c"val <= std::min(static_cast<size_t>(std::numeric_limits<N>::max()), static_cast<size_t>(kMaxInt))"
    );
    val as u8
}

#[inline(always)]
pub unsafe fn CheckRange_u32(val: usize) -> u32 {
    let _cmp = CmpLEImpl_usize_usize(val, (u32::MAX as usize).min(kMaxInt as usize));
    rt::check!(
        _cmp,
        V8_Fatal,
        c"val <= std::min(static_cast<size_t>(std::numeric_limits<N>::max()), static_cast<size_t>(kMaxInt))"
    );
    val as u32
}

impl Operator {
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
    ) {
        (*this).vptr = &raw const Operator_VTABLE.0.0.slots as *const rt::Table;
        (*this).mnemonic_ = mnemonic;
        (*this).opcode_ = opcode;
        (*this).properties_ = properties;
        (*this).effect_out_ = CheckRange_u8(effect_out);
        (*this).value_in_ = CheckRange_u32(value_in);
        (*this).effect_in_ = CheckRange_u32(effect_in);
        (*this).control_in_ = CheckRange_u32(control_in);
        (*this).value_out_ = CheckRange_u32(value_out);
        (*this).control_out_ = CheckRange_u32(control_out);
    }
}

pub unsafe fn op_shl(os: *mut ostream, op: *const Operator) -> *mut ostream {
    Operator::PrintTo(op, os, operator_print_verbosity::kVerbose);
    os
}

impl Operator {
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Self::mnemonic(this));
    }

    pub unsafe fn PrintPropsTo(this: *const Self, os: *mut ostream) {
        let mut separator = rt::room!(string);
        string::ctor_0(&raw mut separator, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        let _separator = rt::guard(&raw mut separator);
        if Self::HasProperty(this, Self::kCommutative) {
            op_shl_i8_char_traits_i8_allocator_i8(os, &raw const separator);
            op_shl_char_traits_i8_i8_ptr(os, c"Commutative".as_ptr());
            string::op_assign_i8_ptr(&raw mut separator, c", ".as_ptr());
        }
        if Self::HasProperty(this, Self::kAssociative) {
            op_shl_i8_char_traits_i8_allocator_i8(os, &raw const separator);
            op_shl_char_traits_i8_i8_ptr(os, c"Associative".as_ptr());
            string::op_assign_i8_ptr(&raw mut separator, c", ".as_ptr());
        }
        if Self::HasProperty(this, Self::kIdempotent) {
            op_shl_i8_char_traits_i8_allocator_i8(os, &raw const separator);
            op_shl_char_traits_i8_i8_ptr(os, c"Idempotent".as_ptr());
            string::op_assign_i8_ptr(&raw mut separator, c", ".as_ptr());
        }
        if Self::HasProperty(this, Self::kNoRead) {
            op_shl_i8_char_traits_i8_allocator_i8(os, &raw const separator);
            op_shl_char_traits_i8_i8_ptr(os, c"NoRead".as_ptr());
            string::op_assign_i8_ptr(&raw mut separator, c", ".as_ptr());
        }
        if Self::HasProperty(this, Self::kNoWrite) {
            op_shl_i8_char_traits_i8_allocator_i8(os, &raw const separator);
            op_shl_char_traits_i8_i8_ptr(os, c"NoWrite".as_ptr());
            string::op_assign_i8_ptr(&raw mut separator, c", ".as_ptr());
        }
        if Self::HasProperty(this, Self::kNoThrow) {
            op_shl_i8_char_traits_i8_allocator_i8(os, &raw const separator);
            op_shl_char_traits_i8_i8_ptr(os, c"NoThrow".as_ptr());
            string::op_assign_i8_ptr(&raw mut separator, c", ".as_ptr());
        }
        if Self::HasProperty(this, Self::kNoDeopt) {
            op_shl_i8_char_traits_i8_allocator_i8(os, &raw const separator);
            op_shl_char_traits_i8_i8_ptr(os, c"NoDeopt".as_ptr());
            string::op_assign_i8_ptr(&raw mut separator, c", ".as_ptr());
        }
    }
}

// An operator represents description of the "computation" of a node in the
// compiler IR. A computation takes values (i.e. data) as input and produces
// zero or more values as output. The side-effects of a computation must be
// captured by additional control and data dependencies which are part of the
// IR graph.
// Operators are immutable and describe the statically-known parts of a
// computation. Thus they can be safely shared by many different nodes in the
// IR graph, or even globally between graphs. Operators can have "static
// parameters" which are compile-time constant parameters to the operator, such
// as the name for a named field access, the ID of a runtime function, etc.
// Static parameters are private to the operator and only semantically
// meaningful to the operator itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator_vtable {
    pub destroy: unsafe fn(*mut Operator),
    pub delete: unsafe fn(*mut Operator),
    pub Equals: unsafe fn(*const Operator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator, *mut ostream, Operator_PrintVerbosity),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator {
    pub vptr: *const rt::Table,
    pub mnemonic_: *const i8,
    pub opcode_: u16,
    pub properties_: Flags_Property_u8,
    pub effect_out_: u8,
    pub value_in_: u32,
    pub effect_in_: u32,
    pub control_in_: u32,
    pub value_out_: u32,
    pub control_out_: u32,
}

pub static Operator_VTABLE: rt::Const<(rt::VTable<Operator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator_vtable {
        destroy: Operator::dtor,
        delete: |p0| unsafe {
            Operator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator>());
        },
        Equals: Operator::Equals,
        HashCode: Operator::HashCode,
        PrintToImpl: Operator::PrintToImpl,
    },
},));

// Properties inform the operator-independent optimizer about legal
// transformations for nodes that have this operator.
pub type Operator_Property = u8;
impl Operator {
    pub const kNoProperties: Operator_Property = 0;
    pub const kCommutative: Operator_Property = 1 << 0;
    pub const kAssociative: Operator_Property = 1 << 1;
    pub const kIdempotent: Operator_Property = 1 << 2;
    pub const kNoRead: Operator_Property = 1 << 3;
    pub const kNoWrite: Operator_Property = 1 << 4;
    pub const kNoThrow: Operator_Property = 1 << 5;
    pub const kNoDeopt: Operator_Property = 1 << 6;
    pub const kFoldable: Operator_Property = Operator::kNoRead | Operator::kNoWrite;
    pub const kEliminatable: Operator_Property = Operator::kNoDeopt | Operator::kNoWrite | Operator::kNoThrow;
    pub const kKontrol: Operator_Property = Operator::kNoDeopt | Operator::kFoldable | Operator::kNoThrow;
    pub const kPure: Operator_Property = Operator::kKontrol | Operator::kIdempotent;
}

pub type Operator_PrintVerbosity = i32;
pub mod operator_print_verbosity {
    pub const kVerbose: i32 = 0;
    pub const kSilent: i32 = 1;
}

impl Operator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    // A small integer unique to all instances of a particular kind of operator,
    // useful for quick matching for specific kinds of operators. For fast access
    // the opcode is stored directly in the operator object.
    #[inline]
    pub unsafe fn opcode(this: *const Self) -> u16 { (*this).opcode_ }

    // Returns a constant string representing the mnemonic of the operator,
    // without the static parameters. Useful for debugging.
    #[inline]
    pub unsafe fn mnemonic(this: *const Self) -> *const i8 { (*this).mnemonic_ }

    // Check if this operator equals another operator. Equivalent operators can
    // be merged, and nodes with equivalent operators and equivalent inputs
    // can be merged.
    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const Self) -> bool { Self::opcode(this) == Self::opcode(that) }

    // Compute a hashcode to speed up equivalence-set checking.
    // Equal operators should always have equal hashcodes, and unequal operators
    // should have unequal hashcodes with high probability.
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize { rt::zeroed!(hash_u16).call(Self::opcode(this)) }

    // Check whether this operator has the given property.
    #[inline]
    pub unsafe fn HasProperty(this: *const Self, property: Operator_Property) -> bool {
        op_and_Flags_Property_u8_ref_Property(Self::properties(this), property).op_eq(property)
    }

    #[inline]
    pub unsafe fn properties(this: *const Self) -> Flags_Property_u8 { (*this).properties_ }

    // TODO(titzer): convert return values here to size_t.
    #[inline]
    pub unsafe fn ValueInputCount(this: *const Self) -> i32 { (*this).value_in_ as i32 }

    #[inline]
    pub unsafe fn EffectInputCount(this: *const Self) -> i32 { (*this).effect_in_ as i32 }

    #[inline]
    pub unsafe fn ControlInputCount(this: *const Self) -> i32 { (*this).control_in_ as i32 }

    #[inline]
    pub unsafe fn ValueOutputCount(this: *const Self) -> i32 { (*this).value_out_ as i32 }

    #[inline]
    pub unsafe fn EffectOutputCount(this: *const Self) -> i32 { (*this).effect_out_ as i32 }

    #[inline]
    pub unsafe fn ControlOutputCount(this: *const Self) -> i32 { (*this).control_out_ as i32 }

    #[inline]
    pub unsafe fn ZeroIfEliminatable(properties: Flags_Property_u8) -> usize {
        (if op_and_Flags_Property_u8_ref_Property(properties, Self::kEliminatable).op_eq(Self::kEliminatable) {
            0i32
        } else {
            1i32
        }) as usize
    }

    #[inline]
    pub unsafe fn ZeroIfNoThrow(properties: Flags_Property_u8) -> usize {
        (if op_and_Flags_Property_u8_ref_Property(properties, Self::kNoThrow).op_eq(Self::kNoThrow) {
            0i32
        } else {
            2i32
        }) as usize
    }

    #[inline]
    pub unsafe fn ZeroIfPure(properties: Flags_Property_u8) -> usize {
        (if op_and_Flags_Property_u8_ref_Property(properties, Self::kPure).op_eq(Self::kPure) { 0i32 } else { 1i32 })
            as usize
    }

    // Print the full operator into the given stream, including any
    // static parameters. Useful for debugging and visualizing the IR.
    #[inline]
    pub unsafe fn PrintTo(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        // We cannot make PrintTo virtual, because default arguments to virtual
        // methods are banned in the style guide.
        ((**(this as *const *const Operator_vtable)).PrintToImpl)(this, os, verbose);
    }
}

#[inline]
pub unsafe fn op_or(lhs: Operator_Property, rhs: Operator_Property) -> Flags_Property_u8 {
    op_or_Flags_Property_u8_ref_Property(Flags_Property_u8::new_Property(lhs), rhs)
}

// Default equality function for below Operator1<*> class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_const_i8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_const_CallDescriptor_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_const_ArrayType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_AtomicMemoryOrder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_BranchHint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_ConvertReceiverMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_CreateArgumentsType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_ElementsKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_ExternalArrayType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_ExternalReference {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_Float64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_MachineRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_MachineType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_SilenceNanMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_ZoneCompactSet_MapRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_8701 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_308f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_7df5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_AllocateParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_AssertNotNullParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_AssertParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_AtomicLoadParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_AtomicOpParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_AtomicStoreParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_BigIntOperationHint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_BigIntOperationParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_BranchParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_CallForwardVarargsParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_CallParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_CallRuntimeParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_CheckBoundsParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_CheckFloat64HoleParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_CheckForMinusZeroMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_CheckHomomorphicParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_CheckIfParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_CheckMapsParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_CheckMinusZeroParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_CheckParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_CheckTaggedInputParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_CloneObjectParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_72d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_ConstructParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_ContextAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_CreateArrayIteratorParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_CreateArrayParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_CreateBoundFunctionParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_b7a2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_CreateFunctionContextParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_CreateGeneratorObjectParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_CreateLiteralParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_DefineNamedOwnPropertyParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_DeoptimizeParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_ElementAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_ElementsTransition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_ea62 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_EmbeddedHintParameter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_ExitMachineGraphParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_FastApiCallParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_FeedbackParameter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_FeedbackSource {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_FieldAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_ForInParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_ForOfNextParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_FrameStateInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_GetIteratorParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_GetTemplateObjectParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_GrowFastElementsParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_IfValueParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_JSWasmCallParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_LoadDictionaryFieldParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_LoadGlobalParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_LoadLaneParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_LoadTransformParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_LoadTrustedPointerParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_NamedAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_NewArgumentsElementsParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_NumberOperationHint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_NumberOperationParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_ObjectAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_ObjectStateInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_ParameterInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_PropertyAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_RegionObservability {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_RelocatablePtrConstantInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_SLVerifierHintParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_ScopeInfoRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_SelectParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_SetPrototypePropertiesParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_SharedFunctionInfoRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_ShiftKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_S128ImmediateParameter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_SparseInputMask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_SpeculativeBigIntAsNParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_StackCheckKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_StackSlotRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_StoreGlobalParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_StoreLaneParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_StorePairRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_StoreRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_ToObjectMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_TrapId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_TruncateKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_TypedObjectStateInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_TypedStateValueInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_UseInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_WasmElementInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_WasmFieldInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_WasmTypeCheckConfig {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_ValueType {
    pub _empty: u8,
}

// Default hashing function for below Operator1<*> class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_const_i8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_const_CallDescriptor_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_const_ArrayType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_AtomicMemoryOrder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_BranchHint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_ConvertReceiverMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_CreateArgumentsType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_ElementsKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_ExternalArrayType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_ExternalReference {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_Float64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_MachineRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_MachineType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_SilenceNanMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_ZoneCompactSet_MapRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_bf17 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_8613 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_87f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_AllocateParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_AssertNotNullParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_AssertParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_AtomicLoadParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_AtomicOpParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_AtomicStoreParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_BigIntOperationHint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_BigIntOperationParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_BranchParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_CallForwardVarargsParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_CallParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_CallRuntimeParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_CheckBoundsParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_CheckFloat64HoleParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_CheckForMinusZeroMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_CheckHomomorphicParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_CheckIfParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_CheckMapsParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_CheckMinusZeroParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_CheckParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_CheckTaggedInputParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_CloneObjectParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_996b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_ConstructParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_ContextAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_CreateArrayIteratorParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_CreateArrayParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_CreateBoundFunctionParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_11c1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_CreateFunctionContextParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_CreateGeneratorObjectParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_CreateLiteralParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_DefineNamedOwnPropertyParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_DeoptimizeParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_ElementAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_ElementsTransition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_1476 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_EmbeddedHintParameter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_ExitMachineGraphParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_FastApiCallParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_FeedbackParameter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_FeedbackSource {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_FieldAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_ForInParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_ForOfNextParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_FrameStateInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_GetIteratorParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_GetTemplateObjectParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_GrowFastElementsParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_IfValueParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_JSWasmCallParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_LoadDictionaryFieldParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_LoadGlobalParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_LoadLaneParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_LoadTransformParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_LoadTrustedPointerParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_NamedAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_NewArgumentsElementsParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_NumberOperationHint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_NumberOperationParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_ObjectAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_ObjectStateInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_ParameterInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_PropertyAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_RegionObservability {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_RelocatablePtrConstantInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_SLVerifierHintParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_ScopeInfoRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_SelectParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_SetPrototypePropertiesParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_SharedFunctionInfoRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_ShiftKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_S128ImmediateParameter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_SparseInputMask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_SpeculativeBigIntAsNParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_StackCheckKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_StackSlotRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_StoreGlobalParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_StoreLaneParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_StorePairRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_StoreRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_ToObjectMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_TrapId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_TruncateKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_TypedObjectStateInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_TypedStateValueInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_UseInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_WasmElementInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_WasmFieldInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_WasmTypeCheckConfig {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_ValueType {
    pub _empty: u8,
}

// A templatized implementation of Operator that has one static parameter of
// type {T} with the proper default equality and hashing functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_bool {
    pub base: Operator,
    pub parameter_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_bool_vtable {
    pub destroy: unsafe fn(*mut Operator1_bool),
    pub delete: unsafe fn(*mut Operator1_bool),
    pub Equals: unsafe fn(*const Operator1_bool, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_bool) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_bool, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_bool, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_bool_VTABLE: rt::Const<(rt::VTable<Operator1_bool_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_bool_vtable {
        destroy: Operator1_bool::dtor,
        delete: |p0| unsafe {
            Operator1_bool::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_bool>());
        },
        Equals: Operator1_bool::Equals,
        HashCode: Operator1_bool::HashCode,
        PrintToImpl: Operator1_bool::PrintToImpl,
        PrintParameter: Operator1_bool::PrintParameter,
    },
},));

impl Operator1_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_const_i8_ptr {
    pub base: Operator,
    pub parameter_: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_const_i8_ptr_vtable {
    pub destroy: unsafe fn(*mut Operator1_const_i8_ptr),
    pub delete: unsafe fn(*mut Operator1_const_i8_ptr),
    pub Equals: unsafe fn(*const Operator1_const_i8_ptr, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_const_i8_ptr) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_const_i8_ptr, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_const_i8_ptr, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_const_i8_ptr_VTABLE: rt::Const<(rt::VTable<Operator1_const_i8_ptr_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_const_i8_ptr_vtable {
            destroy: Operator1_const_i8_ptr::dtor,
            delete: |p0| unsafe {
                Operator1_const_i8_ptr::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_const_i8_ptr>());
            },
            Equals: Operator1_const_i8_ptr::Equals,
            HashCode: Operator1_const_i8_ptr::HashCode,
            PrintToImpl: Operator1_const_i8_ptr::PrintToImpl,
            PrintParameter: Operator1_const_i8_ptr::PrintParameter,
        },
    },));

impl Operator1_const_i8_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_const_CallDescriptor_ptr {
    pub base: Operator,
    pub parameter_: *const CallDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_const_CallDescriptor_ptr_vtable {
    pub destroy: unsafe fn(*mut Operator1_const_CallDescriptor_ptr),
    pub delete: unsafe fn(*mut Operator1_const_CallDescriptor_ptr),
    pub Equals: unsafe fn(*const Operator1_const_CallDescriptor_ptr, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_const_CallDescriptor_ptr) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_const_CallDescriptor_ptr, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_const_CallDescriptor_ptr, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_const_CallDescriptor_ptr_VTABLE: rt::Const<(
    rt::VTable<Operator1_const_CallDescriptor_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_const_CallDescriptor_ptr_vtable {
        destroy: Operator1_const_CallDescriptor_ptr::dtor,
        delete: |p0| unsafe {
            Operator1_const_CallDescriptor_ptr::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_const_CallDescriptor_ptr>());
        },
        Equals: Operator1_const_CallDescriptor_ptr::Equals,
        HashCode: Operator1_const_CallDescriptor_ptr::HashCode,
        PrintToImpl: Operator1_const_CallDescriptor_ptr::PrintToImpl,
        PrintParameter: Operator1_const_CallDescriptor_ptr::PrintParameter,
    },
},));

impl Operator1_const_CallDescriptor_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_const_ArrayType_ptr {
    pub base: Operator,
    pub parameter_: *const ArrayType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_const_ArrayType_ptr_vtable {
    pub destroy: unsafe fn(*mut Operator1_const_ArrayType_ptr),
    pub delete: unsafe fn(*mut Operator1_const_ArrayType_ptr),
    pub Equals: unsafe fn(*const Operator1_const_ArrayType_ptr, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_const_ArrayType_ptr) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_const_ArrayType_ptr, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_const_ArrayType_ptr, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_const_ArrayType_ptr_VTABLE: rt::Const<(rt::VTable<Operator1_const_ArrayType_ptr_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_const_ArrayType_ptr_vtable {
            destroy: Operator1_const_ArrayType_ptr::dtor,
            delete: |p0| unsafe {
                Operator1_const_ArrayType_ptr::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_const_ArrayType_ptr>());
            },
            Equals: Operator1_const_ArrayType_ptr::Equals,
            HashCode: Operator1_const_ArrayType_ptr::HashCode,
            PrintToImpl: Operator1_const_ArrayType_ptr::PrintToImpl,
            PrintParameter: Operator1_const_ArrayType_ptr::PrintParameter,
        },
    },));

impl Operator1_const_ArrayType_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_f64 {
    pub base: Operator,
    pub parameter_: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_f64_vtable {
    pub destroy: unsafe fn(*mut Operator1_f64),
    pub delete: unsafe fn(*mut Operator1_f64),
    pub Equals: unsafe fn(*const Operator1_f64, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_f64) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_f64, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_f64, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_f64_VTABLE: rt::Const<(rt::VTable<Operator1_f64_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_f64_vtable {
        destroy: Operator1_f64::dtor,
        delete: |p0| unsafe {
            Operator1_f64::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_f64>());
        },
        Equals: Operator1_f64::Equals,
        HashCode: Operator1_f64::HashCode,
        PrintToImpl: Operator1_f64::PrintToImpl,
        PrintParameter: Operator1_f64::PrintParameter,
    },
},));

impl Operator1_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_f32 {
    pub base: Operator,
    pub parameter_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_f32_vtable {
    pub destroy: unsafe fn(*mut Operator1_f32),
    pub delete: unsafe fn(*mut Operator1_f32),
    pub Equals: unsafe fn(*const Operator1_f32, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_f32) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_f32, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_f32, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_f32_VTABLE: rt::Const<(rt::VTable<Operator1_f32_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_f32_vtable {
        destroy: Operator1_f32::dtor,
        delete: |p0| unsafe {
            Operator1_f32::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_f32>());
        },
        Equals: Operator1_f32::Equals,
        HashCode: Operator1_f32::HashCode,
        PrintToImpl: Operator1_f32::PrintToImpl,
        PrintParameter: Operator1_f32::PrintParameter,
    },
},));

impl Operator1_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_i32 {
    pub base: Operator,
    pub parameter_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_i32_vtable {
    pub destroy: unsafe fn(*mut Operator1_i32),
    pub delete: unsafe fn(*mut Operator1_i32),
    pub Equals: unsafe fn(*const Operator1_i32, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_i32) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_i32, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_i32, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_i32_VTABLE: rt::Const<(rt::VTable<Operator1_i32_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_i32_vtable {
        destroy: Operator1_i32::dtor,
        delete: |p0| unsafe {
            Operator1_i32::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_i32>());
        },
        Equals: Operator1_i32::Equals,
        HashCode: Operator1_i32::HashCode,
        PrintToImpl: Operator1_i32::PrintToImpl,
        PrintParameter: Operator1_i32::PrintParameter,
    },
},));

impl Operator1_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_isize {
    pub base: Operator,
    pub parameter_: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_isize_vtable {
    pub destroy: unsafe fn(*mut Operator1_isize),
    pub delete: unsafe fn(*mut Operator1_isize),
    pub Equals: unsafe fn(*const Operator1_isize, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_isize) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_isize, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_isize, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_isize_VTABLE: rt::Const<(rt::VTable<Operator1_isize_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_isize_vtable {
        destroy: Operator1_isize::dtor,
        delete: |p0| unsafe {
            Operator1_isize::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_isize>());
        },
        Equals: Operator1_isize::Equals,
        HashCode: Operator1_isize::HashCode,
        PrintToImpl: Operator1_isize::PrintToImpl,
        PrintParameter: Operator1_isize::PrintParameter,
    },
},));

impl Operator1_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_u32 {
    pub base: Operator,
    pub parameter_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_u32_vtable {
    pub destroy: unsafe fn(*mut Operator1_u32),
    pub delete: unsafe fn(*mut Operator1_u32),
    pub Equals: unsafe fn(*const Operator1_u32, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_u32) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_u32, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_u32, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_u32_VTABLE: rt::Const<(rt::VTable<Operator1_u32_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_u32_vtable {
        destroy: Operator1_u32::dtor,
        delete: |p0| unsafe {
            Operator1_u32::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_u32>());
        },
        Equals: Operator1_u32::Equals,
        HashCode: Operator1_u32::HashCode,
        PrintToImpl: Operator1_u32::PrintToImpl,
        PrintParameter: Operator1_u32::PrintParameter,
    },
},));

impl Operator1_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_usize {
    pub base: Operator,
    pub parameter_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_usize_vtable {
    pub destroy: unsafe fn(*mut Operator1_usize),
    pub delete: unsafe fn(*mut Operator1_usize),
    pub Equals: unsafe fn(*const Operator1_usize, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_usize) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_usize, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_usize, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_usize_VTABLE: rt::Const<(rt::VTable<Operator1_usize_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_usize_vtable {
        destroy: Operator1_usize::dtor,
        delete: |p0| unsafe {
            Operator1_usize::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_usize>());
        },
        Equals: Operator1_usize::Equals,
        HashCode: Operator1_usize::HashCode,
        PrintToImpl: Operator1_usize::PrintToImpl,
        PrintParameter: Operator1_usize::PrintParameter,
    },
},));

impl Operator1_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_AtomicMemoryOrder {
    pub base: Operator,
    pub parameter_: AtomicMemoryOrder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_AtomicMemoryOrder_vtable {
    pub destroy: unsafe fn(*mut Operator1_AtomicMemoryOrder),
    pub delete: unsafe fn(*mut Operator1_AtomicMemoryOrder),
    pub Equals: unsafe fn(*const Operator1_AtomicMemoryOrder, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_AtomicMemoryOrder) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_AtomicMemoryOrder, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_AtomicMemoryOrder, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_AtomicMemoryOrder_VTABLE: rt::Const<(rt::VTable<Operator1_AtomicMemoryOrder_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_AtomicMemoryOrder_vtable {
            destroy: Operator1_AtomicMemoryOrder::dtor,
            delete: |p0| unsafe {
                Operator1_AtomicMemoryOrder::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_AtomicMemoryOrder>());
            },
            Equals: Operator1_AtomicMemoryOrder::Equals,
            HashCode: Operator1_AtomicMemoryOrder::HashCode,
            PrintToImpl: Operator1_AtomicMemoryOrder::PrintToImpl,
            PrintParameter: Operator1_AtomicMemoryOrder::PrintParameter,
        },
    },));

impl Operator1_AtomicMemoryOrder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_BranchHint {
    pub base: Operator,
    pub parameter_: BranchHint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_BranchHint_vtable {
    pub destroy: unsafe fn(*mut Operator1_BranchHint),
    pub delete: unsafe fn(*mut Operator1_BranchHint),
    pub Equals: unsafe fn(*const Operator1_BranchHint, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_BranchHint) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_BranchHint, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_BranchHint, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_BranchHint_VTABLE: rt::Const<(rt::VTable<Operator1_BranchHint_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_BranchHint_vtable {
            destroy: Operator1_BranchHint::dtor,
            delete: |p0| unsafe {
                Operator1_BranchHint::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_BranchHint>());
            },
            Equals: Operator1_BranchHint::Equals,
            HashCode: Operator1_BranchHint::HashCode,
            PrintToImpl: Operator1_BranchHint::PrintToImpl,
            PrintParameter: Operator1_BranchHint::PrintParameter,
        },
    },));

impl Operator1_BranchHint {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ConvertReceiverMode {
    pub base: Operator,
    pub parameter_: ConvertReceiverMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ConvertReceiverMode_vtable {
    pub destroy: unsafe fn(*mut Operator1_ConvertReceiverMode),
    pub delete: unsafe fn(*mut Operator1_ConvertReceiverMode),
    pub Equals: unsafe fn(*const Operator1_ConvertReceiverMode, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_ConvertReceiverMode) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_ConvertReceiverMode, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_ConvertReceiverMode, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_ConvertReceiverMode_VTABLE: rt::Const<(rt::VTable<Operator1_ConvertReceiverMode_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_ConvertReceiverMode_vtable {
            destroy: Operator1_ConvertReceiverMode::dtor,
            delete: |p0| unsafe {
                Operator1_ConvertReceiverMode::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_ConvertReceiverMode>());
            },
            Equals: Operator1_ConvertReceiverMode::Equals,
            HashCode: Operator1_ConvertReceiverMode::HashCode,
            PrintToImpl: Operator1_ConvertReceiverMode::PrintToImpl,
            PrintParameter: Operator1_ConvertReceiverMode::PrintParameter,
        },
    },));

impl Operator1_ConvertReceiverMode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CreateArgumentsType {
    pub base: Operator,
    pub parameter_: CreateArgumentsType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CreateArgumentsType_vtable {
    pub destroy: unsafe fn(*mut Operator1_CreateArgumentsType),
    pub delete: unsafe fn(*mut Operator1_CreateArgumentsType),
    pub Equals: unsafe fn(*const Operator1_CreateArgumentsType, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_CreateArgumentsType) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_CreateArgumentsType, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_CreateArgumentsType, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_CreateArgumentsType_VTABLE: rt::Const<(rt::VTable<Operator1_CreateArgumentsType_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_CreateArgumentsType_vtable {
            destroy: Operator1_CreateArgumentsType::dtor,
            delete: |p0| unsafe {
                Operator1_CreateArgumentsType::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_CreateArgumentsType>());
            },
            Equals: Operator1_CreateArgumentsType::Equals,
            HashCode: Operator1_CreateArgumentsType::HashCode,
            PrintToImpl: Operator1_CreateArgumentsType::PrintToImpl,
            PrintParameter: Operator1_CreateArgumentsType::PrintParameter,
        },
    },));

impl Operator1_CreateArgumentsType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ElementsKind {
    pub base: Operator,
    pub parameter_: ElementsKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ElementsKind_vtable {
    pub destroy: unsafe fn(*mut Operator1_ElementsKind),
    pub delete: unsafe fn(*mut Operator1_ElementsKind),
    pub Equals: unsafe fn(*const Operator1_ElementsKind, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_ElementsKind) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_ElementsKind, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_ElementsKind, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_ElementsKind_VTABLE: rt::Const<(rt::VTable<Operator1_ElementsKind_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_ElementsKind_vtable {
            destroy: Operator1_ElementsKind::dtor,
            delete: |p0| unsafe {
                Operator1_ElementsKind::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_ElementsKind>());
            },
            Equals: Operator1_ElementsKind::Equals,
            HashCode: Operator1_ElementsKind::HashCode,
            PrintToImpl: Operator1_ElementsKind::PrintToImpl,
            PrintParameter: Operator1_ElementsKind::PrintParameter,
        },
    },));

impl Operator1_ElementsKind {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ExternalArrayType {
    pub base: Operator,
    pub parameter_: ExternalArrayType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ExternalArrayType_vtable {
    pub destroy: unsafe fn(*mut Operator1_ExternalArrayType),
    pub delete: unsafe fn(*mut Operator1_ExternalArrayType),
    pub Equals: unsafe fn(*const Operator1_ExternalArrayType, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_ExternalArrayType) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_ExternalArrayType, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_ExternalArrayType, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_ExternalArrayType_VTABLE: rt::Const<(rt::VTable<Operator1_ExternalArrayType_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_ExternalArrayType_vtable {
            destroy: Operator1_ExternalArrayType::dtor,
            delete: |p0| unsafe {
                Operator1_ExternalArrayType::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_ExternalArrayType>());
            },
            Equals: Operator1_ExternalArrayType::Equals,
            HashCode: Operator1_ExternalArrayType::HashCode,
            PrintToImpl: Operator1_ExternalArrayType::PrintToImpl,
            PrintParameter: Operator1_ExternalArrayType::PrintParameter,
        },
    },));

impl Operator1_ExternalArrayType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ExternalReference {
    pub base: Operator,
    pub parameter_: ExternalReference,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ExternalReference_vtable {
    pub destroy: unsafe fn(*mut Operator1_ExternalReference),
    pub delete: unsafe fn(*mut Operator1_ExternalReference),
    pub Equals: unsafe fn(*const Operator1_ExternalReference, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_ExternalReference) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_ExternalReference, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_ExternalReference, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_ExternalReference_VTABLE: rt::Const<(rt::VTable<Operator1_ExternalReference_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_ExternalReference_vtable {
            destroy: Operator1_ExternalReference::dtor,
            delete: |p0| unsafe {
                Operator1_ExternalReference::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_ExternalReference>());
            },
            Equals: Operator1_ExternalReference::Equals,
            HashCode: Operator1_ExternalReference::HashCode,
            PrintToImpl: Operator1_ExternalReference::PrintToImpl,
            PrintParameter: Operator1_ExternalReference::PrintParameter,
        },
    },));

impl Operator1_ExternalReference {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_Float64 {
    pub base: Operator,
    pub parameter_: Float64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_Float64_vtable {
    pub destroy: unsafe fn(*mut Operator1_Float64),
    pub delete: unsafe fn(*mut Operator1_Float64),
    pub Equals: unsafe fn(*const Operator1_Float64, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_Float64) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_Float64, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_Float64, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_Float64_VTABLE: rt::Const<(rt::VTable<Operator1_Float64_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_Float64_vtable {
            destroy: Operator1_Float64::dtor,
            delete: |p0| unsafe {
                Operator1_Float64::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_Float64>());
            },
            Equals: Operator1_Float64::Equals,
            HashCode: Operator1_Float64::HashCode,
            PrintToImpl: Operator1_Float64::PrintToImpl,
            PrintParameter: Operator1_Float64::PrintParameter,
        },
    },));

impl Operator1_Float64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_Handle_FeedbackCell {
    pub base: Operator,
    pub parameter_: Handle_FeedbackCell,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_Handle_FeedbackCell_vtable {
    pub destroy: unsafe fn(*mut Operator1_Handle_FeedbackCell),
    pub delete: unsafe fn(*mut Operator1_Handle_FeedbackCell),
    pub Equals: unsafe fn(*const Operator1_Handle_FeedbackCell, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_Handle_FeedbackCell) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_Handle_FeedbackCell, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_Handle_FeedbackCell, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_Handle_FeedbackCell_VTABLE: rt::Const<(rt::VTable<Operator1_Handle_FeedbackCell_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_Handle_FeedbackCell_vtable {
            destroy: Operator1_Handle_FeedbackCell::dtor,
            delete: |p0| unsafe {
                Operator1_Handle_FeedbackCell::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_Handle_FeedbackCell>());
            },
            Equals: Operator1_Handle_FeedbackCell::Equals,
            HashCode: Operator1_Handle_FeedbackCell::HashCode,
            PrintToImpl: Operator1_Handle_FeedbackCell::PrintToImpl,
            PrintParameter: Operator1_Handle_FeedbackCell::PrintParameter,
        },
    },));

impl Operator1_Handle_FeedbackCell {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_Handle_HeapObject {
    pub base: Operator,
    pub parameter_: Handle_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_Handle_HeapObject_vtable {
    pub destroy: unsafe fn(*mut Operator1_Handle_HeapObject),
    pub delete: unsafe fn(*mut Operator1_Handle_HeapObject),
    pub Equals: unsafe fn(*const Operator1_Handle_HeapObject, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_Handle_HeapObject) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_Handle_HeapObject, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_Handle_HeapObject, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_Handle_HeapObject_VTABLE: rt::Const<(rt::VTable<Operator1_Handle_HeapObject_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_Handle_HeapObject_vtable {
            destroy: Operator1_Handle_HeapObject::dtor,
            delete: |p0| unsafe {
                Operator1_Handle_HeapObject::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_Handle_HeapObject>());
            },
            Equals: Operator1_Handle_HeapObject::Equals,
            HashCode: Operator1_Handle_HeapObject::HashCode,
            PrintToImpl: Operator1_Handle_HeapObject::PrintToImpl,
            PrintParameter: Operator1_Handle_HeapObject::PrintParameter,
        },
    },));

impl Operator1_Handle_HeapObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_MachineRepresentation {
    pub base: Operator,
    pub parameter_: MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_MachineRepresentation_vtable {
    pub destroy: unsafe fn(*mut Operator1_MachineRepresentation),
    pub delete: unsafe fn(*mut Operator1_MachineRepresentation),
    pub Equals: unsafe fn(*const Operator1_MachineRepresentation, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_MachineRepresentation) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_MachineRepresentation, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_MachineRepresentation, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_MachineRepresentation_VTABLE: rt::Const<(rt::VTable<Operator1_MachineRepresentation_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_MachineRepresentation_vtable {
            destroy: Operator1_MachineRepresentation::dtor,
            delete: |p0| unsafe {
                Operator1_MachineRepresentation::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_MachineRepresentation>());
            },
            Equals: Operator1_MachineRepresentation::Equals,
            HashCode: Operator1_MachineRepresentation::HashCode,
            PrintToImpl: Operator1_MachineRepresentation::PrintToImpl,
            PrintParameter: Operator1_MachineRepresentation::PrintParameter,
        },
    },));

impl Operator1_MachineRepresentation {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_MachineType {
    pub base: Operator,
    pub parameter_: MachineType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_MachineType_vtable {
    pub destroy: unsafe fn(*mut Operator1_MachineType),
    pub delete: unsafe fn(*mut Operator1_MachineType),
    pub Equals: unsafe fn(*const Operator1_MachineType, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_MachineType) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_MachineType, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_MachineType, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_MachineType_VTABLE: rt::Const<(rt::VTable<Operator1_MachineType_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_MachineType_vtable {
            destroy: Operator1_MachineType::dtor,
            delete: |p0| unsafe {
                Operator1_MachineType::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_MachineType>());
            },
            Equals: Operator1_MachineType::Equals,
            HashCode: Operator1_MachineType::HashCode,
            PrintToImpl: Operator1_MachineType::PrintToImpl,
            PrintParameter: Operator1_MachineType::PrintParameter,
        },
    },));

impl Operator1_MachineType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_SilenceNanMode {
    pub base: Operator,
    pub parameter_: SilenceNanMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_SilenceNanMode_vtable {
    pub destroy: unsafe fn(*mut Operator1_SilenceNanMode),
    pub delete: unsafe fn(*mut Operator1_SilenceNanMode),
    pub Equals: unsafe fn(*const Operator1_SilenceNanMode, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_SilenceNanMode) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_SilenceNanMode, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_SilenceNanMode, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_SilenceNanMode_VTABLE: rt::Const<(rt::VTable<Operator1_SilenceNanMode_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_SilenceNanMode_vtable {
            destroy: Operator1_SilenceNanMode::dtor,
            delete: |p0| unsafe {
                Operator1_SilenceNanMode::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_SilenceNanMode>());
            },
            Equals: Operator1_SilenceNanMode::Equals,
            HashCode: Operator1_SilenceNanMode::HashCode,
            PrintToImpl: Operator1_SilenceNanMode::PrintToImpl,
            PrintParameter: Operator1_SilenceNanMode::PrintParameter,
        },
    },));

impl Operator1_SilenceNanMode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ZoneCompactSet_MapRef {
    pub base: Operator,
    pub parameter_: ZoneCompactSet_MapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ZoneCompactSet_MapRef_vtable {
    pub destroy: unsafe fn(*mut Operator1_ZoneCompactSet_MapRef),
    pub delete: unsafe fn(*mut Operator1_ZoneCompactSet_MapRef),
    pub Equals: unsafe fn(*const Operator1_ZoneCompactSet_MapRef, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_ZoneCompactSet_MapRef) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_ZoneCompactSet_MapRef, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_ZoneCompactSet_MapRef, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_ZoneCompactSet_MapRef_VTABLE: rt::Const<(rt::VTable<Operator1_ZoneCompactSet_MapRef_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_ZoneCompactSet_MapRef_vtable {
            destroy: Operator1_ZoneCompactSet_MapRef::dtor,
            delete: |p0| unsafe {
                Operator1_ZoneCompactSet_MapRef::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_ZoneCompactSet_MapRef>());
            },
            Equals: Operator1_ZoneCompactSet_MapRef::Equals,
            HashCode: Operator1_ZoneCompactSet_MapRef::HashCode,
            PrintToImpl: Operator1_ZoneCompactSet_MapRef::PrintToImpl,
            PrintParameter: Operator1_ZoneCompactSet_MapRef::PrintParameter,
        },
    },));

impl Operator1_ZoneCompactSet_MapRef {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_4b7a {
    pub base: Operator,
    pub parameter_: TransitionAndStoreElementParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_4b7a_vtable {
    pub destroy: unsafe fn(*mut Operator1_4b7a),
    pub delete: unsafe fn(*mut Operator1_4b7a),
    pub Equals: unsafe fn(*const Operator1_4b7a, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_4b7a) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_4b7a, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_4b7a, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_4b7a_VTABLE: rt::Const<(rt::VTable<Operator1_4b7a_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_4b7a_vtable {
        destroy: Operator1_4b7a::dtor,
        delete: |p0| unsafe {
            Operator1_4b7a::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_4b7a>());
        },
        Equals: Operator1_4b7a::Equals,
        HashCode: Operator1_4b7a::HashCode,
        PrintToImpl: Operator1_4b7a::PrintToImpl,
        PrintParameter: Operator1_4b7a::PrintParameter,
    },
},));

impl Operator1_4b7a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_6b58 {
    pub base: Operator,
    pub parameter_: TransitionAndStoreNonNumberElementParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_6b58_vtable {
    pub destroy: unsafe fn(*mut Operator1_6b58),
    pub delete: unsafe fn(*mut Operator1_6b58),
    pub Equals: unsafe fn(*const Operator1_6b58, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_6b58) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_6b58, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_6b58, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_6b58_VTABLE: rt::Const<(rt::VTable<Operator1_6b58_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_6b58_vtable {
        destroy: Operator1_6b58::dtor,
        delete: |p0| unsafe {
            Operator1_6b58::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_6b58>());
        },
        Equals: Operator1_6b58::Equals,
        HashCode: Operator1_6b58::HashCode,
        PrintToImpl: Operator1_6b58::PrintToImpl,
        PrintParameter: Operator1_6b58::PrintParameter,
    },
},));

impl Operator1_6b58 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_f154 {
    pub base: Operator,
    pub parameter_: TransitionAndStoreNumberElementParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_f154_vtable {
    pub destroy: unsafe fn(*mut Operator1_f154),
    pub delete: unsafe fn(*mut Operator1_f154),
    pub Equals: unsafe fn(*const Operator1_f154, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_f154) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_f154, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_f154, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_f154_VTABLE: rt::Const<(rt::VTable<Operator1_f154_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_f154_vtable {
        destroy: Operator1_f154::dtor,
        delete: |p0| unsafe {
            Operator1_f154::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_f154>());
        },
        Equals: Operator1_f154::Equals,
        HashCode: Operator1_f154::HashCode,
        PrintToImpl: Operator1_f154::PrintToImpl,
        PrintParameter: Operator1_f154::PrintParameter,
    },
},));

impl Operator1_f154 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_AllocateParameters {
    pub base: Operator,
    pub parameter_: AllocateParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_AllocateParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_AllocateParameters),
    pub delete: unsafe fn(*mut Operator1_AllocateParameters),
    pub Equals: unsafe fn(*const Operator1_AllocateParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_AllocateParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_AllocateParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_AllocateParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_AllocateParameters_VTABLE: rt::Const<(rt::VTable<Operator1_AllocateParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_AllocateParameters_vtable {
            destroy: Operator1_AllocateParameters::dtor,
            delete: |p0| unsafe {
                Operator1_AllocateParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_AllocateParameters>());
            },
            Equals: Operator1_AllocateParameters::Equals,
            HashCode: Operator1_AllocateParameters::HashCode,
            PrintToImpl: Operator1_AllocateParameters::PrintToImpl,
            PrintParameter: Operator1_AllocateParameters::PrintParameter,
        },
    },));

impl Operator1_AllocateParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_AssertNotNullParameters {
    pub base: Operator,
    pub parameter_: AssertNotNullParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_AssertNotNullParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_AssertNotNullParameters),
    pub delete: unsafe fn(*mut Operator1_AssertNotNullParameters),
    pub Equals: unsafe fn(*const Operator1_AssertNotNullParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_AssertNotNullParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_AssertNotNullParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_AssertNotNullParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_AssertNotNullParameters_VTABLE: rt::Const<
    (rt::VTable<Operator1_AssertNotNullParameters_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_AssertNotNullParameters_vtable {
        destroy: Operator1_AssertNotNullParameters::dtor,
        delete: |p0| unsafe {
            Operator1_AssertNotNullParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_AssertNotNullParameters>());
        },
        Equals: Operator1_AssertNotNullParameters::Equals,
        HashCode: Operator1_AssertNotNullParameters::HashCode,
        PrintToImpl: Operator1_AssertNotNullParameters::PrintToImpl,
        PrintParameter: Operator1_AssertNotNullParameters::PrintParameter,
    },
},));

impl Operator1_AssertNotNullParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_AssertParameters {
    pub base: Operator,
    pub parameter_: AssertParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_AssertParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_AssertParameters),
    pub delete: unsafe fn(*mut Operator1_AssertParameters),
    pub Equals: unsafe fn(*const Operator1_AssertParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_AssertParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_AssertParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_AssertParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_AssertParameters_VTABLE: rt::Const<(rt::VTable<Operator1_AssertParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_AssertParameters_vtable {
            destroy: Operator1_AssertParameters::dtor,
            delete: |p0| unsafe {
                Operator1_AssertParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_AssertParameters>());
            },
            Equals: Operator1_AssertParameters::Equals,
            HashCode: Operator1_AssertParameters::HashCode,
            PrintToImpl: Operator1_AssertParameters::PrintToImpl,
            PrintParameter: Operator1_AssertParameters::PrintParameter,
        },
    },));

impl Operator1_AssertParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_AtomicLoadParameters {
    pub base: Operator,
    pub parameter_: AtomicLoadParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_AtomicLoadParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_AtomicLoadParameters),
    pub delete: unsafe fn(*mut Operator1_AtomicLoadParameters),
    pub Equals: unsafe fn(*const Operator1_AtomicLoadParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_AtomicLoadParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_AtomicLoadParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_AtomicLoadParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_AtomicLoadParameters_VTABLE: rt::Const<(rt::VTable<Operator1_AtomicLoadParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_AtomicLoadParameters_vtable {
            destroy: Operator1_AtomicLoadParameters::dtor,
            delete: |p0| unsafe {
                Operator1_AtomicLoadParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_AtomicLoadParameters>());
            },
            Equals: Operator1_AtomicLoadParameters::Equals,
            HashCode: Operator1_AtomicLoadParameters::HashCode,
            PrintToImpl: Operator1_AtomicLoadParameters::PrintToImpl,
            PrintParameter: Operator1_AtomicLoadParameters::PrintParameter,
        },
    },));

impl Operator1_AtomicLoadParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_AtomicOpParameters {
    pub base: Operator,
    pub parameter_: AtomicOpParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_AtomicOpParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_AtomicOpParameters),
    pub delete: unsafe fn(*mut Operator1_AtomicOpParameters),
    pub Equals: unsafe fn(*const Operator1_AtomicOpParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_AtomicOpParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_AtomicOpParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_AtomicOpParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_AtomicOpParameters_VTABLE: rt::Const<(rt::VTable<Operator1_AtomicOpParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_AtomicOpParameters_vtable {
            destroy: Operator1_AtomicOpParameters::dtor,
            delete: |p0| unsafe {
                Operator1_AtomicOpParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_AtomicOpParameters>());
            },
            Equals: Operator1_AtomicOpParameters::Equals,
            HashCode: Operator1_AtomicOpParameters::HashCode,
            PrintToImpl: Operator1_AtomicOpParameters::PrintToImpl,
            PrintParameter: Operator1_AtomicOpParameters::PrintParameter,
        },
    },));

impl Operator1_AtomicOpParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_AtomicStoreParameters {
    pub base: Operator,
    pub parameter_: AtomicStoreParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_AtomicStoreParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_AtomicStoreParameters),
    pub delete: unsafe fn(*mut Operator1_AtomicStoreParameters),
    pub Equals: unsafe fn(*const Operator1_AtomicStoreParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_AtomicStoreParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_AtomicStoreParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_AtomicStoreParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_AtomicStoreParameters_VTABLE: rt::Const<(rt::VTable<Operator1_AtomicStoreParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_AtomicStoreParameters_vtable {
            destroy: Operator1_AtomicStoreParameters::dtor,
            delete: |p0| unsafe {
                Operator1_AtomicStoreParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_AtomicStoreParameters>());
            },
            Equals: Operator1_AtomicStoreParameters::Equals,
            HashCode: Operator1_AtomicStoreParameters::HashCode,
            PrintToImpl: Operator1_AtomicStoreParameters::PrintToImpl,
            PrintParameter: Operator1_AtomicStoreParameters::PrintParameter,
        },
    },));

impl Operator1_AtomicStoreParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_BigIntOperationHint {
    pub base: Operator,
    pub parameter_: BigIntOperationHint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_BigIntOperationHint_vtable {
    pub destroy: unsafe fn(*mut Operator1_BigIntOperationHint),
    pub delete: unsafe fn(*mut Operator1_BigIntOperationHint),
    pub Equals: unsafe fn(*const Operator1_BigIntOperationHint, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_BigIntOperationHint) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_BigIntOperationHint, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_BigIntOperationHint, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_BigIntOperationHint_VTABLE: rt::Const<(rt::VTable<Operator1_BigIntOperationHint_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_BigIntOperationHint_vtable {
            destroy: Operator1_BigIntOperationHint::dtor,
            delete: |p0| unsafe {
                Operator1_BigIntOperationHint::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_BigIntOperationHint>());
            },
            Equals: Operator1_BigIntOperationHint::Equals,
            HashCode: Operator1_BigIntOperationHint::HashCode,
            PrintToImpl: Operator1_BigIntOperationHint::PrintToImpl,
            PrintParameter: Operator1_BigIntOperationHint::PrintParameter,
        },
    },));

impl Operator1_BigIntOperationHint {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_BigIntOperationParameters {
    pub base: Operator,
    pub parameter_: BigIntOperationParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_BigIntOperationParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_BigIntOperationParameters),
    pub delete: unsafe fn(*mut Operator1_BigIntOperationParameters),
    pub Equals: unsafe fn(*const Operator1_BigIntOperationParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_BigIntOperationParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_BigIntOperationParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_BigIntOperationParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_BigIntOperationParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_BigIntOperationParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_BigIntOperationParameters_vtable {
        destroy: Operator1_BigIntOperationParameters::dtor,
        delete: |p0| unsafe {
            Operator1_BigIntOperationParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_BigIntOperationParameters>());
        },
        Equals: Operator1_BigIntOperationParameters::Equals,
        HashCode: Operator1_BigIntOperationParameters::HashCode,
        PrintToImpl: Operator1_BigIntOperationParameters::PrintToImpl,
        PrintParameter: Operator1_BigIntOperationParameters::PrintParameter,
    },
},));

impl Operator1_BigIntOperationParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_BranchParameters {
    pub base: Operator,
    pub parameter_: BranchParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_BranchParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_BranchParameters),
    pub delete: unsafe fn(*mut Operator1_BranchParameters),
    pub Equals: unsafe fn(*const Operator1_BranchParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_BranchParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_BranchParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_BranchParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_BranchParameters_VTABLE: rt::Const<(rt::VTable<Operator1_BranchParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_BranchParameters_vtable {
            destroy: Operator1_BranchParameters::dtor,
            delete: |p0| unsafe {
                Operator1_BranchParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_BranchParameters>());
            },
            Equals: Operator1_BranchParameters::Equals,
            HashCode: Operator1_BranchParameters::HashCode,
            PrintToImpl: Operator1_BranchParameters::PrintToImpl,
            PrintParameter: Operator1_BranchParameters::PrintParameter,
        },
    },));

impl Operator1_BranchParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CallForwardVarargsParameters {
    pub base: Operator,
    pub parameter_: CallForwardVarargsParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CallForwardVarargsParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_CallForwardVarargsParameters),
    pub delete: unsafe fn(*mut Operator1_CallForwardVarargsParameters),
    pub Equals: unsafe fn(*const Operator1_CallForwardVarargsParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_CallForwardVarargsParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_CallForwardVarargsParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_CallForwardVarargsParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_CallForwardVarargsParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_CallForwardVarargsParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_CallForwardVarargsParameters_vtable {
        destroy: Operator1_CallForwardVarargsParameters::dtor,
        delete: |p0| unsafe {
            Operator1_CallForwardVarargsParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_CallForwardVarargsParameters>());
        },
        Equals: Operator1_CallForwardVarargsParameters::Equals,
        HashCode: Operator1_CallForwardVarargsParameters::HashCode,
        PrintToImpl: Operator1_CallForwardVarargsParameters::PrintToImpl,
        PrintParameter: Operator1_CallForwardVarargsParameters::PrintParameter,
    },
},));

impl Operator1_CallForwardVarargsParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CallParameters {
    pub base: Operator,
    pub parameter_: CallParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CallParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_CallParameters),
    pub delete: unsafe fn(*mut Operator1_CallParameters),
    pub Equals: unsafe fn(*const Operator1_CallParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_CallParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_CallParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_CallParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_CallParameters_VTABLE: rt::Const<(rt::VTable<Operator1_CallParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_CallParameters_vtable {
            destroy: Operator1_CallParameters::dtor,
            delete: |p0| unsafe {
                Operator1_CallParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_CallParameters>());
            },
            Equals: Operator1_CallParameters::Equals,
            HashCode: Operator1_CallParameters::HashCode,
            PrintToImpl: Operator1_CallParameters::PrintToImpl,
            PrintParameter: Operator1_CallParameters::PrintParameter,
        },
    },));

impl Operator1_CallParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CallRuntimeParameters {
    pub base: Operator,
    pub parameter_: CallRuntimeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CallRuntimeParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_CallRuntimeParameters),
    pub delete: unsafe fn(*mut Operator1_CallRuntimeParameters),
    pub Equals: unsafe fn(*const Operator1_CallRuntimeParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_CallRuntimeParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_CallRuntimeParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_CallRuntimeParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_CallRuntimeParameters_VTABLE: rt::Const<(rt::VTable<Operator1_CallRuntimeParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_CallRuntimeParameters_vtable {
            destroy: Operator1_CallRuntimeParameters::dtor,
            delete: |p0| unsafe {
                Operator1_CallRuntimeParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_CallRuntimeParameters>());
            },
            Equals: Operator1_CallRuntimeParameters::Equals,
            HashCode: Operator1_CallRuntimeParameters::HashCode,
            PrintToImpl: Operator1_CallRuntimeParameters::PrintToImpl,
            PrintParameter: Operator1_CallRuntimeParameters::PrintParameter,
        },
    },));

impl Operator1_CallRuntimeParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CheckBoundsParameters {
    pub base: Operator,
    pub parameter_: CheckBoundsParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CheckBoundsParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_CheckBoundsParameters),
    pub delete: unsafe fn(*mut Operator1_CheckBoundsParameters),
    pub Equals: unsafe fn(*const Operator1_CheckBoundsParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_CheckBoundsParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_CheckBoundsParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_CheckBoundsParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_CheckBoundsParameters_VTABLE: rt::Const<(rt::VTable<Operator1_CheckBoundsParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_CheckBoundsParameters_vtable {
            destroy: Operator1_CheckBoundsParameters::dtor,
            delete: |p0| unsafe {
                Operator1_CheckBoundsParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_CheckBoundsParameters>());
            },
            Equals: Operator1_CheckBoundsParameters::Equals,
            HashCode: Operator1_CheckBoundsParameters::HashCode,
            PrintToImpl: Operator1_CheckBoundsParameters::PrintToImpl,
            PrintParameter: Operator1_CheckBoundsParameters::PrintParameter,
        },
    },));

impl Operator1_CheckBoundsParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CheckFloat64HoleParameters {
    pub base: Operator,
    pub parameter_: CheckFloat64HoleParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CheckFloat64HoleParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_CheckFloat64HoleParameters),
    pub delete: unsafe fn(*mut Operator1_CheckFloat64HoleParameters),
    pub Equals: unsafe fn(*const Operator1_CheckFloat64HoleParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_CheckFloat64HoleParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_CheckFloat64HoleParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_CheckFloat64HoleParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_CheckFloat64HoleParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_CheckFloat64HoleParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_CheckFloat64HoleParameters_vtable {
        destroy: Operator1_CheckFloat64HoleParameters::dtor,
        delete: |p0| unsafe {
            Operator1_CheckFloat64HoleParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_CheckFloat64HoleParameters>());
        },
        Equals: Operator1_CheckFloat64HoleParameters::Equals,
        HashCode: Operator1_CheckFloat64HoleParameters::HashCode,
        PrintToImpl: Operator1_CheckFloat64HoleParameters::PrintToImpl,
        PrintParameter: Operator1_CheckFloat64HoleParameters::PrintParameter,
    },
},));

impl Operator1_CheckFloat64HoleParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CheckForMinusZeroMode {
    pub base: Operator,
    pub parameter_: CheckForMinusZeroMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CheckForMinusZeroMode_vtable {
    pub destroy: unsafe fn(*mut Operator1_CheckForMinusZeroMode),
    pub delete: unsafe fn(*mut Operator1_CheckForMinusZeroMode),
    pub Equals: unsafe fn(*const Operator1_CheckForMinusZeroMode, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_CheckForMinusZeroMode) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_CheckForMinusZeroMode, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_CheckForMinusZeroMode, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_CheckForMinusZeroMode_VTABLE: rt::Const<(rt::VTable<Operator1_CheckForMinusZeroMode_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_CheckForMinusZeroMode_vtable {
            destroy: Operator1_CheckForMinusZeroMode::dtor,
            delete: |p0| unsafe {
                Operator1_CheckForMinusZeroMode::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_CheckForMinusZeroMode>());
            },
            Equals: Operator1_CheckForMinusZeroMode::Equals,
            HashCode: Operator1_CheckForMinusZeroMode::HashCode,
            PrintToImpl: Operator1_CheckForMinusZeroMode::PrintToImpl,
            PrintParameter: Operator1_CheckForMinusZeroMode::PrintParameter,
        },
    },));

impl Operator1_CheckForMinusZeroMode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CheckHomomorphicParameters {
    pub base: Operator,
    pub parameter_: CheckHomomorphicParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CheckHomomorphicParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_CheckHomomorphicParameters),
    pub delete: unsafe fn(*mut Operator1_CheckHomomorphicParameters),
    pub Equals: unsafe fn(*const Operator1_CheckHomomorphicParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_CheckHomomorphicParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_CheckHomomorphicParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_CheckHomomorphicParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_CheckHomomorphicParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_CheckHomomorphicParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_CheckHomomorphicParameters_vtable {
        destroy: Operator1_CheckHomomorphicParameters::dtor,
        delete: |p0| unsafe {
            Operator1_CheckHomomorphicParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_CheckHomomorphicParameters>());
        },
        Equals: Operator1_CheckHomomorphicParameters::Equals,
        HashCode: Operator1_CheckHomomorphicParameters::HashCode,
        PrintToImpl: Operator1_CheckHomomorphicParameters::PrintToImpl,
        PrintParameter: Operator1_CheckHomomorphicParameters::PrintParameter,
    },
},));

impl Operator1_CheckHomomorphicParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CheckIfParameters {
    pub base: Operator,
    pub parameter_: CheckIfParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CheckIfParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_CheckIfParameters),
    pub delete: unsafe fn(*mut Operator1_CheckIfParameters),
    pub Equals: unsafe fn(*const Operator1_CheckIfParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_CheckIfParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_CheckIfParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_CheckIfParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_CheckIfParameters_VTABLE: rt::Const<(rt::VTable<Operator1_CheckIfParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_CheckIfParameters_vtable {
            destroy: Operator1_CheckIfParameters::dtor,
            delete: |p0| unsafe {
                Operator1_CheckIfParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_CheckIfParameters>());
            },
            Equals: Operator1_CheckIfParameters::Equals,
            HashCode: Operator1_CheckIfParameters::HashCode,
            PrintToImpl: Operator1_CheckIfParameters::PrintToImpl,
            PrintParameter: Operator1_CheckIfParameters::PrintParameter,
        },
    },));

impl Operator1_CheckIfParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CheckMapsParameters {
    pub base: Operator,
    pub parameter_: CheckMapsParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CheckMapsParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_CheckMapsParameters),
    pub delete: unsafe fn(*mut Operator1_CheckMapsParameters),
    pub Equals: unsafe fn(*const Operator1_CheckMapsParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_CheckMapsParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_CheckMapsParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_CheckMapsParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_CheckMapsParameters_VTABLE: rt::Const<(rt::VTable<Operator1_CheckMapsParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_CheckMapsParameters_vtable {
            destroy: Operator1_CheckMapsParameters::dtor,
            delete: |p0| unsafe {
                Operator1_CheckMapsParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_CheckMapsParameters>());
            },
            Equals: Operator1_CheckMapsParameters::Equals,
            HashCode: Operator1_CheckMapsParameters::HashCode,
            PrintToImpl: Operator1_CheckMapsParameters::PrintToImpl,
            PrintParameter: Operator1_CheckMapsParameters::PrintParameter,
        },
    },));

impl Operator1_CheckMapsParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CheckMinusZeroParameters {
    pub base: Operator,
    pub parameter_: CheckMinusZeroParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CheckMinusZeroParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_CheckMinusZeroParameters),
    pub delete: unsafe fn(*mut Operator1_CheckMinusZeroParameters),
    pub Equals: unsafe fn(*const Operator1_CheckMinusZeroParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_CheckMinusZeroParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_CheckMinusZeroParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_CheckMinusZeroParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_CheckMinusZeroParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_CheckMinusZeroParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_CheckMinusZeroParameters_vtable {
        destroy: Operator1_CheckMinusZeroParameters::dtor,
        delete: |p0| unsafe {
            Operator1_CheckMinusZeroParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_CheckMinusZeroParameters>());
        },
        Equals: Operator1_CheckMinusZeroParameters::Equals,
        HashCode: Operator1_CheckMinusZeroParameters::HashCode,
        PrintToImpl: Operator1_CheckMinusZeroParameters::PrintToImpl,
        PrintParameter: Operator1_CheckMinusZeroParameters::PrintParameter,
    },
},));

impl Operator1_CheckMinusZeroParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CheckParameters {
    pub base: Operator,
    pub parameter_: CheckParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CheckParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_CheckParameters),
    pub delete: unsafe fn(*mut Operator1_CheckParameters),
    pub Equals: unsafe fn(*const Operator1_CheckParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_CheckParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_CheckParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_CheckParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_CheckParameters_VTABLE: rt::Const<(rt::VTable<Operator1_CheckParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_CheckParameters_vtable {
            destroy: Operator1_CheckParameters::dtor,
            delete: |p0| unsafe {
                Operator1_CheckParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_CheckParameters>());
            },
            Equals: Operator1_CheckParameters::Equals,
            HashCode: Operator1_CheckParameters::HashCode,
            PrintToImpl: Operator1_CheckParameters::PrintToImpl,
            PrintParameter: Operator1_CheckParameters::PrintParameter,
        },
    },));

impl Operator1_CheckParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CheckTaggedInputParameters {
    pub base: Operator,
    pub parameter_: CheckTaggedInputParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CheckTaggedInputParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_CheckTaggedInputParameters),
    pub delete: unsafe fn(*mut Operator1_CheckTaggedInputParameters),
    pub Equals: unsafe fn(*const Operator1_CheckTaggedInputParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_CheckTaggedInputParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_CheckTaggedInputParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_CheckTaggedInputParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_CheckTaggedInputParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_CheckTaggedInputParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_CheckTaggedInputParameters_vtable {
        destroy: Operator1_CheckTaggedInputParameters::dtor,
        delete: |p0| unsafe {
            Operator1_CheckTaggedInputParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_CheckTaggedInputParameters>());
        },
        Equals: Operator1_CheckTaggedInputParameters::Equals,
        HashCode: Operator1_CheckTaggedInputParameters::HashCode,
        PrintToImpl: Operator1_CheckTaggedInputParameters::PrintToImpl,
        PrintParameter: Operator1_CheckTaggedInputParameters::PrintParameter,
    },
},));

impl Operator1_CheckTaggedInputParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CloneObjectParameters {
    pub base: Operator,
    pub parameter_: CloneObjectParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CloneObjectParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_CloneObjectParameters),
    pub delete: unsafe fn(*mut Operator1_CloneObjectParameters),
    pub Equals: unsafe fn(*const Operator1_CloneObjectParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_CloneObjectParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_CloneObjectParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_CloneObjectParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_CloneObjectParameters_VTABLE: rt::Const<(rt::VTable<Operator1_CloneObjectParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_CloneObjectParameters_vtable {
            destroy: Operator1_CloneObjectParameters::dtor,
            delete: |p0| unsafe {
                Operator1_CloneObjectParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_CloneObjectParameters>());
            },
            Equals: Operator1_CloneObjectParameters::Equals,
            HashCode: Operator1_CloneObjectParameters::HashCode,
            PrintToImpl: Operator1_CloneObjectParameters::PrintToImpl,
            PrintParameter: Operator1_CloneObjectParameters::PrintParameter,
        },
    },));

impl Operator1_CloneObjectParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_f043 {
    pub base: Operator,
    pub parameter_: ConstructForwardVarargsParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_f043_vtable {
    pub destroy: unsafe fn(*mut Operator1_f043),
    pub delete: unsafe fn(*mut Operator1_f043),
    pub Equals: unsafe fn(*const Operator1_f043, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_f043) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_f043, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_f043, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_f043_VTABLE: rt::Const<(rt::VTable<Operator1_f043_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_f043_vtable {
        destroy: Operator1_f043::dtor,
        delete: |p0| unsafe {
            Operator1_f043::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_f043>());
        },
        Equals: Operator1_f043::Equals,
        HashCode: Operator1_f043::HashCode,
        PrintToImpl: Operator1_f043::PrintToImpl,
        PrintParameter: Operator1_f043::PrintParameter,
    },
},));

impl Operator1_f043 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ConstructParameters {
    pub base: Operator,
    pub parameter_: ConstructParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ConstructParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_ConstructParameters),
    pub delete: unsafe fn(*mut Operator1_ConstructParameters),
    pub Equals: unsafe fn(*const Operator1_ConstructParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_ConstructParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_ConstructParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_ConstructParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_ConstructParameters_VTABLE: rt::Const<(rt::VTable<Operator1_ConstructParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_ConstructParameters_vtable {
            destroy: Operator1_ConstructParameters::dtor,
            delete: |p0| unsafe {
                Operator1_ConstructParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_ConstructParameters>());
            },
            Equals: Operator1_ConstructParameters::Equals,
            HashCode: Operator1_ConstructParameters::HashCode,
            PrintToImpl: Operator1_ConstructParameters::PrintToImpl,
            PrintParameter: Operator1_ConstructParameters::PrintParameter,
        },
    },));

impl Operator1_ConstructParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ContextAccess {
    pub base: Operator,
    pub parameter_: ContextAccess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ContextAccess_vtable {
    pub destroy: unsafe fn(*mut Operator1_ContextAccess),
    pub delete: unsafe fn(*mut Operator1_ContextAccess),
    pub Equals: unsafe fn(*const Operator1_ContextAccess, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_ContextAccess) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_ContextAccess, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_ContextAccess, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_ContextAccess_VTABLE: rt::Const<(rt::VTable<Operator1_ContextAccess_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_ContextAccess_vtable {
            destroy: Operator1_ContextAccess::dtor,
            delete: |p0| unsafe {
                Operator1_ContextAccess::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_ContextAccess>());
            },
            Equals: Operator1_ContextAccess::Equals,
            HashCode: Operator1_ContextAccess::HashCode,
            PrintToImpl: Operator1_ContextAccess::PrintToImpl,
            PrintParameter: Operator1_ContextAccess::PrintParameter,
        },
    },));

impl Operator1_ContextAccess {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CreateArrayIteratorParameters {
    pub base: Operator,
    pub parameter_: CreateArrayIteratorParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CreateArrayIteratorParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_CreateArrayIteratorParameters),
    pub delete: unsafe fn(*mut Operator1_CreateArrayIteratorParameters),
    pub Equals: unsafe fn(*const Operator1_CreateArrayIteratorParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_CreateArrayIteratorParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_CreateArrayIteratorParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const Operator1_CreateArrayIteratorParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_CreateArrayIteratorParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_CreateArrayIteratorParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_CreateArrayIteratorParameters_vtable {
        destroy: Operator1_CreateArrayIteratorParameters::dtor,
        delete: |p0| unsafe {
            Operator1_CreateArrayIteratorParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_CreateArrayIteratorParameters>());
        },
        Equals: Operator1_CreateArrayIteratorParameters::Equals,
        HashCode: Operator1_CreateArrayIteratorParameters::HashCode,
        PrintToImpl: Operator1_CreateArrayIteratorParameters::PrintToImpl,
        PrintParameter: Operator1_CreateArrayIteratorParameters::PrintParameter,
    },
},));

impl Operator1_CreateArrayIteratorParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CreateArrayParameters {
    pub base: Operator,
    pub parameter_: CreateArrayParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CreateArrayParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_CreateArrayParameters),
    pub delete: unsafe fn(*mut Operator1_CreateArrayParameters),
    pub Equals: unsafe fn(*const Operator1_CreateArrayParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_CreateArrayParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_CreateArrayParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_CreateArrayParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_CreateArrayParameters_VTABLE: rt::Const<(rt::VTable<Operator1_CreateArrayParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_CreateArrayParameters_vtable {
            destroy: Operator1_CreateArrayParameters::dtor,
            delete: |p0| unsafe {
                Operator1_CreateArrayParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_CreateArrayParameters>());
            },
            Equals: Operator1_CreateArrayParameters::Equals,
            HashCode: Operator1_CreateArrayParameters::HashCode,
            PrintToImpl: Operator1_CreateArrayParameters::PrintToImpl,
            PrintParameter: Operator1_CreateArrayParameters::PrintParameter,
        },
    },));

impl Operator1_CreateArrayParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CreateBoundFunctionParameters {
    pub base: Operator,
    pub parameter_: CreateBoundFunctionParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CreateBoundFunctionParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_CreateBoundFunctionParameters),
    pub delete: unsafe fn(*mut Operator1_CreateBoundFunctionParameters),
    pub Equals: unsafe fn(*const Operator1_CreateBoundFunctionParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_CreateBoundFunctionParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_CreateBoundFunctionParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const Operator1_CreateBoundFunctionParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_CreateBoundFunctionParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_CreateBoundFunctionParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_CreateBoundFunctionParameters_vtable {
        destroy: Operator1_CreateBoundFunctionParameters::dtor,
        delete: |p0| unsafe {
            Operator1_CreateBoundFunctionParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_CreateBoundFunctionParameters>());
        },
        Equals: Operator1_CreateBoundFunctionParameters::Equals,
        HashCode: Operator1_CreateBoundFunctionParameters::HashCode,
        PrintToImpl: Operator1_CreateBoundFunctionParameters::PrintToImpl,
        PrintParameter: Operator1_CreateBoundFunctionParameters::PrintParameter,
    },
},));

impl Operator1_CreateBoundFunctionParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_304b {
    pub base: Operator,
    pub parameter_: CreateCollectionIteratorParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_304b_vtable {
    pub destroy: unsafe fn(*mut Operator1_304b),
    pub delete: unsafe fn(*mut Operator1_304b),
    pub Equals: unsafe fn(*const Operator1_304b, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_304b) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_304b, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_304b, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_304b_VTABLE: rt::Const<(rt::VTable<Operator1_304b_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_304b_vtable {
        destroy: Operator1_304b::dtor,
        delete: |p0| unsafe {
            Operator1_304b::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_304b>());
        },
        Equals: Operator1_304b::Equals,
        HashCode: Operator1_304b::HashCode,
        PrintToImpl: Operator1_304b::PrintToImpl,
        PrintParameter: Operator1_304b::PrintParameter,
    },
},));

impl Operator1_304b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CreateFunctionContextParameters {
    pub base: Operator,
    pub parameter_: CreateFunctionContextParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CreateFunctionContextParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_CreateFunctionContextParameters),
    pub delete: unsafe fn(*mut Operator1_CreateFunctionContextParameters),
    pub Equals: unsafe fn(*const Operator1_CreateFunctionContextParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_CreateFunctionContextParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_CreateFunctionContextParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const Operator1_CreateFunctionContextParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_CreateFunctionContextParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_CreateFunctionContextParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_CreateFunctionContextParameters_vtable {
        destroy: Operator1_CreateFunctionContextParameters::dtor,
        delete: |p0| unsafe {
            Operator1_CreateFunctionContextParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_CreateFunctionContextParameters>());
        },
        Equals: Operator1_CreateFunctionContextParameters::Equals,
        HashCode: Operator1_CreateFunctionContextParameters::HashCode,
        PrintToImpl: Operator1_CreateFunctionContextParameters::PrintToImpl,
        PrintParameter: Operator1_CreateFunctionContextParameters::PrintParameter,
    },
},));

impl Operator1_CreateFunctionContextParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CreateGeneratorObjectParameters {
    pub base: Operator,
    pub parameter_: CreateGeneratorObjectParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CreateGeneratorObjectParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_CreateGeneratorObjectParameters),
    pub delete: unsafe fn(*mut Operator1_CreateGeneratorObjectParameters),
    pub Equals: unsafe fn(*const Operator1_CreateGeneratorObjectParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_CreateGeneratorObjectParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_CreateGeneratorObjectParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const Operator1_CreateGeneratorObjectParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_CreateGeneratorObjectParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_CreateGeneratorObjectParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_CreateGeneratorObjectParameters_vtable {
        destroy: Operator1_CreateGeneratorObjectParameters::dtor,
        delete: |p0| unsafe {
            Operator1_CreateGeneratorObjectParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_CreateGeneratorObjectParameters>());
        },
        Equals: Operator1_CreateGeneratorObjectParameters::Equals,
        HashCode: Operator1_CreateGeneratorObjectParameters::HashCode,
        PrintToImpl: Operator1_CreateGeneratorObjectParameters::PrintToImpl,
        PrintParameter: Operator1_CreateGeneratorObjectParameters::PrintParameter,
    },
},));

impl Operator1_CreateGeneratorObjectParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CreateLiteralParameters {
    pub base: Operator,
    pub parameter_: CreateLiteralParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_CreateLiteralParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_CreateLiteralParameters),
    pub delete: unsafe fn(*mut Operator1_CreateLiteralParameters),
    pub Equals: unsafe fn(*const Operator1_CreateLiteralParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_CreateLiteralParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_CreateLiteralParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_CreateLiteralParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_CreateLiteralParameters_VTABLE: rt::Const<
    (rt::VTable<Operator1_CreateLiteralParameters_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_CreateLiteralParameters_vtable {
        destroy: Operator1_CreateLiteralParameters::dtor,
        delete: |p0| unsafe {
            Operator1_CreateLiteralParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_CreateLiteralParameters>());
        },
        Equals: Operator1_CreateLiteralParameters::Equals,
        HashCode: Operator1_CreateLiteralParameters::HashCode,
        PrintToImpl: Operator1_CreateLiteralParameters::PrintToImpl,
        PrintParameter: Operator1_CreateLiteralParameters::PrintParameter,
    },
},));

impl Operator1_CreateLiteralParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_DefineNamedOwnPropertyParameters {
    pub base: Operator,
    pub parameter_: DefineNamedOwnPropertyParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_DefineNamedOwnPropertyParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_DefineNamedOwnPropertyParameters),
    pub delete: unsafe fn(*mut Operator1_DefineNamedOwnPropertyParameters),
    pub Equals: unsafe fn(*const Operator1_DefineNamedOwnPropertyParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_DefineNamedOwnPropertyParameters) -> usize,
    pub PrintToImpl:
        unsafe fn(*const Operator1_DefineNamedOwnPropertyParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const Operator1_DefineNamedOwnPropertyParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_DefineNamedOwnPropertyParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_DefineNamedOwnPropertyParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_DefineNamedOwnPropertyParameters_vtable {
        destroy: Operator1_DefineNamedOwnPropertyParameters::dtor,
        delete: |p0| unsafe {
            Operator1_DefineNamedOwnPropertyParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_DefineNamedOwnPropertyParameters>());
        },
        Equals: Operator1_DefineNamedOwnPropertyParameters::Equals,
        HashCode: Operator1_DefineNamedOwnPropertyParameters::HashCode,
        PrintToImpl: Operator1_DefineNamedOwnPropertyParameters::PrintToImpl,
        PrintParameter: Operator1_DefineNamedOwnPropertyParameters::PrintParameter,
    },
},));

impl Operator1_DefineNamedOwnPropertyParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_DeoptimizeParameters {
    pub base: Operator,
    pub parameter_: DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_DeoptimizeParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_DeoptimizeParameters),
    pub delete: unsafe fn(*mut Operator1_DeoptimizeParameters),
    pub Equals: unsafe fn(*const Operator1_DeoptimizeParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_DeoptimizeParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_DeoptimizeParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_DeoptimizeParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_DeoptimizeParameters_VTABLE: rt::Const<(rt::VTable<Operator1_DeoptimizeParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_DeoptimizeParameters_vtable {
            destroy: Operator1_DeoptimizeParameters::dtor,
            delete: |p0| unsafe {
                Operator1_DeoptimizeParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_DeoptimizeParameters>());
            },
            Equals: Operator1_DeoptimizeParameters::Equals,
            HashCode: Operator1_DeoptimizeParameters::HashCode,
            PrintToImpl: Operator1_DeoptimizeParameters::PrintToImpl,
            PrintParameter: Operator1_DeoptimizeParameters::PrintParameter,
        },
    },));

impl Operator1_DeoptimizeParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ElementAccess {
    pub base: Operator,
    pub parameter_: ElementAccess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ElementAccess_vtable {
    pub destroy: unsafe fn(*mut Operator1_ElementAccess),
    pub delete: unsafe fn(*mut Operator1_ElementAccess),
    pub Equals: unsafe fn(*const Operator1_ElementAccess, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_ElementAccess) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_ElementAccess, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_ElementAccess, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_ElementAccess_VTABLE: rt::Const<(rt::VTable<Operator1_ElementAccess_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_ElementAccess_vtable {
            destroy: Operator1_ElementAccess::dtor,
            delete: |p0| unsafe {
                Operator1_ElementAccess::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_ElementAccess>());
            },
            Equals: Operator1_ElementAccess::Equals,
            HashCode: Operator1_ElementAccess::HashCode,
            PrintToImpl: Operator1_ElementAccess::PrintToImpl,
            PrintParameter: Operator1_ElementAccess::PrintParameter,
        },
    },));

impl Operator1_ElementAccess {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ElementsTransition {
    pub base: Operator,
    pub parameter_: ElementsTransition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ElementsTransition_vtable {
    pub destroy: unsafe fn(*mut Operator1_ElementsTransition),
    pub delete: unsafe fn(*mut Operator1_ElementsTransition),
    pub Equals: unsafe fn(*const Operator1_ElementsTransition, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_ElementsTransition) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_ElementsTransition, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_ElementsTransition, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_ElementsTransition_VTABLE: rt::Const<(rt::VTable<Operator1_ElementsTransition_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_ElementsTransition_vtable {
            destroy: Operator1_ElementsTransition::dtor,
            delete: |p0| unsafe {
                Operator1_ElementsTransition::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_ElementsTransition>());
            },
            Equals: Operator1_ElementsTransition::Equals,
            HashCode: Operator1_ElementsTransition::HashCode,
            PrintToImpl: Operator1_ElementsTransition::PrintToImpl,
            PrintParameter: Operator1_ElementsTransition::PrintParameter,
        },
    },));

impl Operator1_ElementsTransition {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_5b53 {
    pub base: Operator,
    pub parameter_: ElementsTransitionWithMultipleSources,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_5b53_vtable {
    pub destroy: unsafe fn(*mut Operator1_5b53),
    pub delete: unsafe fn(*mut Operator1_5b53),
    pub Equals: unsafe fn(*const Operator1_5b53, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_5b53) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_5b53, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_5b53, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_5b53_VTABLE: rt::Const<(rt::VTable<Operator1_5b53_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_5b53_vtable {
        destroy: Operator1_5b53::dtor,
        delete: |p0| unsafe {
            Operator1_5b53::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_5b53>());
        },
        Equals: Operator1_5b53::Equals,
        HashCode: Operator1_5b53::HashCode,
        PrintToImpl: Operator1_5b53::PrintToImpl,
        PrintParameter: Operator1_5b53::PrintParameter,
    },
},));

impl Operator1_5b53 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_EmbeddedHintParameter {
    pub base: Operator,
    pub parameter_: EmbeddedHintParameter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_EmbeddedHintParameter_vtable {
    pub destroy: unsafe fn(*mut Operator1_EmbeddedHintParameter),
    pub delete: unsafe fn(*mut Operator1_EmbeddedHintParameter),
    pub Equals: unsafe fn(*const Operator1_EmbeddedHintParameter, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_EmbeddedHintParameter) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_EmbeddedHintParameter, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_EmbeddedHintParameter, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_EmbeddedHintParameter_VTABLE: rt::Const<(rt::VTable<Operator1_EmbeddedHintParameter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_EmbeddedHintParameter_vtable {
            destroy: Operator1_EmbeddedHintParameter::dtor,
            delete: |p0| unsafe {
                Operator1_EmbeddedHintParameter::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_EmbeddedHintParameter>());
            },
            Equals: Operator1_EmbeddedHintParameter::Equals,
            HashCode: Operator1_EmbeddedHintParameter::HashCode,
            PrintToImpl: Operator1_EmbeddedHintParameter::PrintToImpl,
            PrintParameter: Operator1_EmbeddedHintParameter::PrintParameter,
        },
    },));

impl Operator1_EmbeddedHintParameter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ExitMachineGraphParameters {
    pub base: Operator,
    pub parameter_: ExitMachineGraphParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ExitMachineGraphParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_ExitMachineGraphParameters),
    pub delete: unsafe fn(*mut Operator1_ExitMachineGraphParameters),
    pub Equals: unsafe fn(*const Operator1_ExitMachineGraphParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_ExitMachineGraphParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_ExitMachineGraphParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_ExitMachineGraphParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_ExitMachineGraphParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_ExitMachineGraphParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_ExitMachineGraphParameters_vtable {
        destroy: Operator1_ExitMachineGraphParameters::dtor,
        delete: |p0| unsafe {
            Operator1_ExitMachineGraphParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_ExitMachineGraphParameters>());
        },
        Equals: Operator1_ExitMachineGraphParameters::Equals,
        HashCode: Operator1_ExitMachineGraphParameters::HashCode,
        PrintToImpl: Operator1_ExitMachineGraphParameters::PrintToImpl,
        PrintParameter: Operator1_ExitMachineGraphParameters::PrintParameter,
    },
},));

impl Operator1_ExitMachineGraphParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_FastApiCallParameters {
    pub base: Operator,
    pub parameter_: FastApiCallParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_FastApiCallParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_FastApiCallParameters),
    pub delete: unsafe fn(*mut Operator1_FastApiCallParameters),
    pub Equals: unsafe fn(*const Operator1_FastApiCallParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_FastApiCallParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_FastApiCallParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_FastApiCallParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_FastApiCallParameters_VTABLE: rt::Const<(rt::VTable<Operator1_FastApiCallParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_FastApiCallParameters_vtable {
            destroy: Operator1_FastApiCallParameters::dtor,
            delete: |p0| unsafe {
                Operator1_FastApiCallParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_FastApiCallParameters>());
            },
            Equals: Operator1_FastApiCallParameters::Equals,
            HashCode: Operator1_FastApiCallParameters::HashCode,
            PrintToImpl: Operator1_FastApiCallParameters::PrintToImpl,
            PrintParameter: Operator1_FastApiCallParameters::PrintParameter,
        },
    },));

impl Operator1_FastApiCallParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_FeedbackParameter {
    pub base: Operator,
    pub parameter_: FeedbackParameter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_FeedbackParameter_vtable {
    pub destroy: unsafe fn(*mut Operator1_FeedbackParameter),
    pub delete: unsafe fn(*mut Operator1_FeedbackParameter),
    pub Equals: unsafe fn(*const Operator1_FeedbackParameter, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_FeedbackParameter) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_FeedbackParameter, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_FeedbackParameter, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_FeedbackParameter_VTABLE: rt::Const<(rt::VTable<Operator1_FeedbackParameter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_FeedbackParameter_vtable {
            destroy: Operator1_FeedbackParameter::dtor,
            delete: |p0| unsafe {
                Operator1_FeedbackParameter::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_FeedbackParameter>());
            },
            Equals: Operator1_FeedbackParameter::Equals,
            HashCode: Operator1_FeedbackParameter::HashCode,
            PrintToImpl: Operator1_FeedbackParameter::PrintToImpl,
            PrintParameter: Operator1_FeedbackParameter::PrintParameter,
        },
    },));

impl Operator1_FeedbackParameter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_FeedbackSource {
    pub base: Operator,
    pub parameter_: FeedbackSource,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_FeedbackSource_vtable {
    pub destroy: unsafe fn(*mut Operator1_FeedbackSource),
    pub delete: unsafe fn(*mut Operator1_FeedbackSource),
    pub Equals: unsafe fn(*const Operator1_FeedbackSource, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_FeedbackSource) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_FeedbackSource, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_FeedbackSource, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_FeedbackSource_VTABLE: rt::Const<(rt::VTable<Operator1_FeedbackSource_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_FeedbackSource_vtable {
            destroy: Operator1_FeedbackSource::dtor,
            delete: |p0| unsafe {
                Operator1_FeedbackSource::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_FeedbackSource>());
            },
            Equals: Operator1_FeedbackSource::Equals,
            HashCode: Operator1_FeedbackSource::HashCode,
            PrintToImpl: Operator1_FeedbackSource::PrintToImpl,
            PrintParameter: Operator1_FeedbackSource::PrintParameter,
        },
    },));

impl Operator1_FeedbackSource {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_FieldAccess {
    pub base: Operator,
    pub parameter_: FieldAccess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_FieldAccess_vtable {
    pub destroy: unsafe fn(*mut Operator1_FieldAccess),
    pub delete: unsafe fn(*mut Operator1_FieldAccess),
    pub Equals: unsafe fn(*const Operator1_FieldAccess, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_FieldAccess) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_FieldAccess, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_FieldAccess, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_FieldAccess_VTABLE: rt::Const<(rt::VTable<Operator1_FieldAccess_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_FieldAccess_vtable {
            destroy: Operator1_FieldAccess::dtor,
            delete: |p0| unsafe {
                Operator1_FieldAccess::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_FieldAccess>());
            },
            Equals: Operator1_FieldAccess::Equals,
            HashCode: Operator1_FieldAccess::HashCode,
            PrintToImpl: Operator1_FieldAccess::PrintToImpl,
            PrintParameter: Operator1_FieldAccess::PrintParameter,
        },
    },));

impl Operator1_FieldAccess {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ForInParameters {
    pub base: Operator,
    pub parameter_: ForInParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ForInParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_ForInParameters),
    pub delete: unsafe fn(*mut Operator1_ForInParameters),
    pub Equals: unsafe fn(*const Operator1_ForInParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_ForInParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_ForInParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_ForInParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_ForInParameters_VTABLE: rt::Const<(rt::VTable<Operator1_ForInParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_ForInParameters_vtable {
            destroy: Operator1_ForInParameters::dtor,
            delete: |p0| unsafe {
                Operator1_ForInParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_ForInParameters>());
            },
            Equals: Operator1_ForInParameters::Equals,
            HashCode: Operator1_ForInParameters::HashCode,
            PrintToImpl: Operator1_ForInParameters::PrintToImpl,
            PrintParameter: Operator1_ForInParameters::PrintParameter,
        },
    },));

impl Operator1_ForInParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ForOfNextParameters {
    pub base: Operator,
    pub parameter_: ForOfNextParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ForOfNextParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_ForOfNextParameters),
    pub delete: unsafe fn(*mut Operator1_ForOfNextParameters),
    pub Equals: unsafe fn(*const Operator1_ForOfNextParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_ForOfNextParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_ForOfNextParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_ForOfNextParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_ForOfNextParameters_VTABLE: rt::Const<(rt::VTable<Operator1_ForOfNextParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_ForOfNextParameters_vtable {
            destroy: Operator1_ForOfNextParameters::dtor,
            delete: |p0| unsafe {
                Operator1_ForOfNextParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_ForOfNextParameters>());
            },
            Equals: Operator1_ForOfNextParameters::Equals,
            HashCode: Operator1_ForOfNextParameters::HashCode,
            PrintToImpl: Operator1_ForOfNextParameters::PrintToImpl,
            PrintParameter: Operator1_ForOfNextParameters::PrintParameter,
        },
    },));

impl Operator1_ForOfNextParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_FrameStateInfo {
    pub base: Operator,
    pub parameter_: FrameStateInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_FrameStateInfo_vtable {
    pub destroy: unsafe fn(*mut Operator1_FrameStateInfo),
    pub delete: unsafe fn(*mut Operator1_FrameStateInfo),
    pub Equals: unsafe fn(*const Operator1_FrameStateInfo, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_FrameStateInfo) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_FrameStateInfo, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_FrameStateInfo, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_FrameStateInfo_VTABLE: rt::Const<(rt::VTable<Operator1_FrameStateInfo_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_FrameStateInfo_vtable {
            destroy: Operator1_FrameStateInfo::dtor,
            delete: |p0| unsafe {
                Operator1_FrameStateInfo::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_FrameStateInfo>());
            },
            Equals: Operator1_FrameStateInfo::Equals,
            HashCode: Operator1_FrameStateInfo::HashCode,
            PrintToImpl: Operator1_FrameStateInfo::PrintToImpl,
            PrintParameter: Operator1_FrameStateInfo::PrintParameter,
        },
    },));

impl Operator1_FrameStateInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_GetIteratorParameters {
    pub base: Operator,
    pub parameter_: GetIteratorParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_GetIteratorParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_GetIteratorParameters),
    pub delete: unsafe fn(*mut Operator1_GetIteratorParameters),
    pub Equals: unsafe fn(*const Operator1_GetIteratorParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_GetIteratorParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_GetIteratorParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_GetIteratorParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_GetIteratorParameters_VTABLE: rt::Const<(rt::VTable<Operator1_GetIteratorParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_GetIteratorParameters_vtable {
            destroy: Operator1_GetIteratorParameters::dtor,
            delete: |p0| unsafe {
                Operator1_GetIteratorParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_GetIteratorParameters>());
            },
            Equals: Operator1_GetIteratorParameters::Equals,
            HashCode: Operator1_GetIteratorParameters::HashCode,
            PrintToImpl: Operator1_GetIteratorParameters::PrintToImpl,
            PrintParameter: Operator1_GetIteratorParameters::PrintParameter,
        },
    },));

impl Operator1_GetIteratorParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_GetTemplateObjectParameters {
    pub base: Operator,
    pub parameter_: GetTemplateObjectParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_GetTemplateObjectParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_GetTemplateObjectParameters),
    pub delete: unsafe fn(*mut Operator1_GetTemplateObjectParameters),
    pub Equals: unsafe fn(*const Operator1_GetTemplateObjectParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_GetTemplateObjectParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_GetTemplateObjectParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_GetTemplateObjectParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_GetTemplateObjectParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_GetTemplateObjectParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_GetTemplateObjectParameters_vtable {
        destroy: Operator1_GetTemplateObjectParameters::dtor,
        delete: |p0| unsafe {
            Operator1_GetTemplateObjectParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_GetTemplateObjectParameters>());
        },
        Equals: Operator1_GetTemplateObjectParameters::Equals,
        HashCode: Operator1_GetTemplateObjectParameters::HashCode,
        PrintToImpl: Operator1_GetTemplateObjectParameters::PrintToImpl,
        PrintParameter: Operator1_GetTemplateObjectParameters::PrintParameter,
    },
},));

impl Operator1_GetTemplateObjectParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_GrowFastElementsParameters {
    pub base: Operator,
    pub parameter_: GrowFastElementsParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_GrowFastElementsParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_GrowFastElementsParameters),
    pub delete: unsafe fn(*mut Operator1_GrowFastElementsParameters),
    pub Equals: unsafe fn(*const Operator1_GrowFastElementsParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_GrowFastElementsParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_GrowFastElementsParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_GrowFastElementsParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_GrowFastElementsParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_GrowFastElementsParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_GrowFastElementsParameters_vtable {
        destroy: Operator1_GrowFastElementsParameters::dtor,
        delete: |p0| unsafe {
            Operator1_GrowFastElementsParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_GrowFastElementsParameters>());
        },
        Equals: Operator1_GrowFastElementsParameters::Equals,
        HashCode: Operator1_GrowFastElementsParameters::HashCode,
        PrintToImpl: Operator1_GrowFastElementsParameters::PrintToImpl,
        PrintParameter: Operator1_GrowFastElementsParameters::PrintParameter,
    },
},));

impl Operator1_GrowFastElementsParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_IfValueParameters {
    pub base: Operator,
    pub parameter_: IfValueParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_IfValueParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_IfValueParameters),
    pub delete: unsafe fn(*mut Operator1_IfValueParameters),
    pub Equals: unsafe fn(*const Operator1_IfValueParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_IfValueParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_IfValueParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_IfValueParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_IfValueParameters_VTABLE: rt::Const<(rt::VTable<Operator1_IfValueParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_IfValueParameters_vtable {
            destroy: Operator1_IfValueParameters::dtor,
            delete: |p0| unsafe {
                Operator1_IfValueParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_IfValueParameters>());
            },
            Equals: Operator1_IfValueParameters::Equals,
            HashCode: Operator1_IfValueParameters::HashCode,
            PrintToImpl: Operator1_IfValueParameters::PrintToImpl,
            PrintParameter: Operator1_IfValueParameters::PrintParameter,
        },
    },));

impl Operator1_IfValueParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_JSWasmCallParameters {
    pub base: Operator,
    pub parameter_: JSWasmCallParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_JSWasmCallParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_JSWasmCallParameters),
    pub delete: unsafe fn(*mut Operator1_JSWasmCallParameters),
    pub Equals: unsafe fn(*const Operator1_JSWasmCallParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_JSWasmCallParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_JSWasmCallParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_JSWasmCallParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_JSWasmCallParameters_VTABLE: rt::Const<(rt::VTable<Operator1_JSWasmCallParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_JSWasmCallParameters_vtable {
            destroy: Operator1_JSWasmCallParameters::dtor,
            delete: |p0| unsafe {
                Operator1_JSWasmCallParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_JSWasmCallParameters>());
            },
            Equals: Operator1_JSWasmCallParameters::Equals,
            HashCode: Operator1_JSWasmCallParameters::HashCode,
            PrintToImpl: Operator1_JSWasmCallParameters::PrintToImpl,
            PrintParameter: Operator1_JSWasmCallParameters::PrintParameter,
        },
    },));

impl Operator1_JSWasmCallParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_LoadDictionaryFieldParameters {
    pub base: Operator,
    pub parameter_: LoadDictionaryFieldParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_LoadDictionaryFieldParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_LoadDictionaryFieldParameters),
    pub delete: unsafe fn(*mut Operator1_LoadDictionaryFieldParameters),
    pub Equals: unsafe fn(*const Operator1_LoadDictionaryFieldParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_LoadDictionaryFieldParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_LoadDictionaryFieldParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const Operator1_LoadDictionaryFieldParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_LoadDictionaryFieldParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_LoadDictionaryFieldParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_LoadDictionaryFieldParameters_vtable {
        destroy: Operator1_LoadDictionaryFieldParameters::dtor,
        delete: |p0| unsafe {
            Operator1_LoadDictionaryFieldParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_LoadDictionaryFieldParameters>());
        },
        Equals: Operator1_LoadDictionaryFieldParameters::Equals,
        HashCode: Operator1_LoadDictionaryFieldParameters::HashCode,
        PrintToImpl: Operator1_LoadDictionaryFieldParameters::PrintToImpl,
        PrintParameter: Operator1_LoadDictionaryFieldParameters::PrintParameter,
    },
},));

impl Operator1_LoadDictionaryFieldParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_LoadGlobalParameters {
    pub base: Operator,
    pub parameter_: LoadGlobalParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_LoadGlobalParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_LoadGlobalParameters),
    pub delete: unsafe fn(*mut Operator1_LoadGlobalParameters),
    pub Equals: unsafe fn(*const Operator1_LoadGlobalParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_LoadGlobalParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_LoadGlobalParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_LoadGlobalParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_LoadGlobalParameters_VTABLE: rt::Const<(rt::VTable<Operator1_LoadGlobalParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_LoadGlobalParameters_vtable {
            destroy: Operator1_LoadGlobalParameters::dtor,
            delete: |p0| unsafe {
                Operator1_LoadGlobalParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_LoadGlobalParameters>());
            },
            Equals: Operator1_LoadGlobalParameters::Equals,
            HashCode: Operator1_LoadGlobalParameters::HashCode,
            PrintToImpl: Operator1_LoadGlobalParameters::PrintToImpl,
            PrintParameter: Operator1_LoadGlobalParameters::PrintParameter,
        },
    },));

impl Operator1_LoadGlobalParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_LoadLaneParameters {
    pub base: Operator,
    pub parameter_: LoadLaneParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_LoadLaneParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_LoadLaneParameters),
    pub delete: unsafe fn(*mut Operator1_LoadLaneParameters),
    pub Equals: unsafe fn(*const Operator1_LoadLaneParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_LoadLaneParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_LoadLaneParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_LoadLaneParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_LoadLaneParameters_VTABLE: rt::Const<(rt::VTable<Operator1_LoadLaneParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_LoadLaneParameters_vtable {
            destroy: Operator1_LoadLaneParameters::dtor,
            delete: |p0| unsafe {
                Operator1_LoadLaneParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_LoadLaneParameters>());
            },
            Equals: Operator1_LoadLaneParameters::Equals,
            HashCode: Operator1_LoadLaneParameters::HashCode,
            PrintToImpl: Operator1_LoadLaneParameters::PrintToImpl,
            PrintParameter: Operator1_LoadLaneParameters::PrintParameter,
        },
    },));

impl Operator1_LoadLaneParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_LoadTransformParameters {
    pub base: Operator,
    pub parameter_: LoadTransformParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_LoadTransformParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_LoadTransformParameters),
    pub delete: unsafe fn(*mut Operator1_LoadTransformParameters),
    pub Equals: unsafe fn(*const Operator1_LoadTransformParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_LoadTransformParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_LoadTransformParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_LoadTransformParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_LoadTransformParameters_VTABLE: rt::Const<
    (rt::VTable<Operator1_LoadTransformParameters_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_LoadTransformParameters_vtable {
        destroy: Operator1_LoadTransformParameters::dtor,
        delete: |p0| unsafe {
            Operator1_LoadTransformParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_LoadTransformParameters>());
        },
        Equals: Operator1_LoadTransformParameters::Equals,
        HashCode: Operator1_LoadTransformParameters::HashCode,
        PrintToImpl: Operator1_LoadTransformParameters::PrintToImpl,
        PrintParameter: Operator1_LoadTransformParameters::PrintParameter,
    },
},));

impl Operator1_LoadTransformParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_LoadTrustedPointerParameters {
    pub base: Operator,
    pub parameter_: LoadTrustedPointerParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_LoadTrustedPointerParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_LoadTrustedPointerParameters),
    pub delete: unsafe fn(*mut Operator1_LoadTrustedPointerParameters),
    pub Equals: unsafe fn(*const Operator1_LoadTrustedPointerParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_LoadTrustedPointerParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_LoadTrustedPointerParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_LoadTrustedPointerParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_LoadTrustedPointerParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_LoadTrustedPointerParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_LoadTrustedPointerParameters_vtable {
        destroy: Operator1_LoadTrustedPointerParameters::dtor,
        delete: |p0| unsafe {
            Operator1_LoadTrustedPointerParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_LoadTrustedPointerParameters>());
        },
        Equals: Operator1_LoadTrustedPointerParameters::Equals,
        HashCode: Operator1_LoadTrustedPointerParameters::HashCode,
        PrintToImpl: Operator1_LoadTrustedPointerParameters::PrintToImpl,
        PrintParameter: Operator1_LoadTrustedPointerParameters::PrintParameter,
    },
},));

impl Operator1_LoadTrustedPointerParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_NamedAccess {
    pub base: Operator,
    pub parameter_: NamedAccess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_NamedAccess_vtable {
    pub destroy: unsafe fn(*mut Operator1_NamedAccess),
    pub delete: unsafe fn(*mut Operator1_NamedAccess),
    pub Equals: unsafe fn(*const Operator1_NamedAccess, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_NamedAccess) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_NamedAccess, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_NamedAccess, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_NamedAccess_VTABLE: rt::Const<(rt::VTable<Operator1_NamedAccess_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_NamedAccess_vtable {
            destroy: Operator1_NamedAccess::dtor,
            delete: |p0| unsafe {
                Operator1_NamedAccess::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_NamedAccess>());
            },
            Equals: Operator1_NamedAccess::Equals,
            HashCode: Operator1_NamedAccess::HashCode,
            PrintToImpl: Operator1_NamedAccess::PrintToImpl,
            PrintParameter: Operator1_NamedAccess::PrintParameter,
        },
    },));

impl Operator1_NamedAccess {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_NewArgumentsElementsParameters {
    pub base: Operator,
    pub parameter_: NewArgumentsElementsParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_NewArgumentsElementsParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_NewArgumentsElementsParameters),
    pub delete: unsafe fn(*mut Operator1_NewArgumentsElementsParameters),
    pub Equals: unsafe fn(*const Operator1_NewArgumentsElementsParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_NewArgumentsElementsParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_NewArgumentsElementsParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const Operator1_NewArgumentsElementsParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_NewArgumentsElementsParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_NewArgumentsElementsParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_NewArgumentsElementsParameters_vtable {
        destroy: Operator1_NewArgumentsElementsParameters::dtor,
        delete: |p0| unsafe {
            Operator1_NewArgumentsElementsParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_NewArgumentsElementsParameters>());
        },
        Equals: Operator1_NewArgumentsElementsParameters::Equals,
        HashCode: Operator1_NewArgumentsElementsParameters::HashCode,
        PrintToImpl: Operator1_NewArgumentsElementsParameters::PrintToImpl,
        PrintParameter: Operator1_NewArgumentsElementsParameters::PrintParameter,
    },
},));

impl Operator1_NewArgumentsElementsParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_NumberOperationHint {
    pub base: Operator,
    pub parameter_: NumberOperationHint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_NumberOperationHint_vtable {
    pub destroy: unsafe fn(*mut Operator1_NumberOperationHint),
    pub delete: unsafe fn(*mut Operator1_NumberOperationHint),
    pub Equals: unsafe fn(*const Operator1_NumberOperationHint, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_NumberOperationHint) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_NumberOperationHint, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_NumberOperationHint, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_NumberOperationHint_VTABLE: rt::Const<(rt::VTable<Operator1_NumberOperationHint_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_NumberOperationHint_vtable {
            destroy: Operator1_NumberOperationHint::dtor,
            delete: |p0| unsafe {
                Operator1_NumberOperationHint::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_NumberOperationHint>());
            },
            Equals: Operator1_NumberOperationHint::Equals,
            HashCode: Operator1_NumberOperationHint::HashCode,
            PrintToImpl: Operator1_NumberOperationHint::PrintToImpl,
            PrintParameter: Operator1_NumberOperationHint::PrintParameter,
        },
    },));

impl Operator1_NumberOperationHint {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_NumberOperationParameters {
    pub base: Operator,
    pub parameter_: NumberOperationParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_NumberOperationParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_NumberOperationParameters),
    pub delete: unsafe fn(*mut Operator1_NumberOperationParameters),
    pub Equals: unsafe fn(*const Operator1_NumberOperationParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_NumberOperationParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_NumberOperationParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_NumberOperationParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_NumberOperationParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_NumberOperationParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_NumberOperationParameters_vtable {
        destroy: Operator1_NumberOperationParameters::dtor,
        delete: |p0| unsafe {
            Operator1_NumberOperationParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_NumberOperationParameters>());
        },
        Equals: Operator1_NumberOperationParameters::Equals,
        HashCode: Operator1_NumberOperationParameters::HashCode,
        PrintToImpl: Operator1_NumberOperationParameters::PrintToImpl,
        PrintParameter: Operator1_NumberOperationParameters::PrintParameter,
    },
},));

impl Operator1_NumberOperationParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ObjectAccess {
    pub base: Operator,
    pub parameter_: ObjectAccess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ObjectAccess_vtable {
    pub destroy: unsafe fn(*mut Operator1_ObjectAccess),
    pub delete: unsafe fn(*mut Operator1_ObjectAccess),
    pub Equals: unsafe fn(*const Operator1_ObjectAccess, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_ObjectAccess) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_ObjectAccess, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_ObjectAccess, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_ObjectAccess_VTABLE: rt::Const<(rt::VTable<Operator1_ObjectAccess_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_ObjectAccess_vtable {
            destroy: Operator1_ObjectAccess::dtor,
            delete: |p0| unsafe {
                Operator1_ObjectAccess::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_ObjectAccess>());
            },
            Equals: Operator1_ObjectAccess::Equals,
            HashCode: Operator1_ObjectAccess::HashCode,
            PrintToImpl: Operator1_ObjectAccess::PrintToImpl,
            PrintParameter: Operator1_ObjectAccess::PrintParameter,
        },
    },));

impl Operator1_ObjectAccess {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ObjectStateInfo {
    pub base: Operator,
    pub parameter_: ObjectStateInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ObjectStateInfo_vtable {
    pub destroy: unsafe fn(*mut Operator1_ObjectStateInfo),
    pub delete: unsafe fn(*mut Operator1_ObjectStateInfo),
    pub Equals: unsafe fn(*const Operator1_ObjectStateInfo, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_ObjectStateInfo) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_ObjectStateInfo, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_ObjectStateInfo, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_ObjectStateInfo_VTABLE: rt::Const<(rt::VTable<Operator1_ObjectStateInfo_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_ObjectStateInfo_vtable {
            destroy: Operator1_ObjectStateInfo::dtor,
            delete: |p0| unsafe {
                Operator1_ObjectStateInfo::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_ObjectStateInfo>());
            },
            Equals: Operator1_ObjectStateInfo::Equals,
            HashCode: Operator1_ObjectStateInfo::HashCode,
            PrintToImpl: Operator1_ObjectStateInfo::PrintToImpl,
            PrintParameter: Operator1_ObjectStateInfo::PrintParameter,
        },
    },));

impl Operator1_ObjectStateInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ParameterInfo {
    pub base: Operator,
    pub parameter_: ParameterInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ParameterInfo_vtable {
    pub destroy: unsafe fn(*mut Operator1_ParameterInfo),
    pub delete: unsafe fn(*mut Operator1_ParameterInfo),
    pub Equals: unsafe fn(*const Operator1_ParameterInfo, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_ParameterInfo) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_ParameterInfo, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_ParameterInfo, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_ParameterInfo_VTABLE: rt::Const<(rt::VTable<Operator1_ParameterInfo_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_ParameterInfo_vtable {
            destroy: Operator1_ParameterInfo::dtor,
            delete: |p0| unsafe {
                Operator1_ParameterInfo::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_ParameterInfo>());
            },
            Equals: Operator1_ParameterInfo::Equals,
            HashCode: Operator1_ParameterInfo::HashCode,
            PrintToImpl: Operator1_ParameterInfo::PrintToImpl,
            PrintParameter: Operator1_ParameterInfo::PrintParameter,
        },
    },));

impl Operator1_ParameterInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_PropertyAccess {
    pub base: Operator,
    pub parameter_: PropertyAccess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_PropertyAccess_vtable {
    pub destroy: unsafe fn(*mut Operator1_PropertyAccess),
    pub delete: unsafe fn(*mut Operator1_PropertyAccess),
    pub Equals: unsafe fn(*const Operator1_PropertyAccess, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_PropertyAccess) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_PropertyAccess, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_PropertyAccess, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_PropertyAccess_VTABLE: rt::Const<(rt::VTable<Operator1_PropertyAccess_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_PropertyAccess_vtable {
            destroy: Operator1_PropertyAccess::dtor,
            delete: |p0| unsafe {
                Operator1_PropertyAccess::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_PropertyAccess>());
            },
            Equals: Operator1_PropertyAccess::Equals,
            HashCode: Operator1_PropertyAccess::HashCode,
            PrintToImpl: Operator1_PropertyAccess::PrintToImpl,
            PrintParameter: Operator1_PropertyAccess::PrintParameter,
        },
    },));

impl Operator1_PropertyAccess {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_RegionObservability {
    pub base: Operator,
    pub parameter_: RegionObservability,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_RegionObservability_vtable {
    pub destroy: unsafe fn(*mut Operator1_RegionObservability),
    pub delete: unsafe fn(*mut Operator1_RegionObservability),
    pub Equals: unsafe fn(*const Operator1_RegionObservability, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_RegionObservability) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_RegionObservability, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_RegionObservability, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_RegionObservability_VTABLE: rt::Const<(rt::VTable<Operator1_RegionObservability_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_RegionObservability_vtable {
            destroy: Operator1_RegionObservability::dtor,
            delete: |p0| unsafe {
                Operator1_RegionObservability::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_RegionObservability>());
            },
            Equals: Operator1_RegionObservability::Equals,
            HashCode: Operator1_RegionObservability::HashCode,
            PrintToImpl: Operator1_RegionObservability::PrintToImpl,
            PrintParameter: Operator1_RegionObservability::PrintParameter,
        },
    },));

impl Operator1_RegionObservability {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_RelocatablePtrConstantInfo {
    pub base: Operator,
    pub parameter_: RelocatablePtrConstantInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_RelocatablePtrConstantInfo_vtable {
    pub destroy: unsafe fn(*mut Operator1_RelocatablePtrConstantInfo),
    pub delete: unsafe fn(*mut Operator1_RelocatablePtrConstantInfo),
    pub Equals: unsafe fn(*const Operator1_RelocatablePtrConstantInfo, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_RelocatablePtrConstantInfo) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_RelocatablePtrConstantInfo, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_RelocatablePtrConstantInfo, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_RelocatablePtrConstantInfo_VTABLE: rt::Const<(
    rt::VTable<Operator1_RelocatablePtrConstantInfo_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_RelocatablePtrConstantInfo_vtable {
        destroy: Operator1_RelocatablePtrConstantInfo::dtor,
        delete: |p0| unsafe {
            Operator1_RelocatablePtrConstantInfo::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_RelocatablePtrConstantInfo>());
        },
        Equals: Operator1_RelocatablePtrConstantInfo::Equals,
        HashCode: Operator1_RelocatablePtrConstantInfo::HashCode,
        PrintToImpl: Operator1_RelocatablePtrConstantInfo::PrintToImpl,
        PrintParameter: Operator1_RelocatablePtrConstantInfo::PrintParameter,
    },
},));

impl Operator1_RelocatablePtrConstantInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_SLVerifierHintParameters {
    pub base: Operator,
    pub parameter_: SLVerifierHintParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_SLVerifierHintParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_SLVerifierHintParameters),
    pub delete: unsafe fn(*mut Operator1_SLVerifierHintParameters),
    pub Equals: unsafe fn(*const Operator1_SLVerifierHintParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_SLVerifierHintParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_SLVerifierHintParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_SLVerifierHintParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_SLVerifierHintParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_SLVerifierHintParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_SLVerifierHintParameters_vtable {
        destroy: Operator1_SLVerifierHintParameters::dtor,
        delete: |p0| unsafe {
            Operator1_SLVerifierHintParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_SLVerifierHintParameters>());
        },
        Equals: Operator1_SLVerifierHintParameters::Equals,
        HashCode: Operator1_SLVerifierHintParameters::HashCode,
        PrintToImpl: Operator1_SLVerifierHintParameters::PrintToImpl,
        PrintParameter: Operator1_SLVerifierHintParameters::PrintParameter,
    },
},));

impl Operator1_SLVerifierHintParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ScopeInfoRef {
    pub base: Operator,
    pub parameter_: ScopeInfoRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ScopeInfoRef_vtable {
    pub destroy: unsafe fn(*mut Operator1_ScopeInfoRef),
    pub delete: unsafe fn(*mut Operator1_ScopeInfoRef),
    pub Equals: unsafe fn(*const Operator1_ScopeInfoRef, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_ScopeInfoRef) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_ScopeInfoRef, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_ScopeInfoRef, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_ScopeInfoRef_VTABLE: rt::Const<(rt::VTable<Operator1_ScopeInfoRef_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_ScopeInfoRef_vtable {
            destroy: Operator1_ScopeInfoRef::dtor,
            delete: |p0| unsafe {
                Operator1_ScopeInfoRef::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_ScopeInfoRef>());
            },
            Equals: Operator1_ScopeInfoRef::Equals,
            HashCode: Operator1_ScopeInfoRef::HashCode,
            PrintToImpl: Operator1_ScopeInfoRef::PrintToImpl,
            PrintParameter: Operator1_ScopeInfoRef::PrintParameter,
        },
    },));

impl Operator1_ScopeInfoRef {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_SelectParameters {
    pub base: Operator,
    pub parameter_: SelectParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_SelectParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_SelectParameters),
    pub delete: unsafe fn(*mut Operator1_SelectParameters),
    pub Equals: unsafe fn(*const Operator1_SelectParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_SelectParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_SelectParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_SelectParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_SelectParameters_VTABLE: rt::Const<(rt::VTable<Operator1_SelectParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_SelectParameters_vtable {
            destroy: Operator1_SelectParameters::dtor,
            delete: |p0| unsafe {
                Operator1_SelectParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_SelectParameters>());
            },
            Equals: Operator1_SelectParameters::Equals,
            HashCode: Operator1_SelectParameters::HashCode,
            PrintToImpl: Operator1_SelectParameters::PrintToImpl,
            PrintParameter: Operator1_SelectParameters::PrintParameter,
        },
    },));

impl Operator1_SelectParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_SetPrototypePropertiesParameters {
    pub base: Operator,
    pub parameter_: SetPrototypePropertiesParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_SetPrototypePropertiesParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_SetPrototypePropertiesParameters),
    pub delete: unsafe fn(*mut Operator1_SetPrototypePropertiesParameters),
    pub Equals: unsafe fn(*const Operator1_SetPrototypePropertiesParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_SetPrototypePropertiesParameters) -> usize,
    pub PrintToImpl:
        unsafe fn(*const Operator1_SetPrototypePropertiesParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const Operator1_SetPrototypePropertiesParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_SetPrototypePropertiesParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_SetPrototypePropertiesParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_SetPrototypePropertiesParameters_vtable {
        destroy: Operator1_SetPrototypePropertiesParameters::dtor,
        delete: |p0| unsafe {
            Operator1_SetPrototypePropertiesParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_SetPrototypePropertiesParameters>());
        },
        Equals: Operator1_SetPrototypePropertiesParameters::Equals,
        HashCode: Operator1_SetPrototypePropertiesParameters::HashCode,
        PrintToImpl: Operator1_SetPrototypePropertiesParameters::PrintToImpl,
        PrintParameter: Operator1_SetPrototypePropertiesParameters::PrintParameter,
    },
},));

impl Operator1_SetPrototypePropertiesParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_SharedFunctionInfoRef {
    pub base: Operator,
    pub parameter_: SharedFunctionInfoRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_SharedFunctionInfoRef_vtable {
    pub destroy: unsafe fn(*mut Operator1_SharedFunctionInfoRef),
    pub delete: unsafe fn(*mut Operator1_SharedFunctionInfoRef),
    pub Equals: unsafe fn(*const Operator1_SharedFunctionInfoRef, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_SharedFunctionInfoRef) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_SharedFunctionInfoRef, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_SharedFunctionInfoRef, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_SharedFunctionInfoRef_VTABLE: rt::Const<(rt::VTable<Operator1_SharedFunctionInfoRef_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_SharedFunctionInfoRef_vtable {
            destroy: Operator1_SharedFunctionInfoRef::dtor,
            delete: |p0| unsafe {
                Operator1_SharedFunctionInfoRef::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_SharedFunctionInfoRef>());
            },
            Equals: Operator1_SharedFunctionInfoRef::Equals,
            HashCode: Operator1_SharedFunctionInfoRef::HashCode,
            PrintToImpl: Operator1_SharedFunctionInfoRef::PrintToImpl,
            PrintParameter: Operator1_SharedFunctionInfoRef::PrintParameter,
        },
    },));

impl Operator1_SharedFunctionInfoRef {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ShiftKind {
    pub base: Operator,
    pub parameter_: ShiftKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ShiftKind_vtable {
    pub destroy: unsafe fn(*mut Operator1_ShiftKind),
    pub delete: unsafe fn(*mut Operator1_ShiftKind),
    pub Equals: unsafe fn(*const Operator1_ShiftKind, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_ShiftKind) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_ShiftKind, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_ShiftKind, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_ShiftKind_VTABLE: rt::Const<(rt::VTable<Operator1_ShiftKind_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_ShiftKind_vtable {
            destroy: Operator1_ShiftKind::dtor,
            delete: |p0| unsafe {
                Operator1_ShiftKind::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_ShiftKind>());
            },
            Equals: Operator1_ShiftKind::Equals,
            HashCode: Operator1_ShiftKind::HashCode,
            PrintToImpl: Operator1_ShiftKind::PrintToImpl,
            PrintParameter: Operator1_ShiftKind::PrintParameter,
        },
    },));

impl Operator1_ShiftKind {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_S128ImmediateParameter {
    pub base: Operator,
    pub parameter_: S128ImmediateParameter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_S128ImmediateParameter_vtable {
    pub destroy: unsafe fn(*mut Operator1_S128ImmediateParameter),
    pub delete: unsafe fn(*mut Operator1_S128ImmediateParameter),
    pub Equals: unsafe fn(*const Operator1_S128ImmediateParameter, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_S128ImmediateParameter) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_S128ImmediateParameter, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_S128ImmediateParameter, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_S128ImmediateParameter_VTABLE: rt::Const<(rt::VTable<Operator1_S128ImmediateParameter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_S128ImmediateParameter_vtable {
            destroy: Operator1_S128ImmediateParameter::dtor,
            delete: |p0| unsafe {
                Operator1_S128ImmediateParameter::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_S128ImmediateParameter>());
            },
            Equals: Operator1_S128ImmediateParameter::Equals,
            HashCode: Operator1_S128ImmediateParameter::HashCode,
            PrintToImpl: Operator1_S128ImmediateParameter::PrintToImpl,
            PrintParameter: Operator1_S128ImmediateParameter::PrintParameter,
        },
    },));

impl Operator1_S128ImmediateParameter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_SparseInputMask {
    pub base: Operator,
    pub parameter_: SparseInputMask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_SparseInputMask_vtable {
    pub destroy: unsafe fn(*mut Operator1_SparseInputMask),
    pub delete: unsafe fn(*mut Operator1_SparseInputMask),
    pub Equals: unsafe fn(*const Operator1_SparseInputMask, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_SparseInputMask) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_SparseInputMask, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_SparseInputMask, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_SparseInputMask_VTABLE: rt::Const<(rt::VTable<Operator1_SparseInputMask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_SparseInputMask_vtable {
            destroy: Operator1_SparseInputMask::dtor,
            delete: |p0| unsafe {
                Operator1_SparseInputMask::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_SparseInputMask>());
            },
            Equals: Operator1_SparseInputMask::Equals,
            HashCode: Operator1_SparseInputMask::HashCode,
            PrintToImpl: Operator1_SparseInputMask::PrintToImpl,
            PrintParameter: Operator1_SparseInputMask::PrintParameter,
        },
    },));

impl Operator1_SparseInputMask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_SpeculativeBigIntAsNParameters {
    pub base: Operator,
    pub parameter_: SpeculativeBigIntAsNParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_SpeculativeBigIntAsNParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_SpeculativeBigIntAsNParameters),
    pub delete: unsafe fn(*mut Operator1_SpeculativeBigIntAsNParameters),
    pub Equals: unsafe fn(*const Operator1_SpeculativeBigIntAsNParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_SpeculativeBigIntAsNParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_SpeculativeBigIntAsNParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const Operator1_SpeculativeBigIntAsNParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_SpeculativeBigIntAsNParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_SpeculativeBigIntAsNParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_SpeculativeBigIntAsNParameters_vtable {
        destroy: Operator1_SpeculativeBigIntAsNParameters::dtor,
        delete: |p0| unsafe {
            Operator1_SpeculativeBigIntAsNParameters::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_SpeculativeBigIntAsNParameters>());
        },
        Equals: Operator1_SpeculativeBigIntAsNParameters::Equals,
        HashCode: Operator1_SpeculativeBigIntAsNParameters::HashCode,
        PrintToImpl: Operator1_SpeculativeBigIntAsNParameters::PrintToImpl,
        PrintParameter: Operator1_SpeculativeBigIntAsNParameters::PrintParameter,
    },
},));

impl Operator1_SpeculativeBigIntAsNParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_StackCheckKind {
    pub base: Operator,
    pub parameter_: StackCheckKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_StackCheckKind_vtable {
    pub destroy: unsafe fn(*mut Operator1_StackCheckKind),
    pub delete: unsafe fn(*mut Operator1_StackCheckKind),
    pub Equals: unsafe fn(*const Operator1_StackCheckKind, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_StackCheckKind) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_StackCheckKind, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_StackCheckKind, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_StackCheckKind_VTABLE: rt::Const<(rt::VTable<Operator1_StackCheckKind_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_StackCheckKind_vtable {
            destroy: Operator1_StackCheckKind::dtor,
            delete: |p0| unsafe {
                Operator1_StackCheckKind::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_StackCheckKind>());
            },
            Equals: Operator1_StackCheckKind::Equals,
            HashCode: Operator1_StackCheckKind::HashCode,
            PrintToImpl: Operator1_StackCheckKind::PrintToImpl,
            PrintParameter: Operator1_StackCheckKind::PrintParameter,
        },
    },));

impl Operator1_StackCheckKind {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_StackSlotRepresentation {
    pub base: Operator,
    pub parameter_: StackSlotRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_StackSlotRepresentation_vtable {
    pub destroy: unsafe fn(*mut Operator1_StackSlotRepresentation),
    pub delete: unsafe fn(*mut Operator1_StackSlotRepresentation),
    pub Equals: unsafe fn(*const Operator1_StackSlotRepresentation, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_StackSlotRepresentation) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_StackSlotRepresentation, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_StackSlotRepresentation, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_StackSlotRepresentation_VTABLE: rt::Const<
    (rt::VTable<Operator1_StackSlotRepresentation_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_StackSlotRepresentation_vtable {
        destroy: Operator1_StackSlotRepresentation::dtor,
        delete: |p0| unsafe {
            Operator1_StackSlotRepresentation::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_StackSlotRepresentation>());
        },
        Equals: Operator1_StackSlotRepresentation::Equals,
        HashCode: Operator1_StackSlotRepresentation::HashCode,
        PrintToImpl: Operator1_StackSlotRepresentation::PrintToImpl,
        PrintParameter: Operator1_StackSlotRepresentation::PrintParameter,
    },
},));

impl Operator1_StackSlotRepresentation {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_StoreGlobalParameters {
    pub base: Operator,
    pub parameter_: StoreGlobalParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_StoreGlobalParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_StoreGlobalParameters),
    pub delete: unsafe fn(*mut Operator1_StoreGlobalParameters),
    pub Equals: unsafe fn(*const Operator1_StoreGlobalParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_StoreGlobalParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_StoreGlobalParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_StoreGlobalParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_StoreGlobalParameters_VTABLE: rt::Const<(rt::VTable<Operator1_StoreGlobalParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_StoreGlobalParameters_vtable {
            destroy: Operator1_StoreGlobalParameters::dtor,
            delete: |p0| unsafe {
                Operator1_StoreGlobalParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_StoreGlobalParameters>());
            },
            Equals: Operator1_StoreGlobalParameters::Equals,
            HashCode: Operator1_StoreGlobalParameters::HashCode,
            PrintToImpl: Operator1_StoreGlobalParameters::PrintToImpl,
            PrintParameter: Operator1_StoreGlobalParameters::PrintParameter,
        },
    },));

impl Operator1_StoreGlobalParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_StoreLaneParameters {
    pub base: Operator,
    pub parameter_: StoreLaneParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_StoreLaneParameters_vtable {
    pub destroy: unsafe fn(*mut Operator1_StoreLaneParameters),
    pub delete: unsafe fn(*mut Operator1_StoreLaneParameters),
    pub Equals: unsafe fn(*const Operator1_StoreLaneParameters, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_StoreLaneParameters) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_StoreLaneParameters, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_StoreLaneParameters, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_StoreLaneParameters_VTABLE: rt::Const<(rt::VTable<Operator1_StoreLaneParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_StoreLaneParameters_vtable {
            destroy: Operator1_StoreLaneParameters::dtor,
            delete: |p0| unsafe {
                Operator1_StoreLaneParameters::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_StoreLaneParameters>());
            },
            Equals: Operator1_StoreLaneParameters::Equals,
            HashCode: Operator1_StoreLaneParameters::HashCode,
            PrintToImpl: Operator1_StoreLaneParameters::PrintToImpl,
            PrintParameter: Operator1_StoreLaneParameters::PrintParameter,
        },
    },));

impl Operator1_StoreLaneParameters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_StorePairRepresentation {
    pub base: Operator,
    pub parameter_: StorePairRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_StorePairRepresentation_vtable {
    pub destroy: unsafe fn(*mut Operator1_StorePairRepresentation),
    pub delete: unsafe fn(*mut Operator1_StorePairRepresentation),
    pub Equals: unsafe fn(*const Operator1_StorePairRepresentation, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_StorePairRepresentation) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_StorePairRepresentation, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_StorePairRepresentation, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_StorePairRepresentation_VTABLE: rt::Const<
    (rt::VTable<Operator1_StorePairRepresentation_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_StorePairRepresentation_vtable {
        destroy: Operator1_StorePairRepresentation::dtor,
        delete: |p0| unsafe {
            Operator1_StorePairRepresentation::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_StorePairRepresentation>());
        },
        Equals: Operator1_StorePairRepresentation::Equals,
        HashCode: Operator1_StorePairRepresentation::HashCode,
        PrintToImpl: Operator1_StorePairRepresentation::PrintToImpl,
        PrintParameter: Operator1_StorePairRepresentation::PrintParameter,
    },
},));

impl Operator1_StorePairRepresentation {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_StoreRepresentation {
    pub base: Operator,
    pub parameter_: StoreRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_StoreRepresentation_vtable {
    pub destroy: unsafe fn(*mut Operator1_StoreRepresentation),
    pub delete: unsafe fn(*mut Operator1_StoreRepresentation),
    pub Equals: unsafe fn(*const Operator1_StoreRepresentation, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_StoreRepresentation) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_StoreRepresentation, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_StoreRepresentation, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_StoreRepresentation_VTABLE: rt::Const<(rt::VTable<Operator1_StoreRepresentation_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_StoreRepresentation_vtable {
            destroy: Operator1_StoreRepresentation::dtor,
            delete: |p0| unsafe {
                Operator1_StoreRepresentation::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_StoreRepresentation>());
            },
            Equals: Operator1_StoreRepresentation::Equals,
            HashCode: Operator1_StoreRepresentation::HashCode,
            PrintToImpl: Operator1_StoreRepresentation::PrintToImpl,
            PrintParameter: Operator1_StoreRepresentation::PrintParameter,
        },
    },));

impl Operator1_StoreRepresentation {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ToObjectMode {
    pub base: Operator,
    pub parameter_: ToObjectMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ToObjectMode_vtable {
    pub destroy: unsafe fn(*mut Operator1_ToObjectMode),
    pub delete: unsafe fn(*mut Operator1_ToObjectMode),
    pub Equals: unsafe fn(*const Operator1_ToObjectMode, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_ToObjectMode) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_ToObjectMode, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_ToObjectMode, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_ToObjectMode_VTABLE: rt::Const<(rt::VTable<Operator1_ToObjectMode_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_ToObjectMode_vtable {
            destroy: Operator1_ToObjectMode::dtor,
            delete: |p0| unsafe {
                Operator1_ToObjectMode::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_ToObjectMode>());
            },
            Equals: Operator1_ToObjectMode::Equals,
            HashCode: Operator1_ToObjectMode::HashCode,
            PrintToImpl: Operator1_ToObjectMode::PrintToImpl,
            PrintParameter: Operator1_ToObjectMode::PrintParameter,
        },
    },));

impl Operator1_ToObjectMode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_TrapId {
    pub base: Operator,
    pub parameter_: TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_TrapId_vtable {
    pub destroy: unsafe fn(*mut Operator1_TrapId),
    pub delete: unsafe fn(*mut Operator1_TrapId),
    pub Equals: unsafe fn(*const Operator1_TrapId, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_TrapId) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_TrapId, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_TrapId, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_TrapId_VTABLE: rt::Const<(rt::VTable<Operator1_TrapId_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_TrapId_vtable {
        destroy: Operator1_TrapId::dtor,
        delete: |p0| unsafe {
            Operator1_TrapId::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_TrapId>());
        },
        Equals: Operator1_TrapId::Equals,
        HashCode: Operator1_TrapId::HashCode,
        PrintToImpl: Operator1_TrapId::PrintToImpl,
        PrintParameter: Operator1_TrapId::PrintParameter,
    },
},));

impl Operator1_TrapId {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_TruncateKind {
    pub base: Operator,
    pub parameter_: TruncateKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_TruncateKind_vtable {
    pub destroy: unsafe fn(*mut Operator1_TruncateKind),
    pub delete: unsafe fn(*mut Operator1_TruncateKind),
    pub Equals: unsafe fn(*const Operator1_TruncateKind, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_TruncateKind) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_TruncateKind, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_TruncateKind, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_TruncateKind_VTABLE: rt::Const<(rt::VTable<Operator1_TruncateKind_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_TruncateKind_vtable {
            destroy: Operator1_TruncateKind::dtor,
            delete: |p0| unsafe {
                Operator1_TruncateKind::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_TruncateKind>());
            },
            Equals: Operator1_TruncateKind::Equals,
            HashCode: Operator1_TruncateKind::HashCode,
            PrintToImpl: Operator1_TruncateKind::PrintToImpl,
            PrintParameter: Operator1_TruncateKind::PrintParameter,
        },
    },));

impl Operator1_TruncateKind {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_Type {
    pub base: Operator,
    pub parameter_: Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_Type_vtable {
    pub destroy: unsafe fn(*mut Operator1_Type),
    pub delete: unsafe fn(*mut Operator1_Type),
    pub Equals: unsafe fn(*const Operator1_Type, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_Type) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_Type, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_Type, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_Type_VTABLE: rt::Const<(rt::VTable<Operator1_Type_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_Type_vtable {
        destroy: Operator1_Type::dtor,
        delete: |p0| unsafe {
            Operator1_Type::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_Type>());
        },
        Equals: Operator1_Type::Equals,
        HashCode: Operator1_Type::HashCode,
        PrintToImpl: Operator1_Type::PrintToImpl,
        PrintParameter: Operator1_Type::PrintParameter,
    },
},));

impl Operator1_Type {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_TypedObjectStateInfo {
    pub base: Operator,
    pub parameter_: TypedObjectStateInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_TypedObjectStateInfo_vtable {
    pub destroy: unsafe fn(*mut Operator1_TypedObjectStateInfo),
    pub delete: unsafe fn(*mut Operator1_TypedObjectStateInfo),
    pub Equals: unsafe fn(*const Operator1_TypedObjectStateInfo, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_TypedObjectStateInfo) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_TypedObjectStateInfo, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_TypedObjectStateInfo, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_TypedObjectStateInfo_VTABLE: rt::Const<(rt::VTable<Operator1_TypedObjectStateInfo_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_TypedObjectStateInfo_vtable {
            destroy: Operator1_TypedObjectStateInfo::dtor,
            delete: |p0| unsafe {
                Operator1_TypedObjectStateInfo::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_TypedObjectStateInfo>());
            },
            Equals: Operator1_TypedObjectStateInfo::Equals,
            HashCode: Operator1_TypedObjectStateInfo::HashCode,
            PrintToImpl: Operator1_TypedObjectStateInfo::PrintToImpl,
            PrintParameter: Operator1_TypedObjectStateInfo::PrintParameter,
        },
    },));

impl Operator1_TypedObjectStateInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_TypedStateValueInfo {
    pub base: Operator,
    pub parameter_: TypedStateValueInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_TypedStateValueInfo_vtable {
    pub destroy: unsafe fn(*mut Operator1_TypedStateValueInfo),
    pub delete: unsafe fn(*mut Operator1_TypedStateValueInfo),
    pub Equals: unsafe fn(*const Operator1_TypedStateValueInfo, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_TypedStateValueInfo) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_TypedStateValueInfo, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_TypedStateValueInfo, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_TypedStateValueInfo_VTABLE: rt::Const<(rt::VTable<Operator1_TypedStateValueInfo_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_TypedStateValueInfo_vtable {
            destroy: Operator1_TypedStateValueInfo::dtor,
            delete: |p0| unsafe {
                Operator1_TypedStateValueInfo::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_TypedStateValueInfo>());
            },
            Equals: Operator1_TypedStateValueInfo::Equals,
            HashCode: Operator1_TypedStateValueInfo::HashCode,
            PrintToImpl: Operator1_TypedStateValueInfo::PrintToImpl,
            PrintParameter: Operator1_TypedStateValueInfo::PrintParameter,
        },
    },));

impl Operator1_TypedStateValueInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_UseInfo {
    pub base: Operator,
    pub parameter_: UseInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_UseInfo_vtable {
    pub destroy: unsafe fn(*mut Operator1_UseInfo),
    pub delete: unsafe fn(*mut Operator1_UseInfo),
    pub Equals: unsafe fn(*const Operator1_UseInfo, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_UseInfo) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_UseInfo, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_UseInfo, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_UseInfo_VTABLE: rt::Const<(rt::VTable<Operator1_UseInfo_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_UseInfo_vtable {
            destroy: Operator1_UseInfo::dtor,
            delete: |p0| unsafe {
                Operator1_UseInfo::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_UseInfo>());
            },
            Equals: Operator1_UseInfo::Equals,
            HashCode: Operator1_UseInfo::HashCode,
            PrintToImpl: Operator1_UseInfo::PrintToImpl,
            PrintParameter: Operator1_UseInfo::PrintParameter,
        },
    },));

impl Operator1_UseInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_WasmElementInfo {
    pub base: Operator,
    pub parameter_: WasmElementInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_WasmElementInfo_vtable {
    pub destroy: unsafe fn(*mut Operator1_WasmElementInfo),
    pub delete: unsafe fn(*mut Operator1_WasmElementInfo),
    pub Equals: unsafe fn(*const Operator1_WasmElementInfo, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_WasmElementInfo) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_WasmElementInfo, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_WasmElementInfo, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_WasmElementInfo_VTABLE: rt::Const<(rt::VTable<Operator1_WasmElementInfo_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_WasmElementInfo_vtable {
            destroy: Operator1_WasmElementInfo::dtor,
            delete: |p0| unsafe {
                Operator1_WasmElementInfo::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_WasmElementInfo>());
            },
            Equals: Operator1_WasmElementInfo::Equals,
            HashCode: Operator1_WasmElementInfo::HashCode,
            PrintToImpl: Operator1_WasmElementInfo::PrintToImpl,
            PrintParameter: Operator1_WasmElementInfo::PrintParameter,
        },
    },));

impl Operator1_WasmElementInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_WasmFieldInfo {
    pub base: Operator,
    pub parameter_: WasmFieldInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_WasmFieldInfo_vtable {
    pub destroy: unsafe fn(*mut Operator1_WasmFieldInfo),
    pub delete: unsafe fn(*mut Operator1_WasmFieldInfo),
    pub Equals: unsafe fn(*const Operator1_WasmFieldInfo, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_WasmFieldInfo) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_WasmFieldInfo, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_WasmFieldInfo, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_WasmFieldInfo_VTABLE: rt::Const<(rt::VTable<Operator1_WasmFieldInfo_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_WasmFieldInfo_vtable {
            destroy: Operator1_WasmFieldInfo::dtor,
            delete: |p0| unsafe {
                Operator1_WasmFieldInfo::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_WasmFieldInfo>());
            },
            Equals: Operator1_WasmFieldInfo::Equals,
            HashCode: Operator1_WasmFieldInfo::HashCode,
            PrintToImpl: Operator1_WasmFieldInfo::PrintToImpl,
            PrintParameter: Operator1_WasmFieldInfo::PrintParameter,
        },
    },));

impl Operator1_WasmFieldInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_WasmTypeCheckConfig {
    pub base: Operator,
    pub parameter_: WasmTypeCheckConfig,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_WasmTypeCheckConfig_vtable {
    pub destroy: unsafe fn(*mut Operator1_WasmTypeCheckConfig),
    pub delete: unsafe fn(*mut Operator1_WasmTypeCheckConfig),
    pub Equals: unsafe fn(*const Operator1_WasmTypeCheckConfig, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_WasmTypeCheckConfig) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_WasmTypeCheckConfig, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_WasmTypeCheckConfig, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_WasmTypeCheckConfig_VTABLE: rt::Const<(rt::VTable<Operator1_WasmTypeCheckConfig_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_WasmTypeCheckConfig_vtable {
            destroy: Operator1_WasmTypeCheckConfig::dtor,
            delete: |p0| unsafe {
                Operator1_WasmTypeCheckConfig::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_WasmTypeCheckConfig>());
            },
            Equals: Operator1_WasmTypeCheckConfig::Equals,
            HashCode: Operator1_WasmTypeCheckConfig::HashCode,
            PrintToImpl: Operator1_WasmTypeCheckConfig::PrintToImpl,
            PrintParameter: Operator1_WasmTypeCheckConfig::PrintParameter,
        },
    },));

impl Operator1_WasmTypeCheckConfig {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ValueType {
    pub base: Operator,
    pub parameter_: ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_ValueType_vtable {
    pub destroy: unsafe fn(*mut Operator1_ValueType),
    pub delete: unsafe fn(*mut Operator1_ValueType),
    pub Equals: unsafe fn(*const Operator1_ValueType, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1_ValueType) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1_ValueType, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1_ValueType, *mut ostream, Operator_PrintVerbosity),
}

pub static Operator1_ValueType_VTABLE: rt::Const<(rt::VTable<Operator1_ValueType_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_ValueType_vtable {
            destroy: Operator1_ValueType::dtor,
            delete: |p0| unsafe {
                Operator1_ValueType::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_ValueType>());
            },
            Equals: Operator1_ValueType::Equals,
            HashCode: Operator1_ValueType::HashCode,
            PrintToImpl: Operator1_ValueType::PrintToImpl,
            PrintParameter: Operator1_ValueType::PrintParameter,
        },
    },));

impl Operator1_ValueType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

impl Operator1_bool {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_const_i8_ptr {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_const_CallDescriptor_ptr {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_const_ArrayType_ptr {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_f64 {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_f32 {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_i32 {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_isize {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_u32 {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_usize {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_AtomicMemoryOrder {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_BranchHint {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_ConvertReceiverMode {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_CreateArgumentsType {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_ElementsKind {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_ExternalArrayType {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_ExternalReference {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_Float64 {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_Handle_FeedbackCell {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_Handle_HeapObject {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_MachineRepresentation {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_MachineType {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_SilenceNanMode {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_ZoneCompactSet_MapRef {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_4b7a {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_6b58 {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_f154 {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_AllocateParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_AssertNotNullParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_AssertParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_AtomicLoadParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_AtomicOpParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_AtomicStoreParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_BigIntOperationHint {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_BigIntOperationParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_BranchParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_CallForwardVarargsParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_CallParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_CallRuntimeParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_CheckBoundsParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_CheckFloat64HoleParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_CheckForMinusZeroMode {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_CheckHomomorphicParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_CheckIfParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_CheckMapsParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_CheckMinusZeroParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_CheckParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_CheckTaggedInputParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_CloneObjectParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_f043 {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_ConstructParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_ContextAccess {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_CreateArrayIteratorParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_CreateArrayParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_CreateBoundFunctionParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_304b {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_CreateFunctionContextParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_CreateGeneratorObjectParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_CreateLiteralParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_DefineNamedOwnPropertyParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_DeoptimizeParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_ElementAccess {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_ElementsTransition {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_5b53 {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_EmbeddedHintParameter {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_ExitMachineGraphParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_FastApiCallParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_FeedbackParameter {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_FeedbackSource {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_FieldAccess {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_ForInParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_ForOfNextParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_FrameStateInfo {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_GetIteratorParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_GetTemplateObjectParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_GrowFastElementsParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_IfValueParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_JSWasmCallParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_LoadDictionaryFieldParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_LoadGlobalParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_LoadLaneParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_LoadTransformParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_LoadTrustedPointerParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_NamedAccess {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_NewArgumentsElementsParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_NumberOperationHint {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_NumberOperationParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_ObjectAccess {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_ObjectStateInfo {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_ParameterInfo {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_PropertyAccess {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_RegionObservability {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_RelocatablePtrConstantInfo {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_SLVerifierHintParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_ScopeInfoRef {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_SelectParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_SetPrototypePropertiesParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_SharedFunctionInfoRef {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_ShiftKind {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_S128ImmediateParameter {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_SparseInputMask {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_SpeculativeBigIntAsNParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_StackCheckKind {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_StackSlotRepresentation {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_StoreGlobalParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_StoreLaneParameters {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_StorePairRepresentation {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_StoreRepresentation {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_ToObjectMode {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_TrapId {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_TruncateKind {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_Type {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_TypedObjectStateInfo {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_TypedStateValueInfo {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_UseInfo {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_WasmElementInfo {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_WasmFieldInfo {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_WasmTypeCheckConfig {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_ValueType {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }
}

impl Operator1_bool {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: bool,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_bool_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_const_i8_ptr {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: *const i8,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_const_i8_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_const_CallDescriptor_ptr {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: *const CallDescriptor,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_const_CallDescriptor_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_const_ArrayType_ptr {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: *const ArrayType,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_const_ArrayType_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_f64 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: f64,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_f64_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_f32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: f32,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_f32_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_i32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: i32,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_isize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: isize,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_isize_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_u32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: u32,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_u32_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_usize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: usize,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_usize_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_AtomicMemoryOrder {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: AtomicMemoryOrder,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_AtomicMemoryOrder_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_BranchHint {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: BranchHint,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_BranchHint_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_ConvertReceiverMode {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ConvertReceiverMode,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ConvertReceiverMode_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_CreateArgumentsType {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateArgumentsType,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CreateArgumentsType_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_ElementsKind {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ElementsKind,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ElementsKind_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_ExternalArrayType {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ExternalArrayType,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ExternalArrayType_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_ExternalReference {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ExternalReference,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ExternalReference_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_Float64 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: Float64,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_Float64_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_Handle_FeedbackCell {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: Handle_FeedbackCell,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_Handle_FeedbackCell_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_Handle_HeapObject {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: Handle_HeapObject,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_Handle_HeapObject_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_MachineRepresentation {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: MachineRepresentation,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_MachineRepresentation_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_MachineType {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: MachineType,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_MachineType_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_SilenceNanMode {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: SilenceNanMode,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_SilenceNanMode_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_ZoneCompactSet_MapRef {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ZoneCompactSet_MapRef,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ZoneCompactSet_MapRef_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_4b7a {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TransitionAndStoreElementParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_4b7a_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_6b58 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TransitionAndStoreNonNumberElementParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_6b58_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_f154 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TransitionAndStoreNumberElementParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_f154_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_AllocateParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: AllocateParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_AllocateParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_AssertNotNullParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: AssertNotNullParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_AssertNotNullParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_AssertParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: AssertParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_AssertParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_AtomicLoadParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: AtomicLoadParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_AtomicLoadParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_AtomicOpParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: AtomicOpParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_AtomicOpParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_AtomicStoreParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: AtomicStoreParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_AtomicStoreParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_BigIntOperationHint {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: BigIntOperationHint,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_BigIntOperationHint_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_BigIntOperationParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: BigIntOperationParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_BigIntOperationParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_BranchParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: BranchParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_BranchParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_CallForwardVarargsParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CallForwardVarargsParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CallForwardVarargsParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_CallParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CallParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CallParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_CallRuntimeParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CallRuntimeParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CallRuntimeParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_CheckBoundsParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckBoundsParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CheckBoundsParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_CheckFloat64HoleParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckFloat64HoleParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CheckFloat64HoleParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_CheckForMinusZeroMode {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckForMinusZeroMode,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CheckForMinusZeroMode_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_CheckHomomorphicParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckHomomorphicParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CheckHomomorphicParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_CheckIfParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckIfParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CheckIfParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_CheckMapsParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckMapsParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CheckMapsParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_CheckMinusZeroParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckMinusZeroParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CheckMinusZeroParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_CheckParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CheckParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_CheckTaggedInputParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckTaggedInputParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CheckTaggedInputParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_CloneObjectParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CloneObjectParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CloneObjectParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_f043 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ConstructForwardVarargsParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_f043_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_ConstructParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ConstructParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ConstructParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_ContextAccess {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ContextAccess,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ContextAccess_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_CreateArrayIteratorParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateArrayIteratorParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CreateArrayIteratorParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_CreateArrayParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateArrayParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CreateArrayParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_CreateBoundFunctionParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateBoundFunctionParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CreateBoundFunctionParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_304b {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateCollectionIteratorParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_304b_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_CreateFunctionContextParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateFunctionContextParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CreateFunctionContextParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_CreateGeneratorObjectParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateGeneratorObjectParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CreateGeneratorObjectParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_CreateLiteralParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateLiteralParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CreateLiteralParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_DefineNamedOwnPropertyParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: DefineNamedOwnPropertyParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_DefineNamedOwnPropertyParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_DeoptimizeParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: DeoptimizeParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_DeoptimizeParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_ElementAccess {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ElementAccess,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ElementAccess_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_ElementsTransition {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ElementsTransition,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ElementsTransition_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_5b53 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ElementsTransitionWithMultipleSources,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_5b53_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_EmbeddedHintParameter {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: EmbeddedHintParameter,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_EmbeddedHintParameter_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_ExitMachineGraphParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ExitMachineGraphParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ExitMachineGraphParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_FastApiCallParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: FastApiCallParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_FastApiCallParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_FeedbackParameter {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: FeedbackParameter,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_FeedbackParameter_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_FeedbackSource {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: FeedbackSource,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_FeedbackSource_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_FieldAccess {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: FieldAccess,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_FieldAccess_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_ForInParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ForInParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ForInParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_ForOfNextParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ForOfNextParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ForOfNextParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_FrameStateInfo {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: FrameStateInfo,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_FrameStateInfo_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_GetIteratorParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: GetIteratorParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_GetIteratorParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_GetTemplateObjectParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: GetTemplateObjectParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_GetTemplateObjectParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_GrowFastElementsParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: GrowFastElementsParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_GrowFastElementsParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_IfValueParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: IfValueParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_IfValueParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_JSWasmCallParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: JSWasmCallParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_JSWasmCallParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_LoadDictionaryFieldParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: LoadDictionaryFieldParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_LoadDictionaryFieldParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_LoadGlobalParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: LoadGlobalParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_LoadGlobalParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_LoadLaneParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: LoadLaneParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_LoadLaneParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_LoadTransformParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: LoadTransformParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_LoadTransformParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_LoadTrustedPointerParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: LoadTrustedPointerParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_LoadTrustedPointerParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_NamedAccess {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: NamedAccess,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_NamedAccess_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_NewArgumentsElementsParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: NewArgumentsElementsParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_NewArgumentsElementsParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_NumberOperationHint {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: NumberOperationHint,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_NumberOperationHint_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_NumberOperationParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: NumberOperationParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_NumberOperationParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_ObjectAccess {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ObjectAccess,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ObjectAccess_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_ObjectStateInfo {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ObjectStateInfo,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ObjectStateInfo_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_ParameterInfo {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ParameterInfo,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ParameterInfo_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_PropertyAccess {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: PropertyAccess,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_PropertyAccess_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_RegionObservability {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: RegionObservability,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_RegionObservability_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_RelocatablePtrConstantInfo {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: RelocatablePtrConstantInfo,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_RelocatablePtrConstantInfo_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_SLVerifierHintParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: SLVerifierHintParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_SLVerifierHintParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_ScopeInfoRef {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ScopeInfoRef,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ScopeInfoRef_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_SelectParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: SelectParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_SelectParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_SetPrototypePropertiesParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: SetPrototypePropertiesParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_SetPrototypePropertiesParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_SharedFunctionInfoRef {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: SharedFunctionInfoRef,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_SharedFunctionInfoRef_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_ShiftKind {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ShiftKind,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ShiftKind_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_S128ImmediateParameter {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: S128ImmediateParameter,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_S128ImmediateParameter_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_SparseInputMask {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: SparseInputMask,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_SparseInputMask_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_SpeculativeBigIntAsNParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: SpeculativeBigIntAsNParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_SpeculativeBigIntAsNParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_StackCheckKind {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: StackCheckKind,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_StackCheckKind_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_StackSlotRepresentation {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: StackSlotRepresentation,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_StackSlotRepresentation_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_StoreGlobalParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: StoreGlobalParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_StoreGlobalParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_StoreLaneParameters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: StoreLaneParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_StoreLaneParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_StorePairRepresentation {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: StorePairRepresentation,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_StorePairRepresentation_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_StoreRepresentation {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: StoreRepresentation,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_StoreRepresentation_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_ToObjectMode {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ToObjectMode,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ToObjectMode_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_TrapId {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TrapId,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_TrapId_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_TruncateKind {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TruncateKind,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_TruncateKind_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_Type {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: Type,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_Type_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_TypedObjectStateInfo {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TypedObjectStateInfo,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_TypedObjectStateInfo_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_TypedStateValueInfo {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TypedStateValueInfo,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_TypedStateValueInfo_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_UseInfo {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: UseInfo,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_UseInfo_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_WasmElementInfo {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: WasmElementInfo,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_WasmElementInfo_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_WasmFieldInfo {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: WasmFieldInfo,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_WasmFieldInfo_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_WasmTypeCheckConfig {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: WasmTypeCheckConfig,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_WasmTypeCheckConfig_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_ValueType {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ValueType,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ValueType_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }
}

impl Operator1_bool {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const bool { &raw const (*this).parameter_ }
}

impl Operator1_const_i8_ptr {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const *const i8 { &raw const (*this).parameter_ }
}

impl Operator1_const_CallDescriptor_ptr {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const *const CallDescriptor { &raw const (*this).parameter_ }
}

impl Operator1_const_ArrayType_ptr {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const *const ArrayType { &raw const (*this).parameter_ }
}

impl Operator1_f64 {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const f64 { &raw const (*this).parameter_ }
}

impl Operator1_f32 {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const f32 { &raw const (*this).parameter_ }
}

impl Operator1_i32 {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const i32 { &raw const (*this).parameter_ }
}

impl Operator1_isize {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const isize { &raw const (*this).parameter_ }
}

impl Operator1_u32 {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const u32 { &raw const (*this).parameter_ }
}

impl Operator1_usize {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const usize { &raw const (*this).parameter_ }
}

impl Operator1_AtomicMemoryOrder {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const AtomicMemoryOrder { &raw const (*this).parameter_ }
}

impl Operator1_BranchHint {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const BranchHint { &raw const (*this).parameter_ }
}

impl Operator1_ConvertReceiverMode {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ConvertReceiverMode { &raw const (*this).parameter_ }
}

impl Operator1_CreateArgumentsType {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CreateArgumentsType { &raw const (*this).parameter_ }
}

impl Operator1_ElementsKind {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ElementsKind { &raw const (*this).parameter_ }
}

impl Operator1_ExternalArrayType {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ExternalArrayType { &raw const (*this).parameter_ }
}

impl Operator1_ExternalReference {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ExternalReference { &raw const (*this).parameter_ }
}

impl Operator1_Float64 {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const Float64 { &raw const (*this).parameter_ }
}

impl Operator1_Handle_FeedbackCell {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const Handle_FeedbackCell { &raw const (*this).parameter_ }
}

impl Operator1_Handle_HeapObject {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const Handle_HeapObject { &raw const (*this).parameter_ }
}

impl Operator1_MachineRepresentation {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const MachineRepresentation { &raw const (*this).parameter_ }
}

impl Operator1_MachineType {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const MachineType { &raw const (*this).parameter_ }
}

impl Operator1_SilenceNanMode {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const SilenceNanMode { &raw const (*this).parameter_ }
}

impl Operator1_ZoneCompactSet_MapRef {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ZoneCompactSet_MapRef { &raw const (*this).parameter_ }
}

impl Operator1_4b7a {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const TransitionAndStoreElementParameters {
        &raw const (*this).parameter_
    }
}

impl Operator1_6b58 {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const TransitionAndStoreNonNumberElementParameters {
        &raw const (*this).parameter_
    }
}

impl Operator1_f154 {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const TransitionAndStoreNumberElementParameters {
        &raw const (*this).parameter_
    }
}

impl Operator1_AllocateParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const AllocateParameters { &raw const (*this).parameter_ }
}

impl Operator1_AssertNotNullParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const AssertNotNullParameters { &raw const (*this).parameter_ }
}

impl Operator1_AssertParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const AssertParameters { &raw const (*this).parameter_ }
}

impl Operator1_AtomicLoadParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const AtomicLoadParameters { &raw const (*this).parameter_ }
}

impl Operator1_AtomicOpParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const AtomicOpParameters { &raw const (*this).parameter_ }
}

impl Operator1_AtomicStoreParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const AtomicStoreParameters { &raw const (*this).parameter_ }
}

impl Operator1_BigIntOperationHint {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const BigIntOperationHint { &raw const (*this).parameter_ }
}

impl Operator1_BigIntOperationParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const BigIntOperationParameters { &raw const (*this).parameter_ }
}

impl Operator1_BranchParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const BranchParameters { &raw const (*this).parameter_ }
}

impl Operator1_CallForwardVarargsParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CallForwardVarargsParameters { &raw const (*this).parameter_ }
}

impl Operator1_CallParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CallParameters { &raw const (*this).parameter_ }
}

impl Operator1_CallRuntimeParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CallRuntimeParameters { &raw const (*this).parameter_ }
}

impl Operator1_CheckBoundsParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CheckBoundsParameters { &raw const (*this).parameter_ }
}

impl Operator1_CheckFloat64HoleParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CheckFloat64HoleParameters { &raw const (*this).parameter_ }
}

impl Operator1_CheckForMinusZeroMode {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CheckForMinusZeroMode { &raw const (*this).parameter_ }
}

impl Operator1_CheckHomomorphicParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CheckHomomorphicParameters { &raw const (*this).parameter_ }
}

impl Operator1_CheckIfParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CheckIfParameters { &raw const (*this).parameter_ }
}

impl Operator1_CheckMapsParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CheckMapsParameters { &raw const (*this).parameter_ }
}

impl Operator1_CheckMinusZeroParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CheckMinusZeroParameters { &raw const (*this).parameter_ }
}

impl Operator1_CheckParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CheckParameters { &raw const (*this).parameter_ }
}

impl Operator1_CheckTaggedInputParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CheckTaggedInputParameters { &raw const (*this).parameter_ }
}

impl Operator1_CloneObjectParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CloneObjectParameters { &raw const (*this).parameter_ }
}

impl Operator1_f043 {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ConstructForwardVarargsParameters {
        &raw const (*this).parameter_
    }
}

impl Operator1_ConstructParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ConstructParameters { &raw const (*this).parameter_ }
}

impl Operator1_ContextAccess {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ContextAccess { &raw const (*this).parameter_ }
}

impl Operator1_CreateArrayIteratorParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CreateArrayIteratorParameters { &raw const (*this).parameter_ }
}

impl Operator1_CreateArrayParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CreateArrayParameters { &raw const (*this).parameter_ }
}

impl Operator1_CreateBoundFunctionParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CreateBoundFunctionParameters { &raw const (*this).parameter_ }
}

impl Operator1_304b {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CreateCollectionIteratorParameters {
        &raw const (*this).parameter_
    }
}

impl Operator1_CreateFunctionContextParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CreateFunctionContextParameters {
        &raw const (*this).parameter_
    }
}

impl Operator1_CreateGeneratorObjectParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CreateGeneratorObjectParameters {
        &raw const (*this).parameter_
    }
}

impl Operator1_CreateLiteralParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const CreateLiteralParameters { &raw const (*this).parameter_ }
}

impl Operator1_DefineNamedOwnPropertyParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const DefineNamedOwnPropertyParameters {
        &raw const (*this).parameter_
    }
}

impl Operator1_DeoptimizeParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const DeoptimizeParameters { &raw const (*this).parameter_ }
}

impl Operator1_ElementAccess {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ElementAccess { &raw const (*this).parameter_ }
}

impl Operator1_ElementsTransition {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ElementsTransition { &raw const (*this).parameter_ }
}

impl Operator1_5b53 {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ElementsTransitionWithMultipleSources {
        &raw const (*this).parameter_
    }
}

impl Operator1_EmbeddedHintParameter {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const EmbeddedHintParameter { &raw const (*this).parameter_ }
}

impl Operator1_ExitMachineGraphParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ExitMachineGraphParameters { &raw const (*this).parameter_ }
}

impl Operator1_FastApiCallParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const FastApiCallParameters { &raw const (*this).parameter_ }
}

impl Operator1_FeedbackParameter {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const FeedbackParameter { &raw const (*this).parameter_ }
}

impl Operator1_FeedbackSource {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const FeedbackSource { &raw const (*this).parameter_ }
}

impl Operator1_FieldAccess {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const FieldAccess { &raw const (*this).parameter_ }
}

impl Operator1_ForInParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ForInParameters { &raw const (*this).parameter_ }
}

impl Operator1_ForOfNextParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ForOfNextParameters { &raw const (*this).parameter_ }
}

impl Operator1_FrameStateInfo {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const FrameStateInfo { &raw const (*this).parameter_ }
}

impl Operator1_GetIteratorParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const GetIteratorParameters { &raw const (*this).parameter_ }
}

impl Operator1_GetTemplateObjectParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const GetTemplateObjectParameters { &raw const (*this).parameter_ }
}

impl Operator1_GrowFastElementsParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const GrowFastElementsParameters { &raw const (*this).parameter_ }
}

impl Operator1_IfValueParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const IfValueParameters { &raw const (*this).parameter_ }
}

impl Operator1_JSWasmCallParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const JSWasmCallParameters { &raw const (*this).parameter_ }
}

impl Operator1_LoadDictionaryFieldParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const LoadDictionaryFieldParameters { &raw const (*this).parameter_ }
}

impl Operator1_LoadGlobalParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const LoadGlobalParameters { &raw const (*this).parameter_ }
}

impl Operator1_LoadLaneParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const LoadLaneParameters { &raw const (*this).parameter_ }
}

impl Operator1_LoadTransformParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const LoadTransformParameters { &raw const (*this).parameter_ }
}

impl Operator1_LoadTrustedPointerParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const LoadTrustedPointerParameters { &raw const (*this).parameter_ }
}

impl Operator1_NamedAccess {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const NamedAccess { &raw const (*this).parameter_ }
}

impl Operator1_NewArgumentsElementsParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const NewArgumentsElementsParameters {
        &raw const (*this).parameter_
    }
}

impl Operator1_NumberOperationHint {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const NumberOperationHint { &raw const (*this).parameter_ }
}

impl Operator1_NumberOperationParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const NumberOperationParameters { &raw const (*this).parameter_ }
}

impl Operator1_ObjectAccess {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ObjectAccess { &raw const (*this).parameter_ }
}

impl Operator1_ObjectStateInfo {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ObjectStateInfo { &raw const (*this).parameter_ }
}

impl Operator1_ParameterInfo {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ParameterInfo { &raw const (*this).parameter_ }
}

impl Operator1_PropertyAccess {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const PropertyAccess { &raw const (*this).parameter_ }
}

impl Operator1_RegionObservability {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const RegionObservability { &raw const (*this).parameter_ }
}

impl Operator1_RelocatablePtrConstantInfo {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const RelocatablePtrConstantInfo { &raw const (*this).parameter_ }
}

impl Operator1_SLVerifierHintParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const SLVerifierHintParameters { &raw const (*this).parameter_ }
}

impl Operator1_ScopeInfoRef {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ScopeInfoRef { &raw const (*this).parameter_ }
}

impl Operator1_SelectParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const SelectParameters { &raw const (*this).parameter_ }
}

impl Operator1_SetPrototypePropertiesParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const SetPrototypePropertiesParameters {
        &raw const (*this).parameter_
    }
}

impl Operator1_SharedFunctionInfoRef {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const SharedFunctionInfoRef { &raw const (*this).parameter_ }
}

impl Operator1_ShiftKind {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ShiftKind { &raw const (*this).parameter_ }
}

impl Operator1_S128ImmediateParameter {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const S128ImmediateParameter { &raw const (*this).parameter_ }
}

impl Operator1_SparseInputMask {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const SparseInputMask { &raw const (*this).parameter_ }
}

impl Operator1_SpeculativeBigIntAsNParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const SpeculativeBigIntAsNParameters {
        &raw const (*this).parameter_
    }
}

impl Operator1_StackCheckKind {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const StackCheckKind { &raw const (*this).parameter_ }
}

impl Operator1_StackSlotRepresentation {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const StackSlotRepresentation { &raw const (*this).parameter_ }
}

impl Operator1_StoreGlobalParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const StoreGlobalParameters { &raw const (*this).parameter_ }
}

impl Operator1_StoreLaneParameters {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const StoreLaneParameters { &raw const (*this).parameter_ }
}

impl Operator1_StorePairRepresentation {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const StorePairRepresentation { &raw const (*this).parameter_ }
}

impl Operator1_StoreRepresentation {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const StoreRepresentation { &raw const (*this).parameter_ }
}

impl Operator1_ToObjectMode {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ToObjectMode { &raw const (*this).parameter_ }
}

impl Operator1_TrapId {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const TrapId { &raw const (*this).parameter_ }
}

impl Operator1_TruncateKind {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const TruncateKind { &raw const (*this).parameter_ }
}

impl Operator1_Type {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const Type { &raw const (*this).parameter_ }
}

impl Operator1_TypedObjectStateInfo {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const TypedObjectStateInfo { &raw const (*this).parameter_ }
}

impl Operator1_TypedStateValueInfo {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const TypedStateValueInfo { &raw const (*this).parameter_ }
}

impl Operator1_UseInfo {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const UseInfo { &raw const (*this).parameter_ }
}

impl Operator1_WasmElementInfo {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const WasmElementInfo { &raw const (*this).parameter_ }
}

impl Operator1_WasmFieldInfo {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const WasmFieldInfo { &raw const (*this).parameter_ }
}

impl Operator1_WasmTypeCheckConfig {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const WasmTypeCheckConfig { &raw const (*this).parameter_ }
}

impl Operator1_ValueType {
    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const ValueType { &raw const (*this).parameter_ }
}

impl Operator1_bool {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_bool { _empty: 0 } as *mut OpEqualTo_bool as *const equal_to_bool))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_const_i8_ptr {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_const_i8_ptr { _empty: 0 } as *mut OpEqualTo_const_i8_ptr as *const equal_to_const_i8_ptr))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_const_CallDescriptor_ptr {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_const_CallDescriptor_ptr { _empty: 0 } as *mut OpEqualTo_const_CallDescriptor_ptr
            as *const equal_to_const_CallDescriptor_ptr))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_const_ArrayType_ptr {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_const_ArrayType_ptr { _empty: 0 } as *mut OpEqualTo_const_ArrayType_ptr
            as *const equal_to_const_ArrayType_ptr))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_f64 {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_f64 { _empty: 0 } as *mut OpEqualTo_f64 as *const bit_equal_to_f64))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_f32 {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_f32 { _empty: 0 } as *mut OpEqualTo_f32 as *const bit_equal_to_f32))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_i32 {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_i32 { _empty: 0 } as *mut OpEqualTo_i32 as *const equal_to_i32))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_isize {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_isize { _empty: 0 } as *mut OpEqualTo_isize as *const equal_to_isize))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_u32 {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_u32 { _empty: 0 } as *mut OpEqualTo_u32 as *const equal_to_u32))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_usize {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_usize { _empty: 0 } as *mut OpEqualTo_usize as *const equal_to_usize))
            .__Cr_call_usize_ref_usize_ref_const_38365(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_AtomicMemoryOrder {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_AtomicMemoryOrder { _empty: 0 } as *mut OpEqualTo_AtomicMemoryOrder
            as *const equal_to_AtomicMemoryOrder))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_BranchHint {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_BranchHint { _empty: 0 } as *mut OpEqualTo_BranchHint as *const equal_to_BranchHint))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_ConvertReceiverMode {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_ConvertReceiverMode { _empty: 0 } as *mut OpEqualTo_ConvertReceiverMode
            as *const equal_to_ConvertReceiverMode))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_CreateArgumentsType {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_CreateArgumentsType { _empty: 0 } as *mut OpEqualTo_CreateArgumentsType
            as *const equal_to_CreateArgumentsType))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_ElementsKind {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_ElementsKind { _empty: 0 } as *mut OpEqualTo_ElementsKind as *const equal_to_ElementsKind))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_ExternalArrayType {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_ExternalArrayType { _empty: 0 } as *mut OpEqualTo_ExternalArrayType
            as *const equal_to_ExternalArrayType))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_ExternalReference {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_ExternalReference { _empty: 0 } as *mut OpEqualTo_ExternalReference
            as *const equal_to_ExternalReference))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_Float64 {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_Float64 { _empty: 0 } as *mut OpEqualTo_Float64 as *const equal_to_Float64))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_Handle_FeedbackCell {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_Handle_FeedbackCell { _empty: 0 } as *mut OpEqualTo_Handle_FeedbackCell
            as *const Handle_FeedbackCell_equal_to))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_Handle_HeapObject {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_Handle_HeapObject { _empty: 0 } as *mut OpEqualTo_Handle_HeapObject
            as *const Handle_HeapObject_equal_to))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_MachineRepresentation {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_MachineRepresentation { _empty: 0 } as *mut OpEqualTo_MachineRepresentation
            as *const equal_to_MachineRepresentation))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_MachineType {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_MachineType { _empty: 0 } as *mut OpEqualTo_MachineType as *const equal_to_MachineType))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_SilenceNanMode {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_SilenceNanMode { _empty: 0 } as *mut OpEqualTo_SilenceNanMode
            as *const equal_to_SilenceNanMode))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_ZoneCompactSet_MapRef {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_ZoneCompactSet_MapRef { _empty: 0 } as *mut OpEqualTo_ZoneCompactSet_MapRef
            as *const equal_to_ZoneCompactSet_MapRef))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_4b7a {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_8701 { _empty: 0 } as *mut OpEqualTo_8701 as *const equal_to_22e6))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_6b58 {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_308f { _empty: 0 } as *mut OpEqualTo_308f as *const equal_to_47d2))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_f154 {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_7df5 { _empty: 0 } as *mut OpEqualTo_7df5 as *const equal_to_426c))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_AllocateParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_AllocateParameters { _empty: 0 } as *mut OpEqualTo_AllocateParameters
            as *const equal_to_AllocateParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_AssertNotNullParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_AssertNotNullParameters { _empty: 0 } as *mut OpEqualTo_AssertNotNullParameters
            as *const equal_to_AssertNotNullParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_AssertParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_AssertParameters { _empty: 0 } as *mut OpEqualTo_AssertParameters
            as *const equal_to_AssertParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_AtomicLoadParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_AtomicLoadParameters { _empty: 0 } as *mut OpEqualTo_AtomicLoadParameters
            as *const equal_to_AtomicLoadParameters))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_AtomicOpParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_AtomicOpParameters { _empty: 0 } as *mut OpEqualTo_AtomicOpParameters
            as *const equal_to_AtomicOpParameters))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_AtomicStoreParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_AtomicStoreParameters { _empty: 0 } as *mut OpEqualTo_AtomicStoreParameters
            as *const equal_to_AtomicStoreParameters))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_BigIntOperationHint {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_BigIntOperationHint { _empty: 0 } as *mut OpEqualTo_BigIntOperationHint
            as *const equal_to_BigIntOperationHint))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_BigIntOperationParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_BigIntOperationParameters { _empty: 0 } as *mut OpEqualTo_BigIntOperationParameters
            as *const equal_to_BigIntOperationParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_BranchParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_BranchParameters { _empty: 0 } as *mut OpEqualTo_BranchParameters
            as *const equal_to_BranchParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_CallForwardVarargsParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_CallForwardVarargsParameters { _empty: 0 } as *mut OpEqualTo_CallForwardVarargsParameters
            as *const equal_to_CallForwardVarargsParameters))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_CallParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_CallParameters { _empty: 0 } as *mut OpEqualTo_CallParameters
            as *const equal_to_CallParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_CallRuntimeParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_CallRuntimeParameters { _empty: 0 } as *mut OpEqualTo_CallRuntimeParameters
            as *const equal_to_CallRuntimeParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_CheckBoundsParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_CheckBoundsParameters { _empty: 0 } as *mut OpEqualTo_CheckBoundsParameters
            as *const equal_to_CheckBoundsParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_CheckFloat64HoleParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_CheckFloat64HoleParameters { _empty: 0 } as *mut OpEqualTo_CheckFloat64HoleParameters
            as *const equal_to_CheckFloat64HoleParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_CheckForMinusZeroMode {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_CheckForMinusZeroMode { _empty: 0 } as *mut OpEqualTo_CheckForMinusZeroMode
            as *const equal_to_CheckForMinusZeroMode))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_CheckHomomorphicParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_CheckHomomorphicParameters { _empty: 0 } as *mut OpEqualTo_CheckHomomorphicParameters
            as *const equal_to_CheckHomomorphicParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_CheckIfParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_CheckIfParameters { _empty: 0 } as *mut OpEqualTo_CheckIfParameters
            as *const equal_to_CheckIfParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_CheckMapsParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_CheckMapsParameters { _empty: 0 } as *mut OpEqualTo_CheckMapsParameters
            as *const equal_to_CheckMapsParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_CheckMinusZeroParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_CheckMinusZeroParameters { _empty: 0 } as *mut OpEqualTo_CheckMinusZeroParameters
            as *const equal_to_CheckMinusZeroParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_CheckParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_CheckParameters { _empty: 0 } as *mut OpEqualTo_CheckParameters
            as *const equal_to_CheckParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_CheckTaggedInputParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_CheckTaggedInputParameters { _empty: 0 } as *mut OpEqualTo_CheckTaggedInputParameters
            as *const equal_to_CheckTaggedInputParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_CloneObjectParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_CloneObjectParameters { _empty: 0 } as *mut OpEqualTo_CloneObjectParameters
            as *const equal_to_CloneObjectParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_f043 {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_72d9 { _empty: 0 } as *mut OpEqualTo_72d9 as *const equal_to_75ca))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_ConstructParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_ConstructParameters { _empty: 0 } as *mut OpEqualTo_ConstructParameters
            as *const equal_to_ConstructParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_ContextAccess {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_ContextAccess { _empty: 0 } as *mut OpEqualTo_ContextAccess as *const equal_to_ContextAccess))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_CreateArrayIteratorParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_CreateArrayIteratorParameters { _empty: 0 } as *mut OpEqualTo_CreateArrayIteratorParameters
            as *const equal_to_CreateArrayIteratorParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_CreateArrayParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_CreateArrayParameters { _empty: 0 } as *mut OpEqualTo_CreateArrayParameters
            as *const equal_to_CreateArrayParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_CreateBoundFunctionParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_CreateBoundFunctionParameters { _empty: 0 } as *mut OpEqualTo_CreateBoundFunctionParameters
            as *const equal_to_CreateBoundFunctionParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_304b {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_b7a2 { _empty: 0 } as *mut OpEqualTo_b7a2 as *const equal_to_bd0b))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_CreateFunctionContextParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_CreateFunctionContextParameters { _empty: 0 }
            as *mut OpEqualTo_CreateFunctionContextParameters
            as *const equal_to_CreateFunctionContextParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_CreateGeneratorObjectParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_CreateGeneratorObjectParameters { _empty: 0 }
            as *mut OpEqualTo_CreateGeneratorObjectParameters
            as *const equal_to_CreateGeneratorObjectParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_CreateLiteralParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_CreateLiteralParameters { _empty: 0 } as *mut OpEqualTo_CreateLiteralParameters
            as *const equal_to_CreateLiteralParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_DefineNamedOwnPropertyParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_DefineNamedOwnPropertyParameters { _empty: 0 }
            as *mut OpEqualTo_DefineNamedOwnPropertyParameters
            as *const equal_to_DefineNamedOwnPropertyParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_DeoptimizeParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_DeoptimizeParameters { _empty: 0 } as *mut OpEqualTo_DeoptimizeParameters
            as *const equal_to_DeoptimizeParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_ElementAccess {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_ElementAccess { _empty: 0 } as *mut OpEqualTo_ElementAccess as *const equal_to_ElementAccess))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_ElementsTransition {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_ElementsTransition { _empty: 0 } as *mut OpEqualTo_ElementsTransition
            as *const equal_to_ElementsTransition))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_5b53 {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_ea62 { _empty: 0 } as *mut OpEqualTo_ea62 as *const equal_to_3ffc))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_EmbeddedHintParameter {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_EmbeddedHintParameter { _empty: 0 } as *mut OpEqualTo_EmbeddedHintParameter
            as *const equal_to_EmbeddedHintParameter))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_ExitMachineGraphParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_ExitMachineGraphParameters { _empty: 0 } as *mut OpEqualTo_ExitMachineGraphParameters
            as *const equal_to_ExitMachineGraphParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_FastApiCallParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_FastApiCallParameters { _empty: 0 } as *mut OpEqualTo_FastApiCallParameters
            as *const equal_to_FastApiCallParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_FeedbackParameter {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_FeedbackParameter { _empty: 0 } as *mut OpEqualTo_FeedbackParameter
            as *const equal_to_FeedbackParameter))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_FeedbackSource {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_FeedbackSource { _empty: 0 } as *mut OpEqualTo_FeedbackSource
            as *const equal_to_FeedbackSource))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_FieldAccess {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_FieldAccess { _empty: 0 } as *mut OpEqualTo_FieldAccess as *const equal_to_FieldAccess))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_ForInParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_ForInParameters { _empty: 0 } as *mut OpEqualTo_ForInParameters
            as *const equal_to_ForInParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_ForOfNextParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_ForOfNextParameters { _empty: 0 } as *mut OpEqualTo_ForOfNextParameters
            as *const equal_to_ForOfNextParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_FrameStateInfo {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_FrameStateInfo { _empty: 0 } as *mut OpEqualTo_FrameStateInfo
            as *const equal_to_FrameStateInfo))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_GetIteratorParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_GetIteratorParameters { _empty: 0 } as *mut OpEqualTo_GetIteratorParameters
            as *const equal_to_GetIteratorParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_GetTemplateObjectParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_GetTemplateObjectParameters { _empty: 0 } as *mut OpEqualTo_GetTemplateObjectParameters
            as *const equal_to_GetTemplateObjectParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_GrowFastElementsParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_GrowFastElementsParameters { _empty: 0 } as *mut OpEqualTo_GrowFastElementsParameters
            as *const equal_to_GrowFastElementsParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_IfValueParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_IfValueParameters { _empty: 0 } as *mut OpEqualTo_IfValueParameters
            as *const equal_to_IfValueParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_JSWasmCallParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_JSWasmCallParameters { _empty: 0 } as *mut OpEqualTo_JSWasmCallParameters
            as *const equal_to_JSWasmCallParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_LoadDictionaryFieldParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_LoadDictionaryFieldParameters { _empty: 0 } as *mut OpEqualTo_LoadDictionaryFieldParameters
            as *const equal_to_LoadDictionaryFieldParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_LoadGlobalParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_LoadGlobalParameters { _empty: 0 } as *mut OpEqualTo_LoadGlobalParameters
            as *const equal_to_LoadGlobalParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_LoadLaneParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_LoadLaneParameters { _empty: 0 } as *mut OpEqualTo_LoadLaneParameters
            as *const equal_to_LoadLaneParameters))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_LoadTransformParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_LoadTransformParameters { _empty: 0 } as *mut OpEqualTo_LoadTransformParameters
            as *const equal_to_LoadTransformParameters))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_LoadTrustedPointerParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_LoadTrustedPointerParameters { _empty: 0 } as *mut OpEqualTo_LoadTrustedPointerParameters
            as *const equal_to_LoadTrustedPointerParameters))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_NamedAccess {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_NamedAccess { _empty: 0 } as *mut OpEqualTo_NamedAccess as *const equal_to_NamedAccess))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_NewArgumentsElementsParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_NewArgumentsElementsParameters { _empty: 0 } as *mut OpEqualTo_NewArgumentsElementsParameters
            as *const equal_to_NewArgumentsElementsParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_NumberOperationHint {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_NumberOperationHint { _empty: 0 } as *mut OpEqualTo_NumberOperationHint
            as *const equal_to_NumberOperationHint))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_NumberOperationParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_NumberOperationParameters { _empty: 0 } as *mut OpEqualTo_NumberOperationParameters
            as *const equal_to_NumberOperationParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_ObjectAccess {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_ObjectAccess { _empty: 0 } as *mut OpEqualTo_ObjectAccess as *const equal_to_ObjectAccess))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_ObjectStateInfo {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_ObjectStateInfo { _empty: 0 } as *mut OpEqualTo_ObjectStateInfo
            as *const equal_to_ObjectStateInfo))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_ParameterInfo {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_ParameterInfo { _empty: 0 } as *mut OpEqualTo_ParameterInfo as *const equal_to_ParameterInfo))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_PropertyAccess {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_PropertyAccess { _empty: 0 } as *mut OpEqualTo_PropertyAccess
            as *const equal_to_PropertyAccess))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_RegionObservability {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_RegionObservability { _empty: 0 } as *mut OpEqualTo_RegionObservability
            as *const equal_to_RegionObservability))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_RelocatablePtrConstantInfo {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_RelocatablePtrConstantInfo { _empty: 0 } as *mut OpEqualTo_RelocatablePtrConstantInfo
            as *const equal_to_RelocatablePtrConstantInfo))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_SLVerifierHintParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_SLVerifierHintParameters { _empty: 0 } as *mut OpEqualTo_SLVerifierHintParameters
            as *const equal_to_SLVerifierHintParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_ScopeInfoRef {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_ScopeInfoRef { _empty: 0 } as *mut OpEqualTo_ScopeInfoRef as *const equal_to_ScopeInfoRef))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_SelectParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_SelectParameters { _empty: 0 } as *mut OpEqualTo_SelectParameters
            as *const equal_to_SelectParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_SetPrototypePropertiesParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_SetPrototypePropertiesParameters { _empty: 0 }
            as *mut OpEqualTo_SetPrototypePropertiesParameters
            as *const equal_to_SetPrototypePropertiesParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_SharedFunctionInfoRef {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_SharedFunctionInfoRef { _empty: 0 } as *mut OpEqualTo_SharedFunctionInfoRef
            as *const equal_to_SharedFunctionInfoRef))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_ShiftKind {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_ShiftKind { _empty: 0 } as *mut OpEqualTo_ShiftKind as *const equal_to_ShiftKind))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_S128ImmediateParameter {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_S128ImmediateParameter { _empty: 0 } as *mut OpEqualTo_S128ImmediateParameter
            as *const equal_to_S128ImmediateParameter))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_SparseInputMask {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_SparseInputMask { _empty: 0 } as *mut OpEqualTo_SparseInputMask
            as *const equal_to_SparseInputMask))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_SpeculativeBigIntAsNParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_SpeculativeBigIntAsNParameters { _empty: 0 } as *mut OpEqualTo_SpeculativeBigIntAsNParameters
            as *const equal_to_SpeculativeBigIntAsNParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_StackCheckKind {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_StackCheckKind { _empty: 0 } as *mut OpEqualTo_StackCheckKind
            as *const equal_to_StackCheckKind))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_StackSlotRepresentation {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_StackSlotRepresentation { _empty: 0 } as *mut OpEqualTo_StackSlotRepresentation
            as *const equal_to_StackSlotRepresentation))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_StoreGlobalParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_StoreGlobalParameters { _empty: 0 } as *mut OpEqualTo_StoreGlobalParameters
            as *const equal_to_StoreGlobalParameters))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_StoreLaneParameters {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_StoreLaneParameters { _empty: 0 } as *mut OpEqualTo_StoreLaneParameters
            as *const equal_to_StoreLaneParameters))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_StorePairRepresentation {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_StorePairRepresentation { _empty: 0 } as *mut OpEqualTo_StorePairRepresentation
            as *const equal_to_StorePairRepresentation))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_StoreRepresentation {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_StoreRepresentation { _empty: 0 } as *mut OpEqualTo_StoreRepresentation
            as *const equal_to_StoreRepresentation))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_ToObjectMode {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_ToObjectMode { _empty: 0 } as *mut OpEqualTo_ToObjectMode as *const equal_to_ToObjectMode))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_TrapId {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_TrapId { _empty: 0 } as *mut OpEqualTo_TrapId as *const equal_to_TrapId))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_TruncateKind {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_TruncateKind { _empty: 0 } as *mut OpEqualTo_TruncateKind as *const equal_to_TruncateKind))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_Type {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_Type { _empty: 0 } as *mut OpEqualTo_Type as *const equal_to_Type))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_TypedObjectStateInfo {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_TypedObjectStateInfo { _empty: 0 } as *mut OpEqualTo_TypedObjectStateInfo
            as *const equal_to_TypedObjectStateInfo))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_TypedStateValueInfo {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_TypedStateValueInfo { _empty: 0 } as *mut OpEqualTo_TypedStateValueInfo
            as *const equal_to_TypedStateValueInfo))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_UseInfo {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_UseInfo { _empty: 0 } as *mut OpEqualTo_UseInfo as *const equal_to_UseInfo))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_WasmElementInfo {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_WasmElementInfo { _empty: 0 } as *mut OpEqualTo_WasmElementInfo
            as *const equal_to_WasmElementInfo))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_WasmFieldInfo {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_WasmFieldInfo { _empty: 0 } as *mut OpEqualTo_WasmFieldInfo as *const equal_to_WasmFieldInfo))
            .call(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_WasmTypeCheckConfig {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_WasmTypeCheckConfig { _empty: 0 } as *mut OpEqualTo_WasmTypeCheckConfig
            as *const equal_to_WasmTypeCheckConfig))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_ValueType {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        (*(&mut OpEqualTo_ValueType { _empty: 0 } as *mut OpEqualTo_ValueType as *const equal_to_ValueType))
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }
}

impl Operator1_bool {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_bool { _empty: 0 } as *mut OpHash_bool as *const hash_bool)).call(*Self::parameter(this)),
        )
    }
}

impl Operator1_const_i8_ptr {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_const_i8_ptr { _empty: 0 } as *mut OpHash_const_i8_ptr as *const hash_const_i8_ptr))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_const_CallDescriptor_ptr {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_const_CallDescriptor_ptr { _empty: 0 } as *mut OpHash_const_CallDescriptor_ptr
                as *const hash_const_CallDescriptor_ptr))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_const_ArrayType_ptr {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_const_ArrayType_ptr { _empty: 0 } as *mut OpHash_const_ArrayType_ptr
                as *const hash_const_ArrayType_ptr))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_f64 {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_f64 { _empty: 0 } as *mut OpHash_f64 as *const bit_hash_f64)).call(*Self::parameter(this)),
        )
    }
}

impl Operator1_f32 {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_f32 { _empty: 0 } as *mut OpHash_f32 as *const bit_hash_f32)).call(*Self::parameter(this)),
        )
    }
}

impl Operator1_i32 {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_i32 { _empty: 0 } as *mut OpHash_i32 as *const hash_i32)).call(*Self::parameter(this)),
        )
    }
}

impl Operator1_isize {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_isize { _empty: 0 } as *mut OpHash_isize as *const hash_isize)).call(*Self::parameter(this)),
        )
    }
}

impl Operator1_u32 {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_u32 { _empty: 0 } as *mut OpHash_u32 as *const hash_u32)).call(*Self::parameter(this)),
        )
    }
}

impl Operator1_usize {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_usize { _empty: 0 } as *mut OpHash_usize as *const hash_usize)).call(*Self::parameter(this)),
        )
    }
}

impl Operator1_AtomicMemoryOrder {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_AtomicMemoryOrder { _empty: 0 } as *mut OpHash_AtomicMemoryOrder
                as *const hash_AtomicMemoryOrder))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_BranchHint {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_BranchHint { _empty: 0 } as *mut OpHash_BranchHint as *const hash_BranchHint))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_ConvertReceiverMode {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_ConvertReceiverMode { _empty: 0 } as *mut OpHash_ConvertReceiverMode
                as *const hash_ConvertReceiverMode))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_CreateArgumentsType {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_CreateArgumentsType { _empty: 0 } as *mut OpHash_CreateArgumentsType
                as *const hash_CreateArgumentsType))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_ElementsKind {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_ElementsKind { _empty: 0 } as *mut OpHash_ElementsKind as *const hash_ElementsKind))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_ExternalArrayType {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_ExternalArrayType { _empty: 0 } as *mut OpHash_ExternalArrayType
                as *const hash_ExternalArrayType))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_ExternalReference {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_ExternalReference { _empty: 0 } as *mut OpHash_ExternalReference
                as *const hash_ExternalReference))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_Float64 {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_Float64 { _empty: 0 } as *mut OpHash_Float64 as *const hash_Float64))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_Handle_FeedbackCell {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_Handle_FeedbackCell { _empty: 0 } as *mut OpHash_Handle_FeedbackCell
                as *const Handle_FeedbackCell_hash))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_Handle_HeapObject {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_Handle_HeapObject { _empty: 0 } as *mut OpHash_Handle_HeapObject
                as *const Handle_HeapObject_hash))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_MachineRepresentation {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_MachineRepresentation { _empty: 0 } as *mut OpHash_MachineRepresentation
                as *const hash_MachineRepresentation))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_MachineType {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_MachineType { _empty: 0 } as *mut OpHash_MachineType as *const hash_MachineType))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_SilenceNanMode {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_SilenceNanMode { _empty: 0 } as *mut OpHash_SilenceNanMode as *const hash_SilenceNanMode))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_ZoneCompactSet_MapRef {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_ZoneCompactSet_MapRef { _empty: 0 } as *mut OpHash_ZoneCompactSet_MapRef
                as *const hash_ZoneCompactSet_MapRef))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_4b7a {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_bf17 { _empty: 0 } as *mut OpHash_bf17 as *const hash_0075)).call(*Self::parameter(this)),
        )
    }
}

impl Operator1_6b58 {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_8613 { _empty: 0 } as *mut OpHash_8613 as *const hash_1d32)).call(*Self::parameter(this)),
        )
    }
}

impl Operator1_f154 {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_87f0 { _empty: 0 } as *mut OpHash_87f0 as *const hash_458f)).call(*Self::parameter(this)),
        )
    }
}

impl Operator1_AllocateParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_AllocateParameters { _empty: 0 } as *mut OpHash_AllocateParameters
                as *const hash_AllocateParameters))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_AssertNotNullParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_AssertNotNullParameters { _empty: 0 } as *mut OpHash_AssertNotNullParameters
                as *const hash_AssertNotNullParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_AssertParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_AssertParameters { _empty: 0 } as *mut OpHash_AssertParameters
                as *const hash_AssertParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_AtomicLoadParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_AtomicLoadParameters { _empty: 0 } as *mut OpHash_AtomicLoadParameters
                as *const hash_AtomicLoadParameters))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_AtomicOpParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_AtomicOpParameters { _empty: 0 } as *mut OpHash_AtomicOpParameters
                as *const hash_AtomicOpParameters))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_AtomicStoreParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_AtomicStoreParameters { _empty: 0 } as *mut OpHash_AtomicStoreParameters
                as *const hash_AtomicStoreParameters))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_BigIntOperationHint {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_BigIntOperationHint { _empty: 0 } as *mut OpHash_BigIntOperationHint
                as *const hash_BigIntOperationHint))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_BigIntOperationParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_BigIntOperationParameters { _empty: 0 } as *mut OpHash_BigIntOperationParameters
                as *const hash_BigIntOperationParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_BranchParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_BranchParameters { _empty: 0 } as *mut OpHash_BranchParameters
                as *const hash_BranchParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_CallForwardVarargsParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_CallForwardVarargsParameters { _empty: 0 } as *mut OpHash_CallForwardVarargsParameters
                as *const hash_CallForwardVarargsParameters))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_CallParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_CallParameters { _empty: 0 } as *mut OpHash_CallParameters as *const hash_CallParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_CallRuntimeParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_CallRuntimeParameters { _empty: 0 } as *mut OpHash_CallRuntimeParameters
                as *const hash_CallRuntimeParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_CheckBoundsParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_CheckBoundsParameters { _empty: 0 } as *mut OpHash_CheckBoundsParameters
                as *const hash_CheckBoundsParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_CheckFloat64HoleParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_CheckFloat64HoleParameters { _empty: 0 } as *mut OpHash_CheckFloat64HoleParameters
                as *const hash_CheckFloat64HoleParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_CheckForMinusZeroMode {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_CheckForMinusZeroMode { _empty: 0 } as *mut OpHash_CheckForMinusZeroMode
                as *const hash_CheckForMinusZeroMode))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_CheckHomomorphicParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_CheckHomomorphicParameters { _empty: 0 } as *mut OpHash_CheckHomomorphicParameters
                as *const hash_CheckHomomorphicParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_CheckIfParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_CheckIfParameters { _empty: 0 } as *mut OpHash_CheckIfParameters
                as *const hash_CheckIfParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_CheckMapsParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_CheckMapsParameters { _empty: 0 } as *mut OpHash_CheckMapsParameters
                as *const hash_CheckMapsParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_CheckMinusZeroParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_CheckMinusZeroParameters { _empty: 0 } as *mut OpHash_CheckMinusZeroParameters
                as *const hash_CheckMinusZeroParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_CheckParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_CheckParameters { _empty: 0 } as *mut OpHash_CheckParameters
                as *const hash_CheckParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_CheckTaggedInputParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_CheckTaggedInputParameters { _empty: 0 } as *mut OpHash_CheckTaggedInputParameters
                as *const hash_CheckTaggedInputParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_CloneObjectParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_CloneObjectParameters { _empty: 0 } as *mut OpHash_CloneObjectParameters
                as *const hash_CloneObjectParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_f043 {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_996b { _empty: 0 } as *mut OpHash_996b as *const hash_965a)).call(*Self::parameter(this)),
        )
    }
}

impl Operator1_ConstructParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_ConstructParameters { _empty: 0 } as *mut OpHash_ConstructParameters
                as *const hash_ConstructParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_ContextAccess {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_ContextAccess { _empty: 0 } as *mut OpHash_ContextAccess as *const hash_ContextAccess))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_CreateArrayIteratorParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_CreateArrayIteratorParameters { _empty: 0 } as *mut OpHash_CreateArrayIteratorParameters
                as *const hash_CreateArrayIteratorParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_CreateArrayParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_CreateArrayParameters { _empty: 0 } as *mut OpHash_CreateArrayParameters
                as *const hash_CreateArrayParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_CreateBoundFunctionParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_CreateBoundFunctionParameters { _empty: 0 } as *mut OpHash_CreateBoundFunctionParameters
                as *const hash_CreateBoundFunctionParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_304b {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_11c1 { _empty: 0 } as *mut OpHash_11c1 as *const hash_1700)).call(Self::parameter(this)),
        )
    }
}

impl Operator1_CreateFunctionContextParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_CreateFunctionContextParameters { _empty: 0 } as *mut OpHash_CreateFunctionContextParameters
                as *const hash_CreateFunctionContextParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_CreateGeneratorObjectParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_CreateGeneratorObjectParameters { _empty: 0 } as *mut OpHash_CreateGeneratorObjectParameters
                as *const hash_CreateGeneratorObjectParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_CreateLiteralParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_CreateLiteralParameters { _empty: 0 } as *mut OpHash_CreateLiteralParameters
                as *const hash_CreateLiteralParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_DefineNamedOwnPropertyParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_DefineNamedOwnPropertyParameters { _empty: 0 }
                as *mut OpHash_DefineNamedOwnPropertyParameters
                as *const hash_DefineNamedOwnPropertyParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_DeoptimizeParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_DeoptimizeParameters { _empty: 0 } as *mut OpHash_DeoptimizeParameters
                as *const hash_DeoptimizeParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_ElementAccess {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_ElementAccess { _empty: 0 } as *mut OpHash_ElementAccess as *const hash_ElementAccess))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_ElementsTransition {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_ElementsTransition { _empty: 0 } as *mut OpHash_ElementsTransition
                as *const hash_ElementsTransition))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_5b53 {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_1476 { _empty: 0 } as *mut OpHash_1476 as *const hash_17e8)).call(Self::parameter(this)),
        )
    }
}

impl Operator1_EmbeddedHintParameter {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_EmbeddedHintParameter { _empty: 0 } as *mut OpHash_EmbeddedHintParameter
                as *const hash_EmbeddedHintParameter))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_ExitMachineGraphParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_ExitMachineGraphParameters { _empty: 0 } as *mut OpHash_ExitMachineGraphParameters
                as *const hash_ExitMachineGraphParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_FastApiCallParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_FastApiCallParameters { _empty: 0 } as *mut OpHash_FastApiCallParameters
                as *const hash_FastApiCallParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_FeedbackParameter {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_FeedbackParameter { _empty: 0 } as *mut OpHash_FeedbackParameter
                as *const hash_FeedbackParameter))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_FeedbackSource {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_FeedbackSource { _empty: 0 } as *mut OpHash_FeedbackSource as *const hash_FeedbackSource))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_FieldAccess {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_FieldAccess { _empty: 0 } as *mut OpHash_FieldAccess as *const hash_FieldAccess))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_ForInParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_ForInParameters { _empty: 0 } as *mut OpHash_ForInParameters
                as *const hash_ForInParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_ForOfNextParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_ForOfNextParameters { _empty: 0 } as *mut OpHash_ForOfNextParameters
                as *const hash_ForOfNextParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_FrameStateInfo {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_FrameStateInfo { _empty: 0 } as *mut OpHash_FrameStateInfo as *const hash_FrameStateInfo))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_GetIteratorParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_GetIteratorParameters { _empty: 0 } as *mut OpHash_GetIteratorParameters
                as *const hash_GetIteratorParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_GetTemplateObjectParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_GetTemplateObjectParameters { _empty: 0 } as *mut OpHash_GetTemplateObjectParameters
                as *const hash_GetTemplateObjectParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_GrowFastElementsParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_GrowFastElementsParameters { _empty: 0 } as *mut OpHash_GrowFastElementsParameters
                as *const hash_GrowFastElementsParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_IfValueParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_IfValueParameters { _empty: 0 } as *mut OpHash_IfValueParameters
                as *const hash_IfValueParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_JSWasmCallParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_JSWasmCallParameters { _empty: 0 } as *mut OpHash_JSWasmCallParameters
                as *const hash_JSWasmCallParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_LoadDictionaryFieldParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_LoadDictionaryFieldParameters { _empty: 0 } as *mut OpHash_LoadDictionaryFieldParameters
                as *const hash_LoadDictionaryFieldParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_LoadGlobalParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_LoadGlobalParameters { _empty: 0 } as *mut OpHash_LoadGlobalParameters
                as *const hash_LoadGlobalParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_LoadLaneParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_LoadLaneParameters { _empty: 0 } as *mut OpHash_LoadLaneParameters
                as *const hash_LoadLaneParameters))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_LoadTransformParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_LoadTransformParameters { _empty: 0 } as *mut OpHash_LoadTransformParameters
                as *const hash_LoadTransformParameters))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_LoadTrustedPointerParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_LoadTrustedPointerParameters { _empty: 0 } as *mut OpHash_LoadTrustedPointerParameters
                as *const hash_LoadTrustedPointerParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_NamedAccess {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_NamedAccess { _empty: 0 } as *mut OpHash_NamedAccess as *const hash_NamedAccess))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_NewArgumentsElementsParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_NewArgumentsElementsParameters { _empty: 0 } as *mut OpHash_NewArgumentsElementsParameters
                as *const hash_NewArgumentsElementsParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_NumberOperationHint {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_NumberOperationHint { _empty: 0 } as *mut OpHash_NumberOperationHint
                as *const hash_NumberOperationHint))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_NumberOperationParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_NumberOperationParameters { _empty: 0 } as *mut OpHash_NumberOperationParameters
                as *const hash_NumberOperationParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_ObjectAccess {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_ObjectAccess { _empty: 0 } as *mut OpHash_ObjectAccess as *const hash_ObjectAccess))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_ObjectStateInfo {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_ObjectStateInfo { _empty: 0 } as *mut OpHash_ObjectStateInfo
                as *const hash_ObjectStateInfo))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_ParameterInfo {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_ParameterInfo { _empty: 0 } as *mut OpHash_ParameterInfo as *const hash_ParameterInfo))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_PropertyAccess {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_PropertyAccess { _empty: 0 } as *mut OpHash_PropertyAccess as *const hash_PropertyAccess))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_RegionObservability {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_RegionObservability { _empty: 0 } as *mut OpHash_RegionObservability
                as *const hash_RegionObservability))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_RelocatablePtrConstantInfo {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_RelocatablePtrConstantInfo { _empty: 0 } as *mut OpHash_RelocatablePtrConstantInfo
                as *const hash_RelocatablePtrConstantInfo))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_SLVerifierHintParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_SLVerifierHintParameters { _empty: 0 } as *mut OpHash_SLVerifierHintParameters
                as *const hash_SLVerifierHintParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_ScopeInfoRef {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_ScopeInfoRef { _empty: 0 } as *mut OpHash_ScopeInfoRef as *const hash_ScopeInfoRef))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_SelectParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_SelectParameters { _empty: 0 } as *mut OpHash_SelectParameters
                as *const hash_SelectParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_SetPrototypePropertiesParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_SetPrototypePropertiesParameters { _empty: 0 }
                as *mut OpHash_SetPrototypePropertiesParameters
                as *const hash_SetPrototypePropertiesParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_SharedFunctionInfoRef {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_SharedFunctionInfoRef { _empty: 0 } as *mut OpHash_SharedFunctionInfoRef
                as *const hash_SharedFunctionInfoRef))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_ShiftKind {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_ShiftKind { _empty: 0 } as *mut OpHash_ShiftKind as *const hash_ShiftKind))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_S128ImmediateParameter {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_S128ImmediateParameter { _empty: 0 } as *mut OpHash_S128ImmediateParameter
                as *const hash_S128ImmediateParameter))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_SparseInputMask {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_SparseInputMask { _empty: 0 } as *mut OpHash_SparseInputMask
                as *const hash_SparseInputMask))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_SpeculativeBigIntAsNParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_SpeculativeBigIntAsNParameters { _empty: 0 } as *mut OpHash_SpeculativeBigIntAsNParameters
                as *const hash_SpeculativeBigIntAsNParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_StackCheckKind {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_StackCheckKind { _empty: 0 } as *mut OpHash_StackCheckKind as *const hash_StackCheckKind))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_StackSlotRepresentation {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_StackSlotRepresentation { _empty: 0 } as *mut OpHash_StackSlotRepresentation
                as *const hash_StackSlotRepresentation))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_StoreGlobalParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_StoreGlobalParameters { _empty: 0 } as *mut OpHash_StoreGlobalParameters
                as *const hash_StoreGlobalParameters))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_StoreLaneParameters {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_StoreLaneParameters { _empty: 0 } as *mut OpHash_StoreLaneParameters
                as *const hash_StoreLaneParameters))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_StorePairRepresentation {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_StorePairRepresentation { _empty: 0 } as *mut OpHash_StorePairRepresentation
                as *const hash_StorePairRepresentation))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_StoreRepresentation {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_StoreRepresentation { _empty: 0 } as *mut OpHash_StoreRepresentation
                as *const hash_StoreRepresentation))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_ToObjectMode {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_ToObjectMode { _empty: 0 } as *mut OpHash_ToObjectMode as *const hash_ToObjectMode))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_TrapId {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_TrapId { _empty: 0 } as *mut OpHash_TrapId as *const hash_TrapId))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_TruncateKind {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_TruncateKind { _empty: 0 } as *mut OpHash_TruncateKind as *const hash_TruncateKind))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_Type {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_Type { _empty: 0 } as *mut OpHash_Type as *const base_hash_Type_1e161))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_TypedObjectStateInfo {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_TypedObjectStateInfo { _empty: 0 } as *mut OpHash_TypedObjectStateInfo
                as *const hash_TypedObjectStateInfo))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_TypedStateValueInfo {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_TypedStateValueInfo { _empty: 0 } as *mut OpHash_TypedStateValueInfo
                as *const hash_TypedStateValueInfo))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_UseInfo {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_UseInfo { _empty: 0 } as *mut OpHash_UseInfo as *const hash_UseInfo))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_WasmElementInfo {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_WasmElementInfo { _empty: 0 } as *mut OpHash_WasmElementInfo
                as *const hash_WasmElementInfo))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_WasmFieldInfo {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_WasmFieldInfo { _empty: 0 } as *mut OpHash_WasmFieldInfo as *const hash_WasmFieldInfo))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_WasmTypeCheckConfig {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_WasmTypeCheckConfig { _empty: 0 } as *mut OpHash_WasmTypeCheckConfig
                as *const hash_WasmTypeCheckConfig))
                .call(Self::parameter(this)),
        )
    }
}

impl Operator1_ValueType {
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            (*(&mut OpHash_ValueType { _empty: 0 } as *mut OpHash_ValueType as *const hash_ValueType))
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1_bool {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_bool(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_const_i8_ptr {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_const_CallDescriptor_ptr {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this) as *const rt::c_void,
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_const_ArrayType_ptr {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this) as *const rt::c_void,
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_f64 {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_f64(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_f32 {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_f32(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_i32 {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_isize {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_isize(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_u32 {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_usize {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_AtomicMemoryOrder {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::codegen::atomic_memory_order::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_BranchHint {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_BranchHint(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_ConvertReceiverMode {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ConvertReceiverMode(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_CreateArgumentsType {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CreateArgumentsType(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_ElementsKind {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::objects::elements_kind::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_ExternalArrayType {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this) as i32),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_ExternalReference {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::codegen::external_reference::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_Float64 {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_Float64_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_Handle_FeedbackCell {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_FeedbackCell(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_Handle_HeapObject {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_HeapObject(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_MachineRepresentation {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_MachineRepresentation(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_MachineType {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::codegen::machine_type::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_SilenceNanMode {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_SilenceNanMode(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_ZoneCompactSet_MapRef {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_MapRef(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_4b7a {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_TransitionAndStoreElementParameters(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_6b58 {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_TransitionAndStoreNonNumberElementParameters(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_f154 {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_TransitionAndStoreNumberElementParameters(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_AllocateParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_AllocateParameters(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_AssertNotNullParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_AssertNotNullParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_AssertParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_AssertParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_AtomicLoadParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_AtomicLoadParameters(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_AtomicOpParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_AtomicOpParameters(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_AtomicStoreParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_AtomicStoreParameters(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_BigIntOperationHint {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_BigIntOperationHint(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_BigIntOperationParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_BigIntOperationParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_BranchParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_BranchParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_CallForwardVarargsParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CallForwardVarargsParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_CallParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CallParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_CallRuntimeParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CallRuntimeParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_CheckBoundsParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CheckBoundsParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_CheckFloat64HoleParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CheckFloat64HoleParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_CheckForMinusZeroMode {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CheckForMinusZeroMode(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_CheckHomomorphicParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CheckHomomorphicParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_CheckIfParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CheckIfParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_CheckMapsParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CheckMapsParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_CheckMinusZeroParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CheckMinusZeroParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_CheckParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CheckParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_CheckTaggedInputParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CheckTaggedInputParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_CloneObjectParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CloneObjectParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_f043 {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ConstructForwardVarargsParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_ConstructParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ConstructParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_ContextAccess {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ContextAccess_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_CreateArrayIteratorParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CreateArrayIteratorParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_CreateArrayParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CreateArrayParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_CreateBoundFunctionParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CreateBoundFunctionParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_304b {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CreateCollectionIteratorParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_CreateFunctionContextParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CreateFunctionContextParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_CreateGeneratorObjectParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CreateGeneratorObjectParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_CreateLiteralParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CreateLiteralParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_DefineNamedOwnPropertyParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_DefineNamedOwnPropertyParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_DeoptimizeParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_DeoptimizeParameters(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_ElementAccess {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ElementAccess_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_ElementsTransition {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ElementsTransition(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_5b53 {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ElementsTransitionWithMultipleSources(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_EmbeddedHintParameter {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_EmbeddedHintParameter_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_ExitMachineGraphParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ExitMachineGraphParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_FastApiCallParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_FastApiCallParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_FeedbackParameter {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_FeedbackParameter_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_FeedbackSource {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::feedback_source::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_ForInParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ForInParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_ForOfNextParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ForOfNextParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_FrameStateInfo {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_FrameStateInfo_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_GetIteratorParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_GetIteratorParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_GetTemplateObjectParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_GetTemplateObjectParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_GrowFastElementsParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_GrowFastElementsParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_IfValueParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_IfValueParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_JSWasmCallParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_JSWasmCallParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_LoadDictionaryFieldParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_LoadDictionaryFieldParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_LoadGlobalParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_LoadGlobalParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_LoadLaneParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_LoadLaneParameters(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_LoadTransformParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_LoadTransformParameters(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_LoadTrustedPointerParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_LoadTrustedPointerParameters(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_NamedAccess {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_NamedAccess_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_NewArgumentsElementsParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_NewArgumentsElementsParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_NumberOperationHint {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_NumberOperationHint(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_NumberOperationParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_NumberOperationParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_ObjectAccess {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ObjectAccess_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_ObjectStateInfo {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ObjectStateInfo_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_ParameterInfo {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ParameterInfo_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_PropertyAccess {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_PropertyAccess_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_RegionObservability {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_RegionObservability(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_RelocatablePtrConstantInfo {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_RelocatablePtrConstantInfo_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_SLVerifierHintParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_SLVerifierHintParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_ScopeInfoRef {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::js_operator::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_SelectParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_SelectParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_SetPrototypePropertiesParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_SetPrototypePropertiesParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_SharedFunctionInfoRef {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::heap_refs::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                (*Self::parameter(this)).base.base,
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_ShiftKind {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::machine_operator::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_S128ImmediateParameter {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_16(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_SparseInputMask {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_SparseInputMask_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_SpeculativeBigIntAsNParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_SpeculativeBigIntAsNParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_StackCheckKind {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::globals::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_StackSlotRepresentation {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_StackSlotRepresentation(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_StoreGlobalParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_StoreGlobalParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_StoreLaneParameters {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_StoreLaneParameters(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_StorePairRepresentation {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_StorePairRepresentation(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_StoreRepresentation {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_StoreRepresentation(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_ToObjectMode {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ToObjectMode(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_TrapId {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::common_operator::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_TruncateKind {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_TruncateKind(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_Type {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::turbofan_types::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_TypedObjectStateInfo {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_TypedObjectStateInfo_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_TypedStateValueInfo {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_TypedStateValueInfo_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_UseInfo {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::use_info::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_WasmElementInfo {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_WasmElementInfo_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_WasmFieldInfo {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_WasmFieldInfo_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_WasmTypeCheckConfig {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_WasmTypeCheckConfig_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_ValueType {
    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ValueType(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }
}

impl Operator1_bool {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_const_i8_ptr {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_const_CallDescriptor_ptr {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        ((**(this as *const *const Operator1_const_CallDescriptor_ptr_vtable)).PrintParameter)(this, os, verbose);
    }
}

impl Operator1_const_ArrayType_ptr {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_f64 {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_f32 {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_i32 {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_isize {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_u32 {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_usize {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_AtomicMemoryOrder {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_BranchHint {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_ConvertReceiverMode {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_CreateArgumentsType {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_ElementsKind {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_ExternalArrayType {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_ExternalReference {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_Float64 {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_Handle_FeedbackCell {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_Handle_HeapObject {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_MachineRepresentation {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_MachineType {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_SilenceNanMode {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_ZoneCompactSet_MapRef {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_4b7a {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_6b58 {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_f154 {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_AllocateParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_AssertNotNullParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_AssertParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_AtomicLoadParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_AtomicOpParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_AtomicStoreParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_BigIntOperationHint {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_BigIntOperationParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_BranchParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_CallForwardVarargsParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_CallParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_CallRuntimeParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_CheckBoundsParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_CheckFloat64HoleParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_CheckForMinusZeroMode {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_CheckHomomorphicParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_CheckIfParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_CheckMapsParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_CheckMinusZeroParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_CheckParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_CheckTaggedInputParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_CloneObjectParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_f043 {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_ConstructParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_ContextAccess {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_CreateArrayIteratorParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_CreateArrayParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_CreateBoundFunctionParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_304b {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_CreateFunctionContextParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_CreateGeneratorObjectParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_CreateLiteralParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_DefineNamedOwnPropertyParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_DeoptimizeParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_ElementAccess {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_ElementsTransition {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_5b53 {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_EmbeddedHintParameter {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_ExitMachineGraphParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_FastApiCallParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_FeedbackParameter {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_FeedbackSource {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_FieldAccess {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_ForInParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_ForOfNextParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_FrameStateInfo {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_GetIteratorParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_GetTemplateObjectParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_GrowFastElementsParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_IfValueParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_JSWasmCallParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_LoadDictionaryFieldParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_LoadGlobalParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_LoadLaneParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_LoadTransformParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_LoadTrustedPointerParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_NamedAccess {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_NewArgumentsElementsParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_NumberOperationHint {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_NumberOperationParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_ObjectAccess {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_ObjectStateInfo {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_ParameterInfo {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_PropertyAccess {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_RegionObservability {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_RelocatablePtrConstantInfo {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_SLVerifierHintParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_ScopeInfoRef {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_SelectParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_SetPrototypePropertiesParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_SharedFunctionInfoRef {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_ShiftKind {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_S128ImmediateParameter {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_SparseInputMask {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_SpeculativeBigIntAsNParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_StackCheckKind {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_StackSlotRepresentation {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_StoreGlobalParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_StoreLaneParameters {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_StorePairRepresentation {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_StoreRepresentation {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_ToObjectMode {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_TrapId {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_TruncateKind {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_Type {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_TypedObjectStateInfo {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_TypedStateValueInfo {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_UseInfo {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_WasmElementInfo {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_WasmFieldInfo {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_WasmTypeCheckConfig {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

impl Operator1_ValueType {
    #[inline]
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::PrintParameter(this, os, verbose);
    }
}

// Helper to extract parameters from Operator1<*> operator.
#[inline]
pub unsafe fn OpParameter_bool(op: *const Operator) -> *const bool {
    Operator1_bool::parameter(Operator1_bool::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_const_i8_ptr(op: *const Operator) -> *const *const i8 {
    Operator1_const_i8_ptr::parameter(Operator1_const_i8_ptr::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_const_CallDescriptor_ptr(op: *const Operator) -> *const *const CallDescriptor {
    Operator1_const_CallDescriptor_ptr::parameter(Operator1_const_CallDescriptor_ptr::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_const_ArrayType_ptr(op: *const Operator) -> *const *const ArrayType {
    Operator1_const_ArrayType_ptr::parameter(Operator1_const_ArrayType_ptr::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_f64(op: *const Operator) -> *const f64 { Operator1_f64::parameter(Operator1_f64::Cast(op)) }

#[inline]
pub unsafe fn OpParameter_f32(op: *const Operator) -> *const f32 { Operator1_f32::parameter(Operator1_f32::Cast(op)) }

#[inline]
pub unsafe fn OpParameter_i32(op: *const Operator) -> *const i32 { Operator1_i32::parameter(Operator1_i32::Cast(op)) }

#[inline]
pub unsafe fn OpParameter_isize(op: *const Operator) -> *const isize {
    Operator1_isize::parameter(Operator1_isize::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_u32(op: *const Operator) -> *const u32 { Operator1_u32::parameter(Operator1_u32::Cast(op)) }

#[inline]
pub unsafe fn OpParameter_usize(op: *const Operator) -> *const usize {
    Operator1_usize::parameter(Operator1_usize::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_AtomicMemoryOrder(op: *const Operator) -> *const AtomicMemoryOrder {
    Operator1_AtomicMemoryOrder::parameter(Operator1_AtomicMemoryOrder::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_BranchHint(op: *const Operator) -> *const BranchHint {
    Operator1_BranchHint::parameter(Operator1_BranchHint::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_ConvertReceiverMode(op: *const Operator) -> *const ConvertReceiverMode {
    Operator1_ConvertReceiverMode::parameter(Operator1_ConvertReceiverMode::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_CreateArgumentsType(op: *const Operator) -> *const CreateArgumentsType {
    Operator1_CreateArgumentsType::parameter(Operator1_CreateArgumentsType::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_ElementsKind(op: *const Operator) -> *const ElementsKind {
    Operator1_ElementsKind::parameter(Operator1_ElementsKind::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_ExternalArrayType(op: *const Operator) -> *const ExternalArrayType {
    Operator1_ExternalArrayType::parameter(Operator1_ExternalArrayType::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_ExternalReference(op: *const Operator) -> *const ExternalReference {
    Operator1_ExternalReference::parameter(Operator1_ExternalReference::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_Float64(op: *const Operator) -> *const Float64 {
    Operator1_Float64::parameter(Operator1_Float64::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_Handle_FeedbackCell(op: *const Operator) -> *const Handle_FeedbackCell {
    Operator1_Handle_FeedbackCell::parameter(Operator1_Handle_FeedbackCell::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_Handle_HeapObject(op: *const Operator) -> *const Handle_HeapObject {
    Operator1_Handle_HeapObject::parameter(Operator1_Handle_HeapObject::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_MachineRepresentation(op: *const Operator) -> *const MachineRepresentation {
    Operator1_MachineRepresentation::parameter(Operator1_MachineRepresentation::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_MachineType(op: *const Operator) -> *const MachineType {
    Operator1_MachineType::parameter(Operator1_MachineType::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_SilenceNanMode(op: *const Operator) -> *const SilenceNanMode {
    Operator1_SilenceNanMode::parameter(Operator1_SilenceNanMode::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_ZoneCompactSet_MapRef(op: *const Operator) -> *const ZoneCompactSet_MapRef {
    Operator1_ZoneCompactSet_MapRef::parameter(Operator1_ZoneCompactSet_MapRef::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_99d1(op: *const Operator) -> *const TransitionAndStoreElementParameters {
    Operator1_4b7a::parameter(Operator1_4b7a::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_d89e(op: *const Operator) -> *const TransitionAndStoreNonNumberElementParameters {
    Operator1_6b58::parameter(Operator1_6b58::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_c30a(op: *const Operator) -> *const TransitionAndStoreNumberElementParameters {
    Operator1_f154::parameter(Operator1_f154::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_AllocateParameters(op: *const Operator) -> *const AllocateParameters {
    Operator1_AllocateParameters::parameter(Operator1_AllocateParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_AssertNotNullParameters(op: *const Operator) -> *const AssertNotNullParameters {
    Operator1_AssertNotNullParameters::parameter(Operator1_AssertNotNullParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_AssertParameters(op: *const Operator) -> *const AssertParameters {
    Operator1_AssertParameters::parameter(Operator1_AssertParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_AtomicLoadParameters(op: *const Operator) -> *const AtomicLoadParameters {
    Operator1_AtomicLoadParameters::parameter(Operator1_AtomicLoadParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_AtomicOpParameters(op: *const Operator) -> *const AtomicOpParameters {
    Operator1_AtomicOpParameters::parameter(Operator1_AtomicOpParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_AtomicStoreParameters(op: *const Operator) -> *const AtomicStoreParameters {
    Operator1_AtomicStoreParameters::parameter(Operator1_AtomicStoreParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_BigIntOperationHint(op: *const Operator) -> *const BigIntOperationHint {
    Operator1_BigIntOperationHint::parameter(Operator1_BigIntOperationHint::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_BigIntOperationParameters(op: *const Operator) -> *const BigIntOperationParameters {
    Operator1_BigIntOperationParameters::parameter(Operator1_BigIntOperationParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_BranchParameters(op: *const Operator) -> *const BranchParameters {
    Operator1_BranchParameters::parameter(Operator1_BranchParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_CallForwardVarargsParameters(op: *const Operator) -> *const CallForwardVarargsParameters {
    Operator1_CallForwardVarargsParameters::parameter(Operator1_CallForwardVarargsParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_CallParameters(op: *const Operator) -> *const CallParameters {
    Operator1_CallParameters::parameter(Operator1_CallParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_CallRuntimeParameters(op: *const Operator) -> *const CallRuntimeParameters {
    Operator1_CallRuntimeParameters::parameter(Operator1_CallRuntimeParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_CheckBoundsParameters(op: *const Operator) -> *const CheckBoundsParameters {
    Operator1_CheckBoundsParameters::parameter(Operator1_CheckBoundsParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_CheckFloat64HoleParameters(op: *const Operator) -> *const CheckFloat64HoleParameters {
    Operator1_CheckFloat64HoleParameters::parameter(Operator1_CheckFloat64HoleParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_CheckForMinusZeroMode(op: *const Operator) -> *const CheckForMinusZeroMode {
    Operator1_CheckForMinusZeroMode::parameter(Operator1_CheckForMinusZeroMode::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_CheckHomomorphicParameters(op: *const Operator) -> *const CheckHomomorphicParameters {
    Operator1_CheckHomomorphicParameters::parameter(Operator1_CheckHomomorphicParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_CheckIfParameters(op: *const Operator) -> *const CheckIfParameters {
    Operator1_CheckIfParameters::parameter(Operator1_CheckIfParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_CheckMapsParameters(op: *const Operator) -> *const CheckMapsParameters {
    Operator1_CheckMapsParameters::parameter(Operator1_CheckMapsParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_CheckMinusZeroParameters(op: *const Operator) -> *const CheckMinusZeroParameters {
    Operator1_CheckMinusZeroParameters::parameter(Operator1_CheckMinusZeroParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_CheckParameters(op: *const Operator) -> *const CheckParameters {
    Operator1_CheckParameters::parameter(Operator1_CheckParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_CheckTaggedInputParameters(op: *const Operator) -> *const CheckTaggedInputParameters {
    Operator1_CheckTaggedInputParameters::parameter(Operator1_CheckTaggedInputParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_CloneObjectParameters(op: *const Operator) -> *const CloneObjectParameters {
    Operator1_CloneObjectParameters::parameter(Operator1_CloneObjectParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_e2f6(op: *const Operator) -> *const ConstructForwardVarargsParameters {
    Operator1_f043::parameter(Operator1_f043::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_ConstructParameters(op: *const Operator) -> *const ConstructParameters {
    Operator1_ConstructParameters::parameter(Operator1_ConstructParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_ContextAccess(op: *const Operator) -> *const ContextAccess {
    Operator1_ContextAccess::parameter(Operator1_ContextAccess::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_CreateArrayIteratorParameters(op: *const Operator) -> *const CreateArrayIteratorParameters {
    Operator1_CreateArrayIteratorParameters::parameter(Operator1_CreateArrayIteratorParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_CreateArrayParameters(op: *const Operator) -> *const CreateArrayParameters {
    Operator1_CreateArrayParameters::parameter(Operator1_CreateArrayParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_CreateBoundFunctionParameters(op: *const Operator) -> *const CreateBoundFunctionParameters {
    Operator1_CreateBoundFunctionParameters::parameter(Operator1_CreateBoundFunctionParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_ce44(op: *const Operator) -> *const CreateCollectionIteratorParameters {
    Operator1_304b::parameter(Operator1_304b::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_CreateFunctionContextParameters(
    op: *const Operator,
) -> *const CreateFunctionContextParameters {
    Operator1_CreateFunctionContextParameters::parameter(Operator1_CreateFunctionContextParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_CreateGeneratorObjectParameters(
    op: *const Operator,
) -> *const CreateGeneratorObjectParameters {
    Operator1_CreateGeneratorObjectParameters::parameter(Operator1_CreateGeneratorObjectParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_CreateLiteralParameters(op: *const Operator) -> *const CreateLiteralParameters {
    Operator1_CreateLiteralParameters::parameter(Operator1_CreateLiteralParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_DefineNamedOwnPropertyParameters(
    op: *const Operator,
) -> *const DefineNamedOwnPropertyParameters {
    Operator1_DefineNamedOwnPropertyParameters::parameter(Operator1_DefineNamedOwnPropertyParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_DeoptimizeParameters(op: *const Operator) -> *const DeoptimizeParameters {
    Operator1_DeoptimizeParameters::parameter(Operator1_DeoptimizeParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_ElementAccess(op: *const Operator) -> *const ElementAccess {
    Operator1_ElementAccess::parameter(Operator1_ElementAccess::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_ElementsTransition(op: *const Operator) -> *const ElementsTransition {
    Operator1_ElementsTransition::parameter(Operator1_ElementsTransition::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_cd52(op: *const Operator) -> *const ElementsTransitionWithMultipleSources {
    Operator1_5b53::parameter(Operator1_5b53::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_EmbeddedHintParameter(op: *const Operator) -> *const EmbeddedHintParameter {
    Operator1_EmbeddedHintParameter::parameter(Operator1_EmbeddedHintParameter::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_ExitMachineGraphParameters(op: *const Operator) -> *const ExitMachineGraphParameters {
    Operator1_ExitMachineGraphParameters::parameter(Operator1_ExitMachineGraphParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_FastApiCallParameters(op: *const Operator) -> *const FastApiCallParameters {
    Operator1_FastApiCallParameters::parameter(Operator1_FastApiCallParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_FeedbackParameter(op: *const Operator) -> *const FeedbackParameter {
    Operator1_FeedbackParameter::parameter(Operator1_FeedbackParameter::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_FeedbackSource(op: *const Operator) -> *const FeedbackSource {
    Operator1_FeedbackSource::parameter(Operator1_FeedbackSource::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_FieldAccess(op: *const Operator) -> *const FieldAccess {
    Operator1_FieldAccess::parameter(Operator1_FieldAccess::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_ForInParameters(op: *const Operator) -> *const ForInParameters {
    Operator1_ForInParameters::parameter(Operator1_ForInParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_ForOfNextParameters(op: *const Operator) -> *const ForOfNextParameters {
    Operator1_ForOfNextParameters::parameter(Operator1_ForOfNextParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_FrameStateInfo(op: *const Operator) -> *const FrameStateInfo {
    Operator1_FrameStateInfo::parameter(Operator1_FrameStateInfo::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_GetIteratorParameters(op: *const Operator) -> *const GetIteratorParameters {
    Operator1_GetIteratorParameters::parameter(Operator1_GetIteratorParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_GetTemplateObjectParameters(op: *const Operator) -> *const GetTemplateObjectParameters {
    Operator1_GetTemplateObjectParameters::parameter(Operator1_GetTemplateObjectParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_GrowFastElementsParameters(op: *const Operator) -> *const GrowFastElementsParameters {
    Operator1_GrowFastElementsParameters::parameter(Operator1_GrowFastElementsParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_IfValueParameters(op: *const Operator) -> *const IfValueParameters {
    Operator1_IfValueParameters::parameter(Operator1_IfValueParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_JSWasmCallParameters(op: *const Operator) -> *const JSWasmCallParameters {
    Operator1_JSWasmCallParameters::parameter(Operator1_JSWasmCallParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_LoadDictionaryFieldParameters(op: *const Operator) -> *const LoadDictionaryFieldParameters {
    Operator1_LoadDictionaryFieldParameters::parameter(Operator1_LoadDictionaryFieldParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_LoadGlobalParameters(op: *const Operator) -> *const LoadGlobalParameters {
    Operator1_LoadGlobalParameters::parameter(Operator1_LoadGlobalParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_LoadLaneParameters(op: *const Operator) -> *const LoadLaneParameters {
    Operator1_LoadLaneParameters::parameter(Operator1_LoadLaneParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_LoadTransformParameters(op: *const Operator) -> *const LoadTransformParameters {
    Operator1_LoadTransformParameters::parameter(Operator1_LoadTransformParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_LoadTrustedPointerParameters(op: *const Operator) -> *const LoadTrustedPointerParameters {
    Operator1_LoadTrustedPointerParameters::parameter(Operator1_LoadTrustedPointerParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_NamedAccess(op: *const Operator) -> *const NamedAccess {
    Operator1_NamedAccess::parameter(Operator1_NamedAccess::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_NewArgumentsElementsParameters(op: *const Operator) -> *const NewArgumentsElementsParameters {
    Operator1_NewArgumentsElementsParameters::parameter(Operator1_NewArgumentsElementsParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_NumberOperationHint(op: *const Operator) -> *const NumberOperationHint {
    Operator1_NumberOperationHint::parameter(Operator1_NumberOperationHint::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_NumberOperationParameters(op: *const Operator) -> *const NumberOperationParameters {
    Operator1_NumberOperationParameters::parameter(Operator1_NumberOperationParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_ObjectAccess(op: *const Operator) -> *const ObjectAccess {
    Operator1_ObjectAccess::parameter(Operator1_ObjectAccess::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_ObjectStateInfo(op: *const Operator) -> *const ObjectStateInfo {
    Operator1_ObjectStateInfo::parameter(Operator1_ObjectStateInfo::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_ParameterInfo(op: *const Operator) -> *const ParameterInfo {
    Operator1_ParameterInfo::parameter(Operator1_ParameterInfo::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_PropertyAccess(op: *const Operator) -> *const PropertyAccess {
    Operator1_PropertyAccess::parameter(Operator1_PropertyAccess::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_RegionObservability(op: *const Operator) -> *const RegionObservability {
    Operator1_RegionObservability::parameter(Operator1_RegionObservability::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_RelocatablePtrConstantInfo(op: *const Operator) -> *const RelocatablePtrConstantInfo {
    Operator1_RelocatablePtrConstantInfo::parameter(Operator1_RelocatablePtrConstantInfo::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_SLVerifierHintParameters(op: *const Operator) -> *const SLVerifierHintParameters {
    Operator1_SLVerifierHintParameters::parameter(Operator1_SLVerifierHintParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_ScopeInfoRef(op: *const Operator) -> *const ScopeInfoRef {
    Operator1_ScopeInfoRef::parameter(Operator1_ScopeInfoRef::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_SelectParameters(op: *const Operator) -> *const SelectParameters {
    Operator1_SelectParameters::parameter(Operator1_SelectParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_SetPrototypePropertiesParameters(
    op: *const Operator,
) -> *const SetPrototypePropertiesParameters {
    Operator1_SetPrototypePropertiesParameters::parameter(Operator1_SetPrototypePropertiesParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_SharedFunctionInfoRef(op: *const Operator) -> *const SharedFunctionInfoRef {
    Operator1_SharedFunctionInfoRef::parameter(Operator1_SharedFunctionInfoRef::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_ShiftKind(op: *const Operator) -> *const ShiftKind {
    Operator1_ShiftKind::parameter(Operator1_ShiftKind::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_S128ImmediateParameter(op: *const Operator) -> *const S128ImmediateParameter {
    Operator1_S128ImmediateParameter::parameter(Operator1_S128ImmediateParameter::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_SparseInputMask(op: *const Operator) -> *const SparseInputMask {
    Operator1_SparseInputMask::parameter(Operator1_SparseInputMask::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_SpeculativeBigIntAsNParameters(op: *const Operator) -> *const SpeculativeBigIntAsNParameters {
    Operator1_SpeculativeBigIntAsNParameters::parameter(Operator1_SpeculativeBigIntAsNParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_StackCheckKind(op: *const Operator) -> *const StackCheckKind {
    Operator1_StackCheckKind::parameter(Operator1_StackCheckKind::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_StackSlotRepresentation(op: *const Operator) -> *const StackSlotRepresentation {
    Operator1_StackSlotRepresentation::parameter(Operator1_StackSlotRepresentation::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_StoreGlobalParameters(op: *const Operator) -> *const StoreGlobalParameters {
    Operator1_StoreGlobalParameters::parameter(Operator1_StoreGlobalParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_StoreLaneParameters(op: *const Operator) -> *const StoreLaneParameters {
    Operator1_StoreLaneParameters::parameter(Operator1_StoreLaneParameters::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_StorePairRepresentation(op: *const Operator) -> *const StorePairRepresentation {
    Operator1_StorePairRepresentation::parameter(Operator1_StorePairRepresentation::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_StoreRepresentation(op: *const Operator) -> *const StoreRepresentation {
    Operator1_StoreRepresentation::parameter(Operator1_StoreRepresentation::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_ToObjectMode(op: *const Operator) -> *const ToObjectMode {
    Operator1_ToObjectMode::parameter(Operator1_ToObjectMode::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_TrapId(op: *const Operator) -> *const TrapId {
    Operator1_TrapId::parameter(Operator1_TrapId::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_TruncateKind(op: *const Operator) -> *const TruncateKind {
    Operator1_TruncateKind::parameter(Operator1_TruncateKind::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_Type(op: *const Operator) -> *const Type {
    Operator1_Type::parameter(Operator1_Type::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_TypedObjectStateInfo(op: *const Operator) -> *const TypedObjectStateInfo {
    Operator1_TypedObjectStateInfo::parameter(Operator1_TypedObjectStateInfo::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_TypedStateValueInfo(op: *const Operator) -> *const TypedStateValueInfo {
    Operator1_TypedStateValueInfo::parameter(Operator1_TypedStateValueInfo::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_UseInfo(op: *const Operator) -> *const UseInfo {
    Operator1_UseInfo::parameter(Operator1_UseInfo::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_WasmElementInfo(op: *const Operator) -> *const WasmElementInfo {
    Operator1_WasmElementInfo::parameter(Operator1_WasmElementInfo::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_WasmFieldInfo(op: *const Operator) -> *const WasmFieldInfo {
    Operator1_WasmFieldInfo::parameter(Operator1_WasmFieldInfo::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_WasmTypeCheckConfig(op: *const Operator) -> *const WasmTypeCheckConfig {
    Operator1_WasmTypeCheckConfig::parameter(Operator1_WasmTypeCheckConfig::Cast(op))
}

#[inline]
pub unsafe fn OpParameter_ValueType(op: *const Operator) -> *const ValueType {
    Operator1_ValueType::parameter(Operator1_ValueType::Cast(op))
}

// NOTE: We have to be careful to use the right equal/hash functions below, for
// float/double we always use the ones operating on the bit level, for Handle<>
// we always use the ones operating on the location level.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_Handle_FeedbackCell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_Handle_HeapObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_Handle_FeedbackCell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_Handle_HeapObject {
    pub _empty: u8,
}
