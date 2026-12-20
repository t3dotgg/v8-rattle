// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/operations.h

use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__functional::operations::{
    __Cr_equal_to_7c429, __Cr_equal_to_ba65a, __Cr_less_755af, __Cr_less_8c751, equal_to_JSDispatchHandle,
    equal_to_pair_OpIndex_i32, equal_to_pair_i32_i32, equal_to_pair_i32_i8, equal_to_pair_isize_i8, greater,
    less_string_view,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_op_eq_T_T_441_422bd, __Cr_op_eq_T_T_441_cbc8b, pair, pair_d290};
use crate::lib::__variant::monostate::monostate;
use crate::lib::string::{basic_string, op_cmp_i8_char_traits_i8_allocator_i8_string_ref};
use crate::lib::string_view::{__Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_26d96, basic_string_view};
use crate::lib::tuple::tuple_ValueNode_ptr_i32;
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::strong_alias::{StrongAlias, base_op_eq_T_T_53011};
use crate::src::base::thread_id::ThreadId;
use crate::src::builtins::builtins::{Builtin, op_lt};
use crate::src::codegen::external_reference::{ExternalReference, op_eq};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::instruction::RpoNumber;
use crate::src::compiler::backend::move_optimizer::MoveKey;
use crate::src::compiler::common_operator::{
    AssertParameters, BranchParameters, DeoptimizeParameters, ExitMachineGraphParameters, IfValueParameters,
    LoadTrustedPointerParameters, ObjectStateInfo, ParameterInfo, RelocatablePtrConstantInfo, SLVerifierHintParameters,
    SelectParameters, SparseInputMask, TypedObjectStateInfo, TypedStateValueInfo, op_eq_AssertParameters_ref,
    op_eq_BranchParameters_ref, op_eq_DeoptimizeParameters, op_eq_ExitMachineGraphParameters_ref,
    op_eq_IfValueParameters_ref, op_eq_RelocatablePtrConstantInfo_ref, op_eq_SLVerifierHintParameters_ref,
    op_eq_SelectParameters_ref, op_eq_SparseInputMask_ref, op_eq_TypedStateValueInfo_ref,
};
use crate::src::compiler::escape_analysis::Variable;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::FrameStateInfo;
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef, ScopeInfoRef, SharedFunctionInfoRef};
use crate::src::compiler::js_operator::{
    CallForwardVarargsParameters, CallParameters, CallRuntimeParameters, CloneObjectParameters,
    ConstructForwardVarargsParameters, ConstructParameters, ContextAccess, CreateArrayIteratorParameters,
    CreateArrayParameters, CreateBoundFunctionParameters, CreateCollectionIteratorParameters,
    CreateFunctionContextParameters, CreateGeneratorObjectParameters, CreateLiteralParameters,
    DefineNamedOwnPropertyParameters, EmbeddedHintParameter, FeedbackParameter, ForInParameters, ForOfNextParameters,
    GetIteratorParameters, GetTemplateObjectParameters, JSWasmCallParameters, LoadGlobalParameters, NamedAccess,
    PropertyAccess, SetPrototypePropertiesParameters, StoreGlobalParameters, op_eq_CallRuntimeParameters_ref,
    op_eq_CloneObjectParameters_ref, op_eq_ConstructParameters_ref, op_eq_ContextAccess_ref,
    op_eq_CreateArrayIteratorParameters_ref, op_eq_CreateArrayParameters_ref, op_eq_CreateBoundFunctionParameters_ref,
    op_eq_CreateCollectionIteratorParameters_ref, op_eq_CreateFunctionContextParameters_ref,
    op_eq_CreateGeneratorObjectParameters_ref, op_eq_CreateLiteralParameters_ref,
    op_eq_DefineNamedOwnPropertyParameters_ref, op_eq_EmbeddedHintParameter_ref, op_eq_FeedbackParameter_ref,
    op_eq_ForInParameters_ref, op_eq_ForOfNextParameters_ref, op_eq_GetIteratorParameters_ref,
    op_eq_GetTemplateObjectParameters_ref, op_eq_JSWasmCallParameters_ref, op_eq_LoadGlobalParameters_ref,
    op_eq_NamedAccess_ref, op_eq_PropertyAccess_ref, op_eq_SetPrototypePropertiesParameters_ref,
    op_eq_StoreGlobalParameters_ref,
};
use crate::src::compiler::machine_operator::{
    AtomicLoadParameters, AtomicOpParameters, AtomicStoreParameters, LoadLaneParameters, LoadTransformParameters,
    S128ImmediateParameter, StackSlotRepresentation, StoreLaneParameters, StorePairRepresentation, StoreRepresentation,
    op_eq_16, op_eq_AtomicLoadParameters, op_eq_AtomicStoreParameters, op_eq_LoadLaneParameters,
    op_eq_LoadTransformParameters, op_eq_StackSlotRepresentation, op_eq_StoreLaneParameters, op_eq_StoreRepresentation,
};
use crate::src::compiler::simplified_operator::{
    AllocateParameters, AssertNotNullParameters, BigIntOperationParameters, CheckBoundsParameters,
    CheckFloat64HoleParameters, CheckHomomorphicParameters, CheckIfParameters, CheckMapsParameters,
    CheckMinusZeroParameters, CheckParameters, CheckTaggedInputParameters, ElementAccess, ElementsTransition,
    ElementsTransitionWithMultipleSources, FastApiCallParameters, FieldAccess, GrowFastElementsParameters,
    LoadDictionaryFieldParameters, NewArgumentsElementsParameters, NumberOperationParameters, ObjectAccess,
    SpeculativeBigIntAsNParameters, TransitionAndStoreElementParameters, TransitionAndStoreNonNumberElementParameters,
    TransitionAndStoreNumberElementParameters, WasmElementInfo, WasmFieldInfo, op_eq_AllocateParameters_ref,
    op_eq_AssertNotNullParameters_ref, op_eq_BigIntOperationParameters_ref, op_eq_CheckBoundsParameters_ref,
    op_eq_CheckFloat64HoleParameters_ref, op_eq_CheckHomomorphicParameters_ref, op_eq_CheckIfParameters_ref,
    op_eq_CheckMapsParameters_ref, op_eq_CheckMinusZeroParameters_ref, op_eq_CheckParameters_ref,
    op_eq_CheckTaggedInputParameters_ref, op_eq_ElementAccess_ref, op_eq_ElementsTransitionWithMultipleSources_ref,
    op_eq_ElementsTransition_ref, op_eq_FastApiCallParameters_ref, op_eq_GrowFastElementsParameters_ref,
    op_eq_LoadDictionaryFieldParameters_ref, op_eq_NewArgumentsElementsParameters_ref,
    op_eq_NumberOperationParameters_ref, op_eq_ObjectAccess_ref, op_eq_SpeculativeBigIntAsNParameters_ref,
    op_eq_TransitionAndStoreElementParameters_ref, op_eq_TransitionAndStoreNonNumberElementParameters_ref,
    op_eq_TransitionAndStoreNumberElementParameters_ref, op_eq_WasmElementInfo_ref, op_eq_WasmFieldInfo_ref,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MemoryAddress;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmMemoryAddress;
use crate::src::compiler::use_info::UseInfo;
use crate::src::compiler::wasm_compiler_definitions::WasmTypeCheckConfig;
use crate::src::copies::lib::__utility::pair::{
    op_eq_4aa6, op_eq_OpIndex_i32_OpIndex_i32, op_eq_ade7, op_eq_i32_i8_i32_i8, op_eq_isize_i8_isize_i8, op_eq_u32_cffd,
};
use crate::src::copies::lib::tuple::{op_cmp_ValueNode_ptr_3f89, op_eq_ValueNode_ptr_51f4};
use crate::src::inspector::string_16::String16;
use crate::src::maglev::maglev_ir::PropertyKey;
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Smi, internal_Tagged_c3d49};
use crate::src::roots::roots::RootIndex;
use crate::src::utils::boxed_float::Float64;
use crate::src::wasm::canonical_types::{TypeCanonicalizer_CanonicalGroup, TypeCanonicalizer_CanonicalSingletonGroup};
use crate::src::wasm::module_compiler::{CompilationUnitQueues_BigUnit, CompilationUnitQueues_NonblockingPriorityUnit};
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_engine::NativeModuleCache_Key;
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_stack_wrapper_cache::StackEntryWrapperCacheKey;
use crate::src::zone::zone_compact_set::ZoneCompactSet;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_or_usize {
    pub _empty: u8,
}

impl bit_or_usize {
    #[inline]
    pub unsafe fn call(self, __x: usize, __y: usize) -> usize { __x | __y }
}

impl __Cr_equal_to_7c429<bool> {
    #[inline]
    pub unsafe fn call_bool_ref(self, __x: bool, __y: bool) -> bool { __x == __y }
}

impl __Cr_equal_to_7c429<isize> {
    #[inline]
    pub unsafe fn call_isize_ref(self, __x: isize, __y: isize) -> bool { __x == __y }
}

impl equal_to_pair_i32_i8 {
    #[inline]
    pub unsafe fn call_pair_i32_i8_ref(self, __x: pair<i32, i8>, __y: pair<i32, i8>) -> bool {
        op_eq_i32_i8_i32_i8(__x, __y)
    }
}

impl equal_to_pair_i32_i32 {
    #[inline]
    pub unsafe fn call_pair_i32_i32_ref(self, __x: pair<i32, i32>, __y: pair<i32, i32>) -> bool {
        __Cr_op_eq_T_T_441_422bd(__x, __y)
    }
}

impl equal_to_pair_isize_i8 {
    #[inline]
    pub unsafe fn call_pair_isize_i8_ref(self, __x: pair<isize, i8>, __y: pair<isize, i8>) -> bool {
        op_eq_isize_i8_isize_i8(__x, __y)
    }
}

impl __Cr_equal_to_7c429<pair_d290> {
    #[inline]
    pub unsafe fn call_pair_d290_ref(self, __x: pair_d290, __y: pair_d290) -> bool { op_eq_4aa6(__x, __y) }
}

impl equal_to_pair_OpIndex_i32 {
    #[inline]
    pub unsafe fn call_pair_OpIndex_i32_ref(self, __x: pair<OpIndex, i32>, __y: pair<OpIndex, i32>) -> bool {
        op_eq_OpIndex_i32_OpIndex_i32(__x, __y)
    }
}

impl __Cr_equal_to_7c429<tuple_ValueNode_ptr_i32> {
    #[inline]
    pub unsafe fn call_tuple_ValueNode_ptr_i32_ref(
        self,
        __x: *const tuple_ValueNode_ptr_i32,
        __y: *const tuple_ValueNode_ptr_i32,
    ) -> bool {
        op_eq_ValueNode_ptr_51f4(__x, __y)
    }
}

impl equal_to_JSDispatchHandle {
    #[inline]
    pub unsafe fn call_JSDispatchHandle_ref(
        self,
        __x: StrongAlias<JSDispatchHandleAliasTag, u32>,
        __y: StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) -> bool {
        base_op_eq_T_T_53011::<JSDispatchHandleAliasTag>(__x, __y)
    }
}

impl __Cr_equal_to_7c429<ThreadId> {
    #[inline]
    pub unsafe fn call_ThreadId_ref(self, __x: ThreadId, __y: ThreadId) -> bool { __x.op_eq(__y) }
}

impl __Cr_equal_to_7c429<ExternalReference> {
    #[inline]
    pub unsafe fn call_ExternalReference_ref(self, __x: ExternalReference, __y: ExternalReference) -> bool {
        op_eq(__x, __y)
    }
}

impl __Cr_equal_to_7c429<Float64> {
    #[inline]
    pub unsafe fn call_Float64_ref(self, __x: Float64, __y: Float64) -> bool { __x.op_eq(__y) }
}

impl __Cr_equal_to_7c429<MachineType> {
    #[inline]
    pub unsafe fn call_MachineType_ref(self, __x: MachineType, __y: MachineType) -> bool { __x.op_eq(__y) }
}

impl __Cr_equal_to_7c429<Signature<ValueType>> {
    #[inline]
    pub unsafe fn call_FunctionSig_ref(
        self,
        __x: *const Signature<ValueType>,
        __y: *const Signature<ValueType>,
    ) -> bool {
        Signature::<ValueType>::op_eq(__x, __y)
    }
}

impl __Cr_equal_to_7c429<Tagged_HeapObject> {
    #[inline]
    pub unsafe fn call_Tagged_HeapObject_ref(self, __x: Tagged_HeapObject, __y: Tagged_HeapObject) -> bool {
        __x.base.op_eq::<1>(__y.base)
    }
}

impl __Cr_equal_to_7c429<Tagged_Object> {
    #[inline]
    pub unsafe fn call_Tagged_Object_ref(self, __x: Tagged_Object, __y: Tagged_Object) -> bool {
        __x.base.op_eq::<1>(__y.base)
    }
}

impl __Cr_equal_to_7c429<WasmCodePointer> {
    #[inline]
    pub unsafe fn call_WasmCodePointer_ref(self, __x: WasmCodePointer, __y: WasmCodePointer) -> bool { __x.op_eq(__y) }
}

impl __Cr_equal_to_7c429<ZoneCompactSet<MapRef>> {
    #[inline]
    pub unsafe fn call_ZoneCompactSet_MapRef_ref(
        self,
        __x: ZoneCompactSet<MapRef>,
        __y: ZoneCompactSet<MapRef>,
    ) -> bool {
        crate::src::zone::zone_compact_set::op_eq(__x, __y)
    }
}

impl __Cr_equal_to_7c429<MoveKey> {
    #[inline]
    pub unsafe fn call_MoveKey_ref(self, __x: *const MoveKey, __y: *const MoveKey) -> bool { MoveKey::op_eq(__x, __y) }
}

impl __Cr_equal_to_7c429<TransitionAndStoreElementParameters> {
    #[inline]
    pub unsafe fn call_TransitionAndStoreElementParameters_ref(
        self,
        __x: *const TransitionAndStoreElementParameters,
        __y: *const TransitionAndStoreElementParameters,
    ) -> bool {
        op_eq_TransitionAndStoreElementParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<TransitionAndStoreNonNumberElementParameters> {
    #[inline]
    pub unsafe fn call_TransitionAndStoreNonNumberElementParameters_ref(
        self,
        __x: *const TransitionAndStoreNonNumberElementParameters,
        __y: *const TransitionAndStoreNonNumberElementParameters,
    ) -> bool {
        op_eq_TransitionAndStoreNonNumberElementParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<TransitionAndStoreNumberElementParameters> {
    #[inline]
    pub unsafe fn call_TransitionAndStoreNumberElementParameters_ref(
        self,
        __x: TransitionAndStoreNumberElementParameters,
        __y: TransitionAndStoreNumberElementParameters,
    ) -> bool {
        op_eq_TransitionAndStoreNumberElementParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<AllocateParameters> {
    #[inline]
    pub unsafe fn call_AllocateParameters_ref(
        self,
        __x: *const AllocateParameters,
        __y: *const AllocateParameters,
    ) -> bool {
        op_eq_AllocateParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<AssertNotNullParameters> {
    #[inline]
    pub unsafe fn call_AssertNotNullParameters_ref(
        self,
        __x: *const AssertNotNullParameters,
        __y: *const AssertNotNullParameters,
    ) -> bool {
        op_eq_AssertNotNullParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<AssertParameters> {
    #[inline]
    pub unsafe fn call_AssertParameters_ref(self, __x: *const AssertParameters, __y: *const AssertParameters) -> bool {
        op_eq_AssertParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<AtomicLoadParameters> {
    #[inline]
    pub unsafe fn call_AtomicLoadParameters_ref(self, __x: AtomicLoadParameters, __y: AtomicLoadParameters) -> bool {
        op_eq_AtomicLoadParameters(__x, __y)
    }
}

impl __Cr_equal_to_7c429<AtomicOpParameters> {
    #[inline]
    pub unsafe fn call_AtomicOpParameters_ref(self, __x: AtomicOpParameters, __y: AtomicOpParameters) -> bool {
        crate::src::compiler::machine_operator::op_eq(__x, __y)
    }
}

impl __Cr_equal_to_7c429<AtomicStoreParameters> {
    #[inline]
    pub unsafe fn call_AtomicStoreParameters_ref(self, __x: AtomicStoreParameters, __y: AtomicStoreParameters) -> bool {
        op_eq_AtomicStoreParameters(__x, __y)
    }
}

impl __Cr_equal_to_7c429<BigIntOperationParameters> {
    #[inline]
    pub unsafe fn call_BigIntOperationParameters_ref(
        self,
        __x: *const BigIntOperationParameters,
        __y: *const BigIntOperationParameters,
    ) -> bool {
        op_eq_BigIntOperationParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<BranchParameters> {
    #[inline]
    pub unsafe fn call_BranchParameters_ref(self, __x: *const BranchParameters, __y: *const BranchParameters) -> bool {
        op_eq_BranchParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<CallForwardVarargsParameters> {
    #[inline]
    pub unsafe fn call_CallForwardVarargsParameters_ref(
        self,
        __x: CallForwardVarargsParameters,
        __y: CallForwardVarargsParameters,
    ) -> bool {
        __x.op_eq(__y)
    }
}

impl __Cr_equal_to_7c429<CallParameters> {
    #[inline]
    pub unsafe fn call_CallParameters_ref(self, __x: *const CallParameters, __y: *const CallParameters) -> bool {
        CallParameters::op_eq(__x, __y)
    }
}

impl __Cr_equal_to_7c429<CallRuntimeParameters> {
    #[inline]
    pub unsafe fn call_CallRuntimeParameters_ref(
        self,
        __x: *const CallRuntimeParameters,
        __y: *const CallRuntimeParameters,
    ) -> bool {
        op_eq_CallRuntimeParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<CheckBoundsParameters> {
    #[inline]
    pub unsafe fn call_CheckBoundsParameters_ref(
        self,
        __x: *const CheckBoundsParameters,
        __y: *const CheckBoundsParameters,
    ) -> bool {
        op_eq_CheckBoundsParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<CheckFloat64HoleParameters> {
    #[inline]
    pub unsafe fn call_CheckFloat64HoleParameters_ref(
        self,
        __x: *const CheckFloat64HoleParameters,
        __y: *const CheckFloat64HoleParameters,
    ) -> bool {
        op_eq_CheckFloat64HoleParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<CheckHomomorphicParameters> {
    #[inline]
    pub unsafe fn call_CheckHomomorphicParameters_ref(
        self,
        __x: *const CheckHomomorphicParameters,
        __y: *const CheckHomomorphicParameters,
    ) -> bool {
        op_eq_CheckHomomorphicParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<CheckIfParameters> {
    #[inline]
    pub unsafe fn call_CheckIfParameters_ref(
        self,
        __x: *const CheckIfParameters,
        __y: *const CheckIfParameters,
    ) -> bool {
        op_eq_CheckIfParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<CheckMapsParameters> {
    #[inline]
    pub unsafe fn call_CheckMapsParameters_ref(
        self,
        __x: *const CheckMapsParameters,
        __y: *const CheckMapsParameters,
    ) -> bool {
        op_eq_CheckMapsParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<CheckMinusZeroParameters> {
    #[inline]
    pub unsafe fn call_CheckMinusZeroParameters_ref(
        self,
        __x: *const CheckMinusZeroParameters,
        __y: *const CheckMinusZeroParameters,
    ) -> bool {
        op_eq_CheckMinusZeroParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<CheckParameters> {
    #[inline]
    pub unsafe fn call_CheckParameters_ref(self, __x: *const CheckParameters, __y: *const CheckParameters) -> bool {
        op_eq_CheckParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<CheckTaggedInputParameters> {
    #[inline]
    pub unsafe fn call_CheckTaggedInputParameters_ref(
        self,
        __x: *const CheckTaggedInputParameters,
        __y: *const CheckTaggedInputParameters,
    ) -> bool {
        op_eq_CheckTaggedInputParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<CloneObjectParameters> {
    #[inline]
    pub unsafe fn call_CloneObjectParameters_ref(
        self,
        __x: *const CloneObjectParameters,
        __y: *const CloneObjectParameters,
    ) -> bool {
        op_eq_CloneObjectParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<ConstructForwardVarargsParameters> {
    #[inline]
    pub unsafe fn call_ConstructForwardVarargsParameters_ref(
        self,
        __x: ConstructForwardVarargsParameters,
        __y: ConstructForwardVarargsParameters,
    ) -> bool {
        __x.op_eq(__y)
    }
}

impl __Cr_equal_to_7c429<ConstructParameters> {
    #[inline]
    pub unsafe fn call_ConstructParameters_ref(
        self,
        __x: *const ConstructParameters,
        __y: *const ConstructParameters,
    ) -> bool {
        op_eq_ConstructParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<ContextAccess> {
    #[inline]
    pub unsafe fn call_ContextAccess_ref(self, __x: *const ContextAccess, __y: *const ContextAccess) -> bool {
        op_eq_ContextAccess_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<CreateArrayIteratorParameters> {
    #[inline]
    pub unsafe fn call_CreateArrayIteratorParameters_ref(
        self,
        __x: *const CreateArrayIteratorParameters,
        __y: *const CreateArrayIteratorParameters,
    ) -> bool {
        op_eq_CreateArrayIteratorParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<CreateArrayParameters> {
    #[inline]
    pub unsafe fn call_CreateArrayParameters_ref(
        self,
        __x: *const CreateArrayParameters,
        __y: *const CreateArrayParameters,
    ) -> bool {
        op_eq_CreateArrayParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<CreateBoundFunctionParameters> {
    #[inline]
    pub unsafe fn call_CreateBoundFunctionParameters_ref(
        self,
        __x: *const CreateBoundFunctionParameters,
        __y: *const CreateBoundFunctionParameters,
    ) -> bool {
        op_eq_CreateBoundFunctionParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<CreateCollectionIteratorParameters> {
    #[inline]
    pub unsafe fn call_CreateCollectionIteratorParameters_ref(
        self,
        __x: *const CreateCollectionIteratorParameters,
        __y: *const CreateCollectionIteratorParameters,
    ) -> bool {
        op_eq_CreateCollectionIteratorParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<CreateFunctionContextParameters> {
    #[inline]
    pub unsafe fn call_CreateFunctionContextParameters_ref(
        self,
        __x: *const CreateFunctionContextParameters,
        __y: *const CreateFunctionContextParameters,
    ) -> bool {
        op_eq_CreateFunctionContextParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<CreateGeneratorObjectParameters> {
    #[inline]
    pub unsafe fn call_CreateGeneratorObjectParameters_ref(
        self,
        __x: *const CreateGeneratorObjectParameters,
        __y: *const CreateGeneratorObjectParameters,
    ) -> bool {
        op_eq_CreateGeneratorObjectParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<CreateLiteralParameters> {
    #[inline]
    pub unsafe fn call_CreateLiteralParameters_ref(
        self,
        __x: *const CreateLiteralParameters,
        __y: *const CreateLiteralParameters,
    ) -> bool {
        op_eq_CreateLiteralParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<DefineNamedOwnPropertyParameters> {
    #[inline]
    pub unsafe fn call_DefineNamedOwnPropertyParameters_ref(
        self,
        __x: *const DefineNamedOwnPropertyParameters,
        __y: *const DefineNamedOwnPropertyParameters,
    ) -> bool {
        op_eq_DefineNamedOwnPropertyParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<DeoptimizeParameters> {
    #[inline]
    pub unsafe fn call_DeoptimizeParameters_ref(
        self,
        __x: *const DeoptimizeParameters,
        __y: *const DeoptimizeParameters,
    ) -> bool {
        op_eq_DeoptimizeParameters(*__x, *__y)
    }
}

impl __Cr_equal_to_7c429<ElementAccess> {
    #[inline]
    pub unsafe fn call_ElementAccess_ref(self, __x: *const ElementAccess, __y: *const ElementAccess) -> bool {
        op_eq_ElementAccess_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<ElementsTransition> {
    #[inline]
    pub unsafe fn call_ElementsTransition_ref(
        self,
        __x: *const ElementsTransition,
        __y: *const ElementsTransition,
    ) -> bool {
        op_eq_ElementsTransition_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<ElementsTransitionWithMultipleSources> {
    #[inline]
    pub unsafe fn call_ElementsTransitionWithMultipleSources_ref(
        self,
        __x: *const ElementsTransitionWithMultipleSources,
        __y: *const ElementsTransitionWithMultipleSources,
    ) -> bool {
        op_eq_ElementsTransitionWithMultipleSources_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<EmbeddedHintParameter> {
    #[inline]
    pub unsafe fn call_EmbeddedHintParameter_ref(
        self,
        __x: *const EmbeddedHintParameter,
        __y: *const EmbeddedHintParameter,
    ) -> bool {
        op_eq_EmbeddedHintParameter_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<ExitMachineGraphParameters> {
    #[inline]
    pub unsafe fn call_ExitMachineGraphParameters_ref(
        self,
        __x: *const ExitMachineGraphParameters,
        __y: *const ExitMachineGraphParameters,
    ) -> bool {
        op_eq_ExitMachineGraphParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<FastApiCallParameters> {
    #[inline]
    pub unsafe fn call_FastApiCallParameters_ref(
        self,
        __x: *const FastApiCallParameters,
        __y: *const FastApiCallParameters,
    ) -> bool {
        op_eq_FastApiCallParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<FeedbackParameter> {
    #[inline]
    pub unsafe fn call_FeedbackParameter_ref(
        self,
        __x: *const FeedbackParameter,
        __y: *const FeedbackParameter,
    ) -> bool {
        op_eq_FeedbackParameter_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<FeedbackSource> {
    #[inline]
    pub unsafe fn call_FeedbackSource_ref(self, __x: FeedbackSource, __y: FeedbackSource) -> bool {
        crate::src::compiler::feedback_source::op_eq(__x, __y)
    }
}

impl __Cr_equal_to_7c429<FieldAccess> {
    #[inline]
    pub unsafe fn call_FieldAccess_ref(self, __x: *const FieldAccess, __y: *const FieldAccess) -> bool {
        crate::src::compiler::simplified_operator::op_eq(__x, __y)
    }
}

impl __Cr_equal_to_7c429<ForInParameters> {
    #[inline]
    pub unsafe fn call_ForInParameters_ref(self, __x: *const ForInParameters, __y: *const ForInParameters) -> bool {
        op_eq_ForInParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<ForOfNextParameters> {
    #[inline]
    pub unsafe fn call_ForOfNextParameters_ref(
        self,
        __x: *const ForOfNextParameters,
        __y: *const ForOfNextParameters,
    ) -> bool {
        op_eq_ForOfNextParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<FrameStateInfo> {
    #[inline]
    pub unsafe fn call_FrameStateInfo_ref(self, __x: *const FrameStateInfo, __y: *const FrameStateInfo) -> bool {
        crate::src::compiler::frame_states::op_eq(__x, __y)
    }
}

impl __Cr_equal_to_7c429<GetIteratorParameters> {
    #[inline]
    pub unsafe fn call_GetIteratorParameters_ref(
        self,
        __x: *const GetIteratorParameters,
        __y: *const GetIteratorParameters,
    ) -> bool {
        op_eq_GetIteratorParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<GetTemplateObjectParameters> {
    #[inline]
    pub unsafe fn call_GetTemplateObjectParameters_ref(
        self,
        __x: *const GetTemplateObjectParameters,
        __y: *const GetTemplateObjectParameters,
    ) -> bool {
        op_eq_GetTemplateObjectParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<GrowFastElementsParameters> {
    #[inline]
    pub unsafe fn call_GrowFastElementsParameters_ref(
        self,
        __x: *const GrowFastElementsParameters,
        __y: *const GrowFastElementsParameters,
    ) -> bool {
        op_eq_GrowFastElementsParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<IfValueParameters> {
    #[inline]
    pub unsafe fn call_IfValueParameters_ref(
        self,
        __x: *const IfValueParameters,
        __y: *const IfValueParameters,
    ) -> bool {
        op_eq_IfValueParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<JSWasmCallParameters> {
    #[inline]
    pub unsafe fn call_JSWasmCallParameters_ref(
        self,
        __x: *const JSWasmCallParameters,
        __y: *const JSWasmCallParameters,
    ) -> bool {
        op_eq_JSWasmCallParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<LoadDictionaryFieldParameters> {
    #[inline]
    pub unsafe fn call_LoadDictionaryFieldParameters_ref(
        self,
        __x: *const LoadDictionaryFieldParameters,
        __y: *const LoadDictionaryFieldParameters,
    ) -> bool {
        op_eq_LoadDictionaryFieldParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<LoadGlobalParameters> {
    #[inline]
    pub unsafe fn call_LoadGlobalParameters_ref(
        self,
        __x: *const LoadGlobalParameters,
        __y: *const LoadGlobalParameters,
    ) -> bool {
        op_eq_LoadGlobalParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<LoadLaneParameters> {
    #[inline]
    pub unsafe fn call_LoadLaneParameters_ref(self, __x: LoadLaneParameters, __y: LoadLaneParameters) -> bool {
        op_eq_LoadLaneParameters(__x, __y)
    }
}

impl __Cr_equal_to_7c429<LoadTransformParameters> {
    #[inline]
    pub unsafe fn call_LoadTransformParameters_ref(
        self,
        __x: LoadTransformParameters,
        __y: LoadTransformParameters,
    ) -> bool {
        op_eq_LoadTransformParameters(__x, __y)
    }
}

impl __Cr_equal_to_7c429<LoadTrustedPointerParameters> {
    #[inline]
    pub unsafe fn call_LoadTrustedPointerParameters_ref(
        self,
        __x: LoadTrustedPointerParameters,
        __y: LoadTrustedPointerParameters,
    ) -> bool {
        __x.op_eq(__y)
    }
}

impl __Cr_equal_to_7c429<NamedAccess> {
    #[inline]
    pub unsafe fn call_NamedAccess_ref(self, __x: *const NamedAccess, __y: *const NamedAccess) -> bool {
        op_eq_NamedAccess_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<NewArgumentsElementsParameters> {
    #[inline]
    pub unsafe fn call_NewArgumentsElementsParameters_ref(
        self,
        __x: *const NewArgumentsElementsParameters,
        __y: *const NewArgumentsElementsParameters,
    ) -> bool {
        op_eq_NewArgumentsElementsParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<NumberOperationParameters> {
    #[inline]
    pub unsafe fn call_NumberOperationParameters_ref(
        self,
        __x: *const NumberOperationParameters,
        __y: *const NumberOperationParameters,
    ) -> bool {
        op_eq_NumberOperationParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<ObjectAccess> {
    #[inline]
    pub unsafe fn call_ObjectAccess_ref(self, __x: *const ObjectAccess, __y: *const ObjectAccess) -> bool {
        op_eq_ObjectAccess_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<ObjectStateInfo> {
    #[inline]
    pub unsafe fn call_ObjectStateInfo_ref(self, __x: ObjectStateInfo, __y: ObjectStateInfo) -> bool {
        __Cr_op_eq_T_T_441_cbc8b(__x.base, __y.base)
    }
}

impl __Cr_equal_to_7c429<ParameterInfo> {
    #[inline]
    pub unsafe fn call_ParameterInfo_ref(self, __x: *const ParameterInfo, __y: *const ParameterInfo) -> bool {
        crate::src::compiler::common_operator::op_eq(__x, __y)
    }
}

impl __Cr_equal_to_7c429<PropertyAccess> {
    #[inline]
    pub unsafe fn call_PropertyAccess_ref(self, __x: *const PropertyAccess, __y: *const PropertyAccess) -> bool {
        op_eq_PropertyAccess_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<RelocatablePtrConstantInfo> {
    #[inline]
    pub unsafe fn call_RelocatablePtrConstantInfo_ref(
        self,
        __x: *const RelocatablePtrConstantInfo,
        __y: *const RelocatablePtrConstantInfo,
    ) -> bool {
        op_eq_RelocatablePtrConstantInfo_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<RpoNumber> {
    #[inline]
    pub unsafe fn call_RpoNumber_ref(self, __x: RpoNumber, __y: RpoNumber) -> bool { __x.op_eq(__y) }
}

impl __Cr_equal_to_7c429<SLVerifierHintParameters> {
    #[inline]
    pub unsafe fn call_SLVerifierHintParameters_ref(
        self,
        __x: *const SLVerifierHintParameters,
        __y: *const SLVerifierHintParameters,
    ) -> bool {
        op_eq_SLVerifierHintParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<ScopeInfoRef> {
    #[inline]
    pub unsafe fn call_ScopeInfoRef_ref(self, __x: ScopeInfoRef, __y: ScopeInfoRef) -> bool {
        crate::src::compiler::js_operator::op_eq(__x, __y)
    }
}

impl __Cr_equal_to_7c429<SelectParameters> {
    #[inline]
    pub unsafe fn call_SelectParameters_ref(self, __x: *const SelectParameters, __y: *const SelectParameters) -> bool {
        op_eq_SelectParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<SetPrototypePropertiesParameters> {
    #[inline]
    pub unsafe fn call_SetPrototypePropertiesParameters_ref(
        self,
        __x: *const SetPrototypePropertiesParameters,
        __y: *const SetPrototypePropertiesParameters,
    ) -> bool {
        op_eq_SetPrototypePropertiesParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<SharedFunctionInfoRef> {
    #[inline]
    pub unsafe fn call_SharedFunctionInfoRef_ref(self, __x: SharedFunctionInfoRef, __y: SharedFunctionInfoRef) -> bool {
        crate::src::compiler::heap_refs::op_eq(__x.base.base, __y.base.base)
    }
}

impl __Cr_equal_to_7c429<S128ImmediateParameter> {
    #[inline]
    pub unsafe fn call_S128ImmediateParameter_ref(
        self,
        __x: *const S128ImmediateParameter,
        __y: *const S128ImmediateParameter,
    ) -> bool {
        op_eq_16(__x, __y)
    }
}

impl __Cr_equal_to_7c429<SparseInputMask> {
    #[inline]
    pub unsafe fn call_SparseInputMask_ref(self, __x: *const SparseInputMask, __y: *const SparseInputMask) -> bool {
        op_eq_SparseInputMask_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<SpeculativeBigIntAsNParameters> {
    #[inline]
    pub unsafe fn call_SpeculativeBigIntAsNParameters_ref(
        self,
        __x: *const SpeculativeBigIntAsNParameters,
        __y: *const SpeculativeBigIntAsNParameters,
    ) -> bool {
        op_eq_SpeculativeBigIntAsNParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<StackSlotRepresentation> {
    #[inline]
    pub unsafe fn call_StackSlotRepresentation_ref(
        self,
        __x: StackSlotRepresentation,
        __y: StackSlotRepresentation,
    ) -> bool {
        op_eq_StackSlotRepresentation(__x, __y)
    }
}

impl __Cr_equal_to_7c429<StoreGlobalParameters> {
    #[inline]
    pub unsafe fn call_StoreGlobalParameters_ref(
        self,
        __x: *const StoreGlobalParameters,
        __y: *const StoreGlobalParameters,
    ) -> bool {
        op_eq_StoreGlobalParameters_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<StoreLaneParameters> {
    #[inline]
    pub unsafe fn call_StoreLaneParameters_ref(self, __x: StoreLaneParameters, __y: StoreLaneParameters) -> bool {
        op_eq_StoreLaneParameters(__x, __y)
    }
}

impl __Cr_equal_to_7c429<StorePairRepresentation> {
    #[inline]
    pub unsafe fn call_StorePairRepresentation_ref(
        self,
        __x: *const StorePairRepresentation,
        __y: *const StorePairRepresentation,
    ) -> bool {
        op_eq_ade7(
            __x as *const pair<StoreRepresentation, StoreRepresentation>,
            __y as *const pair<StoreRepresentation, StoreRepresentation>,
        )
    }
}

impl __Cr_equal_to_7c429<StoreRepresentation> {
    #[inline]
    pub unsafe fn call_StoreRepresentation_ref(self, __x: StoreRepresentation, __y: StoreRepresentation) -> bool {
        op_eq_StoreRepresentation(__x, __y)
    }
}

impl __Cr_equal_to_7c429<Type> {
    #[inline]
    pub unsafe fn call_Type_ref(self, __x: Type, __y: Type) -> bool { __x.op_eq(__y) }
}

impl __Cr_equal_to_7c429<TypedObjectStateInfo> {
    #[inline]
    pub unsafe fn call_TypedObjectStateInfo_ref(self, __x: TypedObjectStateInfo, __y: TypedObjectStateInfo) -> bool {
        op_eq_u32_cffd(__x.base, __y.base)
    }
}

impl __Cr_equal_to_7c429<TypedStateValueInfo> {
    #[inline]
    pub unsafe fn call_TypedStateValueInfo_ref(
        self,
        __x: *const TypedStateValueInfo,
        __y: *const TypedStateValueInfo,
    ) -> bool {
        op_eq_TypedStateValueInfo_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<UseInfo> {
    #[inline]
    pub unsafe fn call_UseInfo_ref(self, __x: *const UseInfo, __y: *const UseInfo) -> bool {
        crate::src::compiler::use_info::op_eq(__x, __y)
    }
}

impl __Cr_equal_to_7c429<WasmElementInfo> {
    #[inline]
    pub unsafe fn call_WasmElementInfo_ref(self, __x: *const WasmElementInfo, __y: *const WasmElementInfo) -> bool {
        op_eq_WasmElementInfo_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<WasmFieldInfo> {
    #[inline]
    pub unsafe fn call_WasmFieldInfo_ref(self, __x: *const WasmFieldInfo, __y: *const WasmFieldInfo) -> bool {
        op_eq_WasmFieldInfo_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<WasmTypeCheckConfig> {
    #[inline]
    pub unsafe fn call_WasmTypeCheckConfig_ref(self, __x: WasmTypeCheckConfig, __y: WasmTypeCheckConfig) -> bool {
        crate::src::compiler::wasm_compiler_definitions::op_eq(__x, __y)
    }
}

impl __Cr_equal_to_7c429<BlockIndex> {
    #[inline]
    pub unsafe fn call_BlockIndex_ref(self, __x: BlockIndex, __y: BlockIndex) -> bool { __x.op_eq(__y) }
}

impl __Cr_equal_to_7c429<MemoryAddress> {
    #[inline]
    pub unsafe fn call_MemoryAddress_ref(self, __x: MemoryAddress, __y: MemoryAddress) -> bool { __x.op_eq(__y) }
}

impl __Cr_equal_to_7c429<OpIndex> {
    #[inline]
    pub unsafe fn call_OpIndex_ref(self, __x: OpIndex, __y: OpIndex) -> bool { __x.op_eq(__y) }
}

impl __Cr_equal_to_7c429<WasmMemoryAddress> {
    #[inline]
    pub unsafe fn call_WasmMemoryAddress_ref(self, __x: WasmMemoryAddress, __y: WasmMemoryAddress) -> bool {
        __x.op_eq(__y)
    }
}

impl __Cr_equal_to_7c429<ObjectField> {
    #[inline]
    pub unsafe fn call_ObjectField_ref(self, __x: ObjectField, __y: ObjectField) -> bool { __x.op_eq(__y) }
}

impl __Cr_equal_to_7c429<ImportWrapperCacheKey> {
    #[inline]
    pub unsafe fn call_ImportWrapperCacheKey_ref(
        self,
        __x: *const ImportWrapperCacheKey,
        __y: *const ImportWrapperCacheKey,
    ) -> bool {
        ImportWrapperCacheKey::op_eq(__x, __y)
    }
}

impl __Cr_equal_to_7c429<StackEntryWrapperCacheKey> {
    #[inline]
    pub unsafe fn call_StackEntryWrapperCacheKey_ref(
        self,
        __x: StackEntryWrapperCacheKey,
        __y: StackEntryWrapperCacheKey,
    ) -> bool {
        __x.op_eq(__y)
    }
}

impl __Cr_equal_to_7c429<TypeCanonicalizer_CanonicalGroup> {
    #[inline]
    pub unsafe fn call_CanonicalGroup_ref(
        self,
        __x: *const TypeCanonicalizer_CanonicalGroup,
        __y: *const TypeCanonicalizer_CanonicalGroup,
    ) -> bool {
        TypeCanonicalizer_CanonicalGroup::op_eq(__x, __y)
    }
}

impl __Cr_equal_to_7c429<TypeCanonicalizer_CanonicalSingletonGroup> {
    #[inline]
    pub unsafe fn call_CanonicalSingletonGroup_ref(
        self,
        __x: *const TypeCanonicalizer_CanonicalSingletonGroup,
        __y: *const TypeCanonicalizer_CanonicalSingletonGroup,
    ) -> bool {
        TypeCanonicalizer_CanonicalSingletonGroup::op_eq(__x, __y)
    }
}

impl __Cr_equal_to_7c429<ValueType> {
    #[inline]
    pub unsafe fn call_ValueType_ref(self, __x: ValueType, __y: ValueType) -> bool { __x.op_eq(__y) }
}

impl __Cr_equal_to_7c429<String16> {
    #[inline]
    pub unsafe fn call_String16_ref(self, __x: *const String16, __y: *const String16) -> bool {
        String16::op_eq(__x, __y)
    }
}

impl __Cr_equal_to_ba65a {
    #[inline]
    pub unsafe fn call_monostate_ref_monostate_ref(self, __t: monostate, __u: monostate) -> bool {
        crate::lib::__variant::monostate::op_eq(__t, __u)
    }
}

impl __Cr_less_755af<u16> {
    #[inline]
    pub unsafe fn call_u16_ref(self, __x: u16, __y: u16) -> bool { __x < __y }
}

impl __Cr_less_755af<f64> {
    #[inline]
    pub unsafe fn call_f64_ref(self, __x: f64, __y: f64) -> bool { __x < __y }
}

impl __Cr_less_755af<basic_string<i8>> {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_a9e2f(
        self,
        __x: *const basic_string<i8>,
        __y: *const basic_string<i8>,
    ) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            op_cmp_i8_char_traits_i8_allocator_i8_string_ref(__x, __y),
            _CmpUnspecifiedParam { _empty: 0 },
        )
    }
}

impl less_string_view {
    #[inline]
    pub unsafe fn call_string_view_ref(
        self,
        __x: basic_string_view<i8, char_traits_i8>,
        __y: basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            __Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_26d96(__x, __y),
            _CmpUnspecifiedParam { _empty: 0 },
        )
    }
}

impl __Cr_less_755af<tuple_ValueNode_ptr_i32> {
    #[inline]
    pub unsafe fn call_tuple_ValueNode_ptr_i32_ref(
        self,
        __x: *const tuple_ValueNode_ptr_i32,
        __y: *const tuple_ValueNode_ptr_i32,
    ) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            op_cmp_ValueNode_ptr_3f89(__x, __y),
            _CmpUnspecifiedParam { _empty: 0 },
        )
    }
}

impl __Cr_less_755af<u32> {
    #[inline]
    pub unsafe fn call_u32_ref(self, __x: u32, __y: u32) -> bool { __x < __y }
}

impl __Cr_less_755af<usize> {
    #[inline]
    pub unsafe fn call_usize_ref(self, __x: usize, __y: usize) -> bool { __x < __y }
}

impl __Cr_less_755af<i32> {
    #[inline]
    pub unsafe fn call_Builtin_ref(self, __x: Builtin, __y: Builtin) -> bool { op_lt(__x, __y) }
}

impl __Cr_less_755af<OpIndex> {
    #[inline]
    pub unsafe fn call_OpIndex_ref(self, __x: OpIndex, __y: OpIndex) -> bool { __x.op_lt(__y) }
}

impl __Cr_less_755af<PropertyKey> {
    #[inline]
    pub unsafe fn call_PropertyKey_ref(self, __x: PropertyKey, __y: PropertyKey) -> bool { __x.op_lt(__y) }
}

impl __Cr_less_755af<CompilationUnitQueues_BigUnit> {
    #[inline]
    pub unsafe fn call_BigUnit_ref(
        self,
        __x: CompilationUnitQueues_BigUnit,
        __y: CompilationUnitQueues_BigUnit,
    ) -> bool {
        __x.op_lt(__y)
    }
}

impl __Cr_less_755af<CompilationUnitQueues_NonblockingPriorityUnit> {
    #[inline]
    pub unsafe fn call_NonblockingPriorityUnit_ref(
        self,
        __x: CompilationUnitQueues_NonblockingPriorityUnit,
        __y: CompilationUnitQueues_NonblockingPriorityUnit,
    ) -> bool {
        __x.op_lt(__y)
    }
}

impl __Cr_less_755af<NativeModuleCache_Key> {
    #[inline]
    pub unsafe fn call_Key_ref(self, __x: *const NativeModuleCache_Key, __y: *const NativeModuleCache_Key) -> bool {
        NativeModuleCache_Key::op_lt(__x, __y)
    }
}

impl __Cr_less_755af<String16> {
    #[inline]
    pub unsafe fn call_String16_ref(self, __x: *const String16, __y: *const String16) -> bool {
        String16::op_lt(__x, __y)
    }
}

impl __Cr_less_8c751 {
    #[inline]
    pub unsafe fn call_Builtin_ref_Builtin_ref(self, __t: Builtin, __u: Builtin) -> bool { op_lt(__t, __u) }

    #[inline]
    pub unsafe fn call_RootIndex_ref_RootIndex_ref(self, __t: RootIndex, __u: RootIndex) -> bool {
        crate::src::roots::roots::op_lt(__t, __u)
    }

    #[inline]
    pub unsafe fn call_6e4e(
        self,
        __t: internal_Tagged_c3d49<AccessorPair>,
        __u: internal_Tagged_c3d49<AccessorPair>,
    ) -> bool {
        __t.base.base.op_lt(__u.base.base)
    }

    #[inline]
    pub unsafe fn call_Tagged_Smi_ref_Tagged_Smi_ref(self, __t: Tagged_Smi, __u: Tagged_Smi) -> bool {
        __t.base.op_lt(__u.base)
    }

    #[inline]
    pub unsafe fn call_MoveKey_ref_MoveKey_ref(self, __t: *const MoveKey, __u: *const MoveKey) -> bool {
        MoveKey::op_lt(__t, __u)
    }

    #[inline]
    pub unsafe fn call_d934(self, __t: HeapObjectRef, __u: HeapObjectRef) -> bool {
        crate::src::compiler::heap_refs::op_lt(__t.base, __u.base)
    }

    #[inline]
    pub unsafe fn call_MapRef_ref_MapRef_ref(self, __t: MapRef, __u: MapRef) -> bool {
        crate::src::compiler::heap_refs::op_lt(__t.base.base, __u.base.base)
    }

    #[inline]
    pub unsafe fn call_RpoNumber_ref_RpoNumber_ref(self, __t: RpoNumber, __u: RpoNumber) -> bool { __t.op_lt(__u) }

    #[inline]
    pub unsafe fn call_Variable_ref_Variable_ref(self, __t: Variable, __u: Variable) -> bool { __t.op_lt(__u) }

    #[inline]
    pub unsafe fn call_OpIndex_ref_OpIndex_ref(self, __t: OpIndex, __u: OpIndex) -> bool { __t.op_lt(__u) }

    #[inline]
    pub unsafe fn call_PropertyKey_ref_PropertyKey_ref(self, __t: PropertyKey, __u: PropertyKey) -> bool {
        __t.op_lt(__u)
    }

    #[inline]
    pub unsafe fn __Cr_call_Key_ref_Key_ref_Key_ref_Key_ref_const_374_f9a5d(
        self,
        __t: *const NativeModuleCache_Key,
        __u: *const NativeModuleCache_Key,
    ) -> bool {
        NativeModuleCache_Key::op_lt(__t, __u)
    }

    #[inline]
    pub unsafe fn call_String16_ref_String16_ref(self, __t: *const String16, __u: *const String16) -> bool {
        String16::op_lt(__t, __u)
    }

    #[inline]
    pub unsafe fn call_u32_u32_ref(self, __t: u32, __u: u32) -> bool { __t < __u }
}

impl greater<i32> {
    #[inline]
    pub unsafe fn call_i32_ref(self, __x: i32, __y: i32) -> bool { __x > __y }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct logical_not_usize {
    pub _empty: u8,
}

impl logical_not_usize {
    #[inline]
    pub unsafe fn call(self, __x: usize) -> bool { __x == 0 }
}
