// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-lowering-reducer.h

use crate::instance_types;
use crate::include::v8_internal::kHeapObjectTag;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::tuple::tuple;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::strong_alias::{CanThrow, SharedFlag};
use crate::src::codegen::atomic_memory_order::{AtomicMemoryOrder, atomic_memory_order};
use crate::src::common::globals::{
    BranchHint, allocation_type, branch_hint, kDoubleAligned, kObjectAlignment, kTaggedAligned, kTaggedSize,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{TrapId, trap_id};
use crate::src::compiler::globals::{MemoryAccessKind, kMinusZeroBits, memory_access_kind};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_3260, AssemblerOpInterface_3260_ControlFlowHelper_IfState, AssemblerOpInterface_8e3a,
    AssemblerOpInterface_8e3a_ControlFlowHelper_IfState, Assembler_GraphVisitor_bef9, Assembler_GraphVisitor_c47c,
    ConditionWithHint, Label, LabelBase_0, LabelBase_0_Object, LabelBase_0_Object_Word32_Word32,
    LabelBase_0_Object_Word64_Word32, LabelBase_0_String_, LabelBase_0_WasmFuncRef, LabelBase_0_Word32, Label_Object,
    Label_Object_Word32_Word32, Label_Object_Word64_Word32, Label_String_, Label_WasmFuncRef, Label_Word32,
    LoopLabel_Object_Word32_Word32,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::builtin_WasmRefFunc_Arguments;
use crate::src::compiler::turboshaft::copying_phase::{GraphVisitor_cc5f, GraphVisitor_f667};
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, OptionalOpIndex,
    OptionalV_EagerFrameState, OptionalV_Map, V_Any, V_ByteArray, V_FixedArray, V_HeapNumber, V_HeapObject, V_JSObject,
    V_Map, V_MaybeObject, V_None_, V_Object, V_Smi, V_String_, V_Union_ByteArray_FixedArray,
    V_Union_WasmArray_WasmNull, V_WasmArray, V_WasmCustomMap, V_WasmFuncRef, V_WasmStruct, V_WasmTrustedInstanceData,
    V_Word, V_Word32, V_Word64, V_bf85,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer_a85d;
use crate::src::compiler::turboshaft::operations::{
    ArraySetOp_Kind, AtomicRMWOp_BinOp, BranchOp, LoadOp_Kind, Operation, StructGetOp, StructSetOp_Kind,
    WasmTypeCheckOp, array_set_op_kind, atomic_rmw_op_bin_op, struct_set_op_kind,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, turboshaft_pipeline_kind};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::runtime_call_descriptors::runtime_WasmExternConvertAny_Arguments;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer_6c3f;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{UniformReducerAdapter_3d8e, UniformReducerAdapter_7a08};
use crate::src::compiler::wasm_compiler_definitions::{
    CheckForNull, NullCheckStrategy, WasmTypeCheckConfig, kCharWidthBailoutSentinel, kExactMatchLastSupertype,
    kExactMatchOnly, kWithNullCheck, null_check_strategy,
};
use crate::src::compiler::write_barrier_kind::{WriteBarrierKind, kFullWriteBarrier, kMapWriteBarrier, kNoWriteBarrier};
use crate::src::copies::lib::__optional::comparison::op_eq_9d3a;
use crate::src::copies::lib::__optional::optional::optional_AtomicMemoryOrder;
use crate::src::copies::lib::__utility::pair::{get_0_bool_bool, get_1_bool_bool, pair_bool_bool};
use crate::src::copies::lib::initializer_list::{initializer_list_V_Any, initializer_list_const_OpIndex};
use crate::src::copies::lib::tuple::{
    get_0_bool_1102, get_0_bool_V_Object, get_0_bool_V_Object_4c9a, get_0_bool_V_Object_b542, get_0_bool_V_String_,
    get_0_bool_V_WasmFuncRef, get_0_bool_V_Word32, get_1_bool_V_Object, get_1_bool_V_Object_37e0,
    get_1_bool_V_Object_8bbc, get_1_bool_V_String_, get_1_bool_V_WasmFuncRef, get_1_bool_V_Word32,
    get_2_bool_V_Object_1de4, get_2_bool_V_Object_757f, get_3_bool_V_Object_053e, get_3_bool_V_Object_143f,
    tuple_ConstOrV_Word32_u32, tuple_V_Object, tuple_V_Object_0ee8, tuple_V_Object_7238, tuple_V_String_,
    tuple_V_WasmFuncRef,
};
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::fixed_primitive_array::{FixedUInt32Array, PrimitiveArrayBase_ByteArray_u8};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{
    kConsStringTag, kExternalStringTag, kIsIndirectStringMask, kSeqStringTag, kStringEncodingMask,
    kStringRepresentationMask, kThinStringTag, kUncachedExternalStringMask,
};
use crate::src::objects::map::Map;
use crate::src::objects::smi::Smi;
use crate::src::roots::roots::{RootIndex, RootsTable, root_index};
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;
use crate::src::trap_handler::trap_handler::IsTrapHandlerEnabled;
use crate::src::wasm::struct_types::{ArrayType, StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    GenericKind, IsNullKind, ModuleTypeIndex, ValueType, generic_kind, kBottom, kF16, kF32, kF64, kI16, kI32, kI64,
    kI8, kRef, kRefNull, kS128, kTop, kVoid, kWasmAnyRef, kWasmExnRef, kWasmExternRef, kWasmI32, kWasmRefI31,
    kWasmStringRef,
};
use crate::src::wasm::wasm_constants::{
    kInt31MaxValue, kInt31MinValue, kMaxStructFieldIndexForImplicitNullCheck, kMinimumSupertypeArraySize,
};
use crate::src::wasm::wasm_module::{GetSubtypingDepth, TypeDefinition, WasmGlobal, WasmModule};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCustomMap, WasmCustomMapWrapper, WasmStruct, WasmTrustedInstanceData, WasmTypeInfo,
};
use crate::src::wasm::wasm_subtyping::{IsHeapSubtypeOf, IsSubtypeOf_ValueType_ValueType_WasmModule_ptr};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_8b4a {
    pub base: MachineOptimizationReducer_a85d,
    pub module_: *const WasmModule,
    // Wasm-in-JS inlining runs in the JS pipeline where we cannot use the
    // trap handler. For these cases, `is_wasm()` ensures we use explicit checks.
    pub null_check_strategy_: NullCheckStrategy,
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineOptimizationReducer_a85d::ctor(this as *mut MachineOptimizationReducer_a85d);
        (*this).module_ = PipelineData::wasm_module(Assembler_GraphVisitor_c47c::data(Self::Asm(this)));
        (*this).null_check_strategy_ =
            if IsTrapHandlerEnabled() && PipelineData::is_wasm(Assembler_GraphVisitor_c47c::data(Self::Asm(this))) {
                null_check_strategy::kTrapHandler
            } else {
                null_check_strategy::kExplicit
            };
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MachineOptimizationReducer_a85d::dtor(this as *mut MachineOptimizationReducer_a85d);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_3ac1 {
    pub base: StringEscapeAnalysisReducer_6c3f,
    pub module_: *const WasmModule,
    // Wasm-in-JS inlining runs in the JS pipeline where we cannot use the
    // trap handler. For these cases, `is_wasm()` ensures we use explicit checks.
    pub null_check_strategy_: NullCheckStrategy,
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StringEscapeAnalysisReducer_6c3f::ctor(this as *mut StringEscapeAnalysisReducer_6c3f);
        (*this).module_ = PipelineData::wasm_module(Assembler_GraphVisitor_bef9::data(Self::Asm(this)));
        (*this).null_check_strategy_ =
            if IsTrapHandlerEnabled() && PipelineData::is_wasm(Assembler_GraphVisitor_bef9::data(Self::Asm(this))) {
                null_check_strategy::kTrapHandler
            } else {
                null_check_strategy::kExplicit
            };
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StringEscapeAnalysisReducer_6c3f::dtor(this as *mut StringEscapeAnalysisReducer_6c3f);
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_c47c {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_c47c
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_bef9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_bef9
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceGlobalGet(
        this: *mut Self,
        instance: V_WasmTrustedInstanceData,
        global: *const WasmGlobal,
    ) -> V_Any {
        V_Any::new_OpIndex(Self::LowerGlobalSetOrGet(
            this,
            instance,
            V_Any::new_OpIndex(OpIndex::Invalid()),
            global,
            wasm_lowering_reducer_8b4a_global_mode::kLoad,
        ))
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceGlobalGet(
        this: *mut Self,
        instance: V_WasmTrustedInstanceData,
        global: *const WasmGlobal,
    ) -> V_Any {
        V_Any::new_OpIndex(Self::LowerGlobalSetOrGet(
            this,
            instance,
            V_Any::new_OpIndex(OpIndex::Invalid()),
            global,
            wasm_lowering_reducer_3ac1_global_mode::kLoad,
        ))
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceGlobalSet(
        this: *mut Self,
        instance: V_WasmTrustedInstanceData,
        value: V_Any,
        global: *const WasmGlobal,
    ) -> OpIndex {
        Self::LowerGlobalSetOrGet(this, instance, value, global, wasm_lowering_reducer_8b4a_global_mode::kStore)
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceGlobalSet(
        this: *mut Self,
        instance: V_WasmTrustedInstanceData,
        value: V_Any,
        global: *const WasmGlobal,
    ) -> OpIndex {
        Self::LowerGlobalSetOrGet(this, instance, value, global, wasm_lowering_reducer_3ac1_global_mode::kStore)
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceRootConstant(this: *mut Self, index: RootIndex) -> OpIndex {
        AssemblerOpInterface_8e3a::Load(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            AssemblerOpInterface_8e3a::LoadRootRegister(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ),
            LoadOp_Kind::RawAligned().Immutable(),
            MemoryRepresentation::AnyUncompressedTagged(),
            IsolateData::root_slot_offset(index),
        )
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceRootConstant(this: *mut Self, index: RootIndex) -> OpIndex {
        AssemblerOpInterface_3260::Load(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            AssemblerOpInterface_3260::LoadRootRegister(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            ),
            LoadOp_Kind::RawAligned().Immutable(),
            MemoryRepresentation::AnyUncompressedTagged(),
            IsolateData::root_slot_offset(index),
        )
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceIsRootConstant(this: *mut Self, object: OpIndex, index: RootIndex) -> V_Word32 {
        if RootsTable::IsReadOnly(index) {
            let root = AssemblerOpInterface_8e3a::BitcastWordPtrToTagged_Object(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_8e3a::UintPtrConstant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    crate::static_roots::AddressOf(index) as usize,
                )),
            );
            return AssemblerOpInterface_8e3a::TaggedEqual(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                V_MaybeObject::new_OpIndex(object),
                V_MaybeObject::new_Object(root),
            );
        }
        AssemblerOpInterface_8e3a::TaggedEqual(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            V_MaybeObject::new_OpIndex(object),
            V_MaybeObject::new_HeapObject(AssemblerOpInterface_8e3a::RootConstant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                index,
            )),
        )
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceIsRootConstant(this: *mut Self, object: OpIndex, index: RootIndex) -> V_Word32 {
        if RootsTable::IsReadOnly(index) {
            let root = AssemblerOpInterface_3260::BitcastWordPtrToTagged_Object(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_3260::UintPtrConstant(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    crate::static_roots::AddressOf(index) as usize,
                )),
            );
            return AssemblerOpInterface_3260::TaggedEqual(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_MaybeObject::new_OpIndex(object),
                V_MaybeObject::new_Object(root),
            );
        }
        AssemblerOpInterface_3260::TaggedEqual(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_MaybeObject::new_OpIndex(object),
            V_MaybeObject::new_HeapObject(AssemblerOpInterface_3260::RootConstant(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                index,
            )),
        )
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceNull(this: *mut Self, type_: ValueType) -> OpIndex {
        let index: RootIndex = if type_.base.use_wasm_null() { root_index::kWasmNull } else { root_index::kNullValue };
        Self::ReduceRootConstant(this, index)
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceNull(this: *mut Self, type_: ValueType) -> OpIndex {
        let index: RootIndex = if type_.base.use_wasm_null() { root_index::kWasmNull } else { root_index::kNullValue };
        Self::ReduceRootConstant(this, index)
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceIsNull(this: *mut Self, object: OpIndex, type_: ValueType) -> V_Word32 {
        let index: RootIndex = if type_.base.use_wasm_null() { root_index::kWasmNull } else { root_index::kNullValue };
        Self::ReduceIsRootConstant(this, object, index)
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceIsNull(this: *mut Self, object: OpIndex, type_: ValueType) -> V_Word32 {
        let index: RootIndex = if type_.base.use_wasm_null() { root_index::kWasmNull } else { root_index::kNullValue };
        Self::ReduceIsRootConstant(this, object, index)
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceAssertNotNull(
        this: *mut Self,
        object: V_Object,
        frame_state: OptionalV_EagerFrameState,
        type_: ValueType,
        trap_id: TrapId,
    ) -> V_Object {
        if trap_id == trap_id::kTrapNullDereference {
            if (*v8_flags.p()).wasm_skip_null_checks.to_bool() {
                return object;
            }
            // Use an explicit null check if
            // (1) we cannot use trap handler or
            // (2) the object might be a Smi (anyref, externref, exnref) or
            // (3) null checks for the object's type must check for JS null.
            let use_explicit_check: bool = (*this).null_check_strategy_ == null_check_strategy::kExplicit
                || type_.base.can_be_i31()
                || IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    kWasmExnRef.AsNonNull().base.to_ValueType(),
                    type_.AsNonShared(),
                    (*this).module_,
                )
                || !type_.base.use_wasm_null();
            if !use_explicit_check {
                let mut load_kind = LoadOp_Kind::TrapOnNull();
                if *SharedFlag::to_bool_ref(&type_.base.is_shared()) {
                    load_kind = load_kind.SharedBase();
                }
                if !(*v8_flags.p()).wasm_stringref.to_bool()
                    || !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                        kWasmStringRef.AsNonNull().base.to_ValueType(),
                        type_.AsNonShared(),
                        (*this).module_,
                    )
                {
                    load_kind = load_kind.Immutable();
                }
                AssemblerOpInterface_8e3a::Load(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    object.base,
                    load_kind,
                    MemoryRepresentation::TaggedPointer(),
                    offset_of!(HeapObject, map_) as i32,
                );
                return object;
            }
        }
        AssemblerOpInterface_8e3a::TrapIf_OptionalV_EagerFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::IsNull(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                object,
                type_,
            )),
            frame_state,
            trap_id,
        );
        object
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceAssertNotNull(
        this: *mut Self,
        object: V_Object,
        frame_state: OptionalV_EagerFrameState,
        type_: ValueType,
        trap_id: TrapId,
    ) -> V_Object {
        if trap_id == trap_id::kTrapNullDereference {
            if (*v8_flags.p()).wasm_skip_null_checks.to_bool() {
                return object;
            }
            // Use an explicit null check if
            // (1) we cannot use trap handler or
            // (2) the object might be a Smi (anyref, externref, exnref) or
            // (3) null checks for the object's type must check for JS null.
            let use_explicit_check: bool = (*this).null_check_strategy_ == null_check_strategy::kExplicit
                || type_.base.can_be_i31()
                || IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    kWasmExnRef.AsNonNull().base.to_ValueType(),
                    type_.AsNonShared(),
                    (*this).module_,
                )
                || !type_.base.use_wasm_null();
            if !use_explicit_check {
                let mut load_kind = LoadOp_Kind::TrapOnNull();
                if *SharedFlag::to_bool_ref(&type_.base.is_shared()) {
                    load_kind = load_kind.SharedBase();
                }
                if !(*v8_flags.p()).wasm_stringref.to_bool()
                    || !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                        kWasmStringRef.AsNonNull().base.to_ValueType(),
                        type_.AsNonShared(),
                        (*this).module_,
                    )
                {
                    load_kind = load_kind.Immutable();
                }
                AssemblerOpInterface_3260::Load(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    object.base,
                    load_kind,
                    MemoryRepresentation::TaggedPointer(),
                    offset_of!(HeapObject, map_) as i32,
                );
                return object;
            }
        }
        AssemblerOpInterface_3260::TrapIf_OptionalV_EagerFrameState(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::IsNull(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                object,
                type_,
            )),
            frame_state,
            trap_id,
        );
        object
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceRttCanon(this: *mut Self, rtts: V_FixedArray, type_index: ModuleTypeIndex) -> V_Map {
        let map_offset = (FixedArray::OffsetOfDataStart_FixedArray() as u32)
            .wrapping_add(type_index.base.index.wrapping_mul(kTaggedSize as u32)) as i32;
        V_Map::new_OpIndex(AssemblerOpInterface_8e3a::Load(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            rtts.base,
            LoadOp_Kind::TaggedBase().Immutable(),
            MemoryRepresentation::AnyTagged(),
            map_offset,
        ))
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceRttCanon(this: *mut Self, rtts: V_FixedArray, type_index: ModuleTypeIndex) -> V_Map {
        let map_offset = (FixedArray::OffsetOfDataStart_FixedArray() as u32)
            .wrapping_add(type_index.base.index.wrapping_mul(kTaggedSize as u32)) as i32;
        V_Map::new_OpIndex(AssemblerOpInterface_3260::Load(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            rtts.base,
            LoadOp_Kind::TaggedBase().Immutable(),
            MemoryRepresentation::AnyTagged(),
            map_offset,
        ))
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceWasmTypeCheck(
        this: *mut Self,
        object: V_Object,
        rtt: OptionalV_Map,
        config: WasmTypeCheckConfig,
    ) -> V_Word32 {
        if rtt.base.has_value() {
            Self::ReduceWasmTypeCheckRtt(this, object, rtt, config)
        } else {
            Self::ReduceWasmTypeCheckAbstract(this, object, config)
        }
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceWasmTypeCheck(
        this: *mut Self,
        object: V_Object,
        rtt: OptionalV_Map,
        config: WasmTypeCheckConfig,
    ) -> V_Word32 {
        if rtt.base.has_value() {
            Self::ReduceWasmTypeCheckRtt(this, object, rtt, config)
        } else {
            Self::ReduceWasmTypeCheckAbstract(this, object, config)
        }
    }
}

impl WasmLoweringReducer_8b4a {
    // A type check whose only use is the branch ending its block (br_on_cast,
    // br_on_cast_fail, or an `if` on a ref.test) is lowered directly into that
    // branch, rather than into a Phi of the results of the different checks
    // that the branch then tests: each comparison then ends up in the same block
    // as the branch that uses it, which the InstructionSelector can combine.
    #[inline]
    pub unsafe fn ReduceInputGraphWasmTypeCheck(
        this: *mut Self,
        ig_index: V_Word32,
        check: *const WasmTypeCheckOp,
    ) -> V_Word32 {
        if Self::ShouldLowerIntoBranch(this, ig_index.base, check) {
            return V_Word32::Invalid();
        }
        V_Word32::new_OpIndex(UniformReducerAdapter_7a08::ReduceInputGraphWasmTypeCheck(
            this as *mut UniformReducerAdapter_7a08,
            ig_index.base,
            check,
        ))
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceInputGraphWasmTypeCheck(
        this: *mut Self,
        ig_index: V_Word32,
        check: *const WasmTypeCheckOp,
    ) -> V_Word32 {
        if Self::ShouldLowerIntoBranch(this, ig_index.base, check) {
            return V_Word32::Invalid();
        }
        V_Word32::new_OpIndex(UniformReducerAdapter_3d8e::ReduceInputGraphWasmTypeCheck(
            this as *mut UniformReducerAdapter_3d8e,
            ig_index.base,
            check,
        ))
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceInputGraphBranch(this: *mut Self, ig_index: V_None_, branch: *const BranchOp) -> V_None_ {
        let check = Operation::TryCast_WasmTypeCheckOp(Graph::Get_const(
            Assembler_GraphVisitor_c47c::input_graph(Self::Asm(this)),
            BranchOp::condition(branch).base,
        ));
        if check.is_null() || !Self::ShouldLowerIntoBranch(this, BranchOp::condition(branch).base, check) {
            return V_None_::new_OpIndex(UniformReducerAdapter_7a08::ReduceInputGraphBranch(
                this as *mut UniformReducerAdapter_7a08,
                ig_index.base,
                branch,
            ));
        }
        Self::BranchOnWasmTypeCheckRtt(
            this,
            GraphVisitor_f667::MapToNewGraph_0_Object(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667,
                WasmTypeCheckOp::object(check),
                -1,
            ),
            GraphVisitor_f667::MapToNewGraph_0_Map(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667,
                WasmTypeCheckOp::rtt(check).value(),
                -1,
            ),
            (*check).config,
            GraphVisitor_f667::MapToNewGraph(&raw const (*Self::Asm(this)).base_GraphVisitor_f667, (*branch).if_true),
            GraphVisitor_f667::MapToNewGraph(&raw const (*Self::Asm(this)).base_GraphVisitor_f667, (*branch).if_false),
            (*branch).hint,
        );
        V_None_::Invalid()
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceInputGraphBranch(this: *mut Self, ig_index: V_None_, branch: *const BranchOp) -> V_None_ {
        let check = Operation::TryCast_WasmTypeCheckOp(Graph::Get_const(
            Assembler_GraphVisitor_bef9::input_graph(Self::Asm(this)),
            BranchOp::condition(branch).base,
        ));
        if check.is_null() || !Self::ShouldLowerIntoBranch(this, BranchOp::condition(branch).base, check) {
            return V_None_::new_OpIndex(UniformReducerAdapter_3d8e::ReduceInputGraphBranch(
                this as *mut UniformReducerAdapter_3d8e,
                ig_index.base,
                branch,
            ));
        }
        Self::BranchOnWasmTypeCheckRtt(
            this,
            GraphVisitor_cc5f::MapToNewGraph_0_Object(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f,
                WasmTypeCheckOp::object(check),
                -1,
            ),
            GraphVisitor_cc5f::MapToNewGraph_0_Map(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f,
                WasmTypeCheckOp::rtt(check).value(),
                -1,
            ),
            (*check).config,
            GraphVisitor_cc5f::MapToNewGraph(&raw const (*Self::Asm(this)).base_GraphVisitor_cc5f, (*branch).if_true),
            GraphVisitor_cc5f::MapToNewGraph(&raw const (*Self::Asm(this)).base_GraphVisitor_cc5f, (*branch).if_false),
            (*branch).hint,
        );
        V_None_::Invalid()
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceWasmTypeCast(
        this: *mut Self,
        object: V_Object,
        rtt: OptionalV_Map,
        frame_state: OptionalV_EagerFrameState,
        config: WasmTypeCheckConfig,
    ) -> V_Object {
        if rtt.base.has_value() {
            Self::ReduceWasmTypeCastRtt(this, object, rtt, frame_state, config)
        } else {
            Self::ReduceWasmTypeCastAbstract(this, object, frame_state, config)
        }
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceWasmTypeCast(
        this: *mut Self,
        object: V_Object,
        rtt: OptionalV_Map,
        frame_state: OptionalV_EagerFrameState,
        config: WasmTypeCheckConfig,
    ) -> V_Object {
        if rtt.base.has_value() {
            Self::ReduceWasmTypeCastRtt(this, object, rtt, frame_state, config)
        } else {
            Self::ReduceWasmTypeCastAbstract(this, object, frame_state, config)
        }
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceAnyConvertExtern(
        this: *mut Self,
        object: V_Object,
        is_shared: SharedFlag,
        is_nullable: bool,
    ) -> V_Object {
        rt::local!(end_label, Label_Object);
        Label_Object::ctor_ef07(
            end_label,
            Self::Asm(this),
            LabelBase_0_Object::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _end_label = rt::guard(end_label);
        rt::local!(null_label, Label);
        Label::ctor_dd16(null_label, Self::Asm(this), LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
        let _null_label = rt::guard(null_label);
        rt::local!(smi_label, Label);
        Label::ctor_dd16(smi_label, Self::Asm(this), LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
        let _smi_label = rt::guard(smi_label);
        rt::local!(int_to_smi_label, Label);
        Label::ctor_dd16(int_to_smi_label, Self::Asm(this), LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
        let _int_to_smi_label = rt::guard(int_to_smi_label);
        rt::local!(heap_number_label, Label);
        Label::ctor_dd16(heap_number_label, Self::Asm(this), LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
        let _heap_number_label = rt::guard(heap_number_label);
        rt::local!(custom_map_wrapper_label, Label);
        Label::ctor_dd16(
            custom_map_wrapper_label,
            Self::Asm(this),
            LabelBase_0::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _custom_map_wrapper_label = rt::guard(custom_map_wrapper_label);
        if is_nullable {
            AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                ConditionWithHint::new(
                    AssemblerOpInterface_8e3a::IsNull(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        object,
                        kWasmExternRef.base.to_ValueType(),
                    ),
                    branch_hint::kNone,
                ),
                null_label,
                rt::zeroed!(tuple),
            );
        }
        AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConditionWithHint::new(
                AssemblerOpInterface_8e3a::IsSmi(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    object,
                ),
                branch_hint::kNone,
            ),
            smi_label,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConditionWithHint::new(
                AssemblerOpInterface_8e3a::HasInstanceType(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    object,
                    instance_types::HEAP_NUMBER_TYPE,
                    SharedFlag::base_new_bool_ref_758fd(false),
                ),
                branch_hint::kNone,
            ),
            heap_number_label,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConditionWithHint::new(
                AssemblerOpInterface_8e3a::HasInstanceType(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    object,
                    instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE,
                    SharedFlag::base_new_bool_ref_758fd(false),
                ),
                branch_hint::kNone,
            ),
            custom_map_wrapper_label,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_Label_Object(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            end_label,
            &tuple_V_Object::new_V_Object_ref_0(object),
        );
        if is_nullable {
            let mut parts = AssemblerOpInterface_8e3a::ControlFlowHelper_Bind_Label(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                null_label,
                SourceLocation::CurrentIfDebug(),
            );
            let is_bound_185: *mut bool = get_0_bool_1102(&raw mut parts);
            AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_Label_Object(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                end_label,
                &tuple_V_Object::new_V_HeapObject_0(AssemblerOpInterface_8e3a::Null(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    kWasmAnyRef.base.to_ValueType(),
                )),
            );
        }
        let mut parts_2 = AssemblerOpInterface_8e3a::ControlFlowHelper_Bind_Label(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            smi_label,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_190: *mut bool = get_0_bool_1102(&raw mut parts_2);
        AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_Label_Object(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            end_label,
            &tuple_V_Object::new_V_Object_ref_0(object),
        );
        let mut parts_3 = AssemblerOpInterface_8e3a::ControlFlowHelper_Bind_Label(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            heap_number_label,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_215: *mut bool = get_0_bool_1102(&raw mut parts_3);
        let float_value = AssemblerOpInterface_8e3a::LoadHeapNumberValue(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            V_HeapNumber::Cast_Object(object),
        );
        AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label_Object(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConditionWithHint::new(
                AssemblerOpInterface_8e3a::Float64LessThan(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_Float64(float_value),
                    ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_8e3a::Float64Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        kInt31MinValue as f64,
                    )),
                ),
                branch_hint::kNone,
            ),
            end_label,
            &tuple_V_Object::new_V_Object_ref_0(object),
        );
        AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label_Object(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConditionWithHint::new(
                AssemblerOpInterface_8e3a::Float64LessThan(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_8e3a::Float64Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        kInt31MaxValue as f64,
                    )),
                    ConstOrV_Float64_f64::new_Float64(float_value),
                ),
                branch_hint::kNone,
            ),
            end_label,
            &tuple_V_Object::new_V_Object_ref_0(object),
        );
        // Check if value is -0.
        let mut is_minus_zero = V_Word32::new();
        let float_bits = AssemblerOpInterface_8e3a::BitcastFloat64ToWord64(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConstOrV_Float64_f64::new_Float64(float_value),
        );
        is_minus_zero = AssemblerOpInterface_8e3a::Word64Equal(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConstOrV_Word64_usize::new_Word64(float_bits),
            ConstOrV_Word64_usize::new(kMinusZeroBits as usize),
        );
        AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label_Object(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConditionWithHint::new(is_minus_zero, branch_hint::kNone),
            end_label,
            &tuple_V_Object::new_V_Object_ref_0(object),
        );
        // Check if value is integral.
        let int_value = AssemblerOpInterface_8e3a::TruncateFloat64ToInt32OverflowUndefined(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConstOrV_Float64_f64::new_Float64(float_value),
        );
        AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConditionWithHint::new(
                AssemblerOpInterface_8e3a::Float64Equal(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_Float64(float_value),
                    ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_8e3a::ChangeInt32ToFloat64(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_Word32(int_value),
                    )),
                ),
                branch_hint::kNone,
            ),
            int_to_smi_label,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_Label_Object(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            end_label,
            &tuple_V_Object::new_V_Object_ref_0(object),
        );
        let mut parts_4 = AssemblerOpInterface_8e3a::ControlFlowHelper_Bind_Label(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            int_to_smi_label,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_248: *mut bool = get_0_bool_1102(&raw mut parts_4);
        AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_Label_Object(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            end_label,
            &tuple_V_Object::new_V_Smi_0(AssemblerOpInterface_8e3a::TagSmi(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(int_value),
            )),
        );
        let mut parts_5 = AssemblerOpInterface_8e3a::ControlFlowHelper_Bind_Label(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            custom_map_wrapper_label,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_251: *mut bool = get_0_bool_1102(&raw mut parts_5);
        let custom_map = V_WasmCustomMap::new_OpIndex(AssemblerOpInterface_8e3a::Load(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            object.base,
            LoadOp_Kind::TaggedBase().Immutable(),
            MemoryRepresentation::TaggedPointer(),
            offset_of!(WasmCustomMapWrapper, wrapped_) as i32,
        ));
        AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_Label_Object(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            end_label,
            &tuple_V_Object::new_V_WasmCustomMap_ref_0(custom_map),
        );
        let mut parts_6 = AssemblerOpInterface_8e3a::ControlFlowHelper_Bind_Label_Object(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            end_label,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_277: *mut bool = get_0_bool_V_Object(&raw mut parts_6);
        let result: *mut V_Object = get_1_bool_V_Object(&raw mut parts_6);
        *result
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceAnyConvertExtern(
        this: *mut Self,
        object: V_Object,
        is_shared: SharedFlag,
        is_nullable: bool,
    ) -> V_Object {
        rt::local!(end_label, Label_Object);
        Label_Object::ctor_7c47(
            end_label,
            Self::Asm(this),
            LabelBase_0_Object::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _end_label = rt::guard(end_label);
        rt::local!(null_label, Label);
        Label::ctor_5bb9(null_label, Self::Asm(this), LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
        let _null_label = rt::guard(null_label);
        rt::local!(smi_label, Label);
        Label::ctor_5bb9(smi_label, Self::Asm(this), LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
        let _smi_label = rt::guard(smi_label);
        rt::local!(int_to_smi_label, Label);
        Label::ctor_5bb9(int_to_smi_label, Self::Asm(this), LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
        let _int_to_smi_label = rt::guard(int_to_smi_label);
        rt::local!(heap_number_label, Label);
        Label::ctor_5bb9(heap_number_label, Self::Asm(this), LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
        let _heap_number_label = rt::guard(heap_number_label);
        rt::local!(custom_map_wrapper_label, Label);
        Label::ctor_5bb9(
            custom_map_wrapper_label,
            Self::Asm(this),
            LabelBase_0::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _custom_map_wrapper_label = rt::guard(custom_map_wrapper_label);
        if is_nullable {
            AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(
                    AssemblerOpInterface_3260::IsNull(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        object,
                        kWasmExternRef.base.to_ValueType(),
                    ),
                    branch_hint::kNone,
                ),
                null_label,
                rt::zeroed!(tuple),
            );
        }
        AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_3260::IsSmi(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    object,
                ),
                branch_hint::kNone,
            ),
            smi_label,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_3260::HasInstanceType(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    object,
                    instance_types::HEAP_NUMBER_TYPE,
                    SharedFlag::base_new_bool_ref_758fd(false),
                ),
                branch_hint::kNone,
            ),
            heap_number_label,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_3260::HasInstanceType(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    object,
                    instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE,
                    SharedFlag::base_new_bool_ref_758fd(false),
                ),
                branch_hint::kNone,
            ),
            custom_map_wrapper_label,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_Object(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end_label,
            &tuple_V_Object::new_V_Object_ref_0(object),
        );
        if is_nullable {
            let mut parts = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                null_label,
                SourceLocation::CurrentIfDebug(),
            );
            let is_bound_185: *mut bool = get_0_bool_1102(&raw mut parts);
            AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_Object(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                end_label,
                &tuple_V_Object::new_V_HeapObject_0(AssemblerOpInterface_3260::Null(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    kWasmAnyRef.base.to_ValueType(),
                )),
            );
        }
        let mut parts_2 = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            smi_label,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_190: *mut bool = get_0_bool_1102(&raw mut parts_2);
        AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_Object(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end_label,
            &tuple_V_Object::new_V_Object_ref_0(object),
        );
        let mut parts_3 = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            heap_number_label,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_215: *mut bool = get_0_bool_1102(&raw mut parts_3);
        let float_value = AssemblerOpInterface_3260::LoadHeapNumberValue(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_HeapNumber::Cast_Object(object),
        );
        AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label_Object(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_3260::Float64LessThan(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Float64_f64::new_Float64(float_value),
                    ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_3260::Float64Constant(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        kInt31MinValue as f64,
                    )),
                ),
                branch_hint::kNone,
            ),
            end_label,
            &tuple_V_Object::new_V_Object_ref_0(object),
        );
        AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label_Object(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_3260::Float64LessThan(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_3260::Float64Constant(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        kInt31MaxValue as f64,
                    )),
                    ConstOrV_Float64_f64::new_Float64(float_value),
                ),
                branch_hint::kNone,
            ),
            end_label,
            &tuple_V_Object::new_V_Object_ref_0(object),
        );
        // Check if value is -0.
        let mut is_minus_zero = V_Word32::new();
        let float_bits = AssemblerOpInterface_3260::BitcastFloat64ToWord64(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Float64_f64::new_Float64(float_value),
        );
        is_minus_zero = AssemblerOpInterface_3260::Word64Equal(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word64_usize::new_Word64(float_bits),
            ConstOrV_Word64_usize::new(kMinusZeroBits as usize),
        );
        AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label_Object(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(is_minus_zero, branch_hint::kNone),
            end_label,
            &tuple_V_Object::new_V_Object_ref_0(object),
        );
        // Check if value is integral.
        let int_value = AssemblerOpInterface_3260::TruncateFloat64ToInt32OverflowUndefined(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Float64_f64::new_Float64(float_value),
        );
        AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_3260::Float64Equal(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Float64_f64::new_Float64(float_value),
                    ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_3260::ChangeInt32ToFloat64(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(int_value),
                    )),
                ),
                branch_hint::kNone,
            ),
            int_to_smi_label,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_Object(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end_label,
            &tuple_V_Object::new_V_Object_ref_0(object),
        );
        let mut parts_4 = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            int_to_smi_label,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_248: *mut bool = get_0_bool_1102(&raw mut parts_4);
        AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_Object(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end_label,
            &tuple_V_Object::new_V_Smi_0(AssemblerOpInterface_3260::TagSmi(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(int_value),
            )),
        );
        let mut parts_5 = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            custom_map_wrapper_label,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_251: *mut bool = get_0_bool_1102(&raw mut parts_5);
        let custom_map = V_WasmCustomMap::new_OpIndex(AssemblerOpInterface_3260::Load(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            object.base,
            LoadOp_Kind::TaggedBase().Immutable(),
            MemoryRepresentation::TaggedPointer(),
            offset_of!(WasmCustomMapWrapper, wrapped_) as i32,
        ));
        AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_Object(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end_label,
            &tuple_V_Object::new_V_WasmCustomMap_ref_0(custom_map),
        );
        let mut parts_6 = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label_Object(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end_label,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_277: *mut bool = get_0_bool_V_Object(&raw mut parts_6);
        let result: *mut V_Object = get_1_bool_V_Object(&raw mut parts_6);
        *result
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceExternConvertAny(this: *mut Self, object: V_Object, is_nullable: bool) -> V_Object {
        rt::local!(end, Label_Object);
        Label_Object::ctor_ef07(end, Self::Asm(this), LabelBase_0_Object::kUnknown, SourceLocation::CurrentIfDebug());
        let _end = rt::guard(end);
        if is_nullable {
            {
                let mut state = rt::room!(AssemblerOpInterface_8e3a_ControlFlowHelper_IfState);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface_8e3a::ControlFlowHelper_EndIf(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterface_8e3a::ControlFlowHelper_BindIf(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            ConditionWithHint::new(
                                AssemblerOpInterface_8e3a::IsNull(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_f667
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    object,
                                    kWasmAnyRef.base.to_ValueType(),
                                ),
                                branch_hint::kNone,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_Label_Object(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            end,
                            &tuple_V_Object::new_V_HeapObject_0(AssemblerOpInterface_8e3a::Null(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_f667
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                kWasmExternRef.base.to_ValueType(),
                            )),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterface_8e3a::ControlFlowHelper_FinishIfBlock(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
        }
        AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label_Object(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConditionWithHint::new(
                AssemblerOpInterface_8e3a::IsSmi(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    object,
                ),
                branch_hint::kNone,
            ),
            end,
            &tuple_V_Object::new_V_Object_ref_0(object),
        );
        let maybe_shared = SharedFlag::base_new_bool_ref_758fd((*v8_flags.p()).wasm_shared.to_bool());
        AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIfNot_Label_Object(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConditionWithHint::new(
                AssemblerOpInterface_8e3a::HasInstanceType(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    object,
                    instance_types::WASM_CUSTOM_MAP_TYPE,
                    maybe_shared,
                ),
                branch_hint::kNone,
            ),
            end,
            &tuple_V_Object::new_V_Object_ref_0(object),
        );
        // For WasmCustomMaps, fetch or allocate their JS wrapper.
        let maybe_wrapper = V_Object::new_OpIndex(AssemblerOpInterface_8e3a::Load(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            object.base,
            LoadOp_Kind::TaggedBase(),
            MemoryRepresentation::TaggedPointer(),
            offset_of!(WasmCustomMap, js_wrapper_) as i32,
        ));
        AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIfNot_Label_Object(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConditionWithHint::new(
                AssemblerOpInterface_8e3a::IsNull(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    maybe_wrapper,
                    kWasmExternRef.base.to_ValueType(),
                ),
                branch_hint::kFalse,
            ),
            end,
            &tuple_V_Object::new_V_Object_ref_0(maybe_wrapper),
        );
        let mut wrapper = V_JSObject::new();
        if PipelineData::pipeline_kind(Assembler_GraphVisitor_c47c::data(Self::Asm(this)))
            == turboshaft_pipeline_kind::kWasm
        {
            wrapper = V_JSObject::new_OpIndex(AssemblerOpInterface_8e3a::WasmCallRuntime(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                Assembler_GraphVisitor_c47c::phase_zone(Self::Asm(this)),
                Runtime::kWasmExternConvertAny,
                initializer_list_const_OpIndex {
                    __begin_: &[object.base] as *const [OpIndex; 1] as *const OpIndex,
                    __size_: 1,
                },
                AssemblerOpInterface_8e3a::NoContextConstant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                ),
                CanThrow::new(true),
            ));
        } else {
            wrapper = AssemblerOpInterface_8e3a::CallRuntime_WasmExternConvertAny(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                AssemblerOpInterface_8e3a::NoContextConstant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                ),
                &runtime_WasmExternConvertAny_Arguments { object },
            );
        }
        AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_Label_Object(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            end,
            &tuple_V_Object::new_V_JSObject_ref_0(wrapper),
        );
        let mut parts = AssemblerOpInterface_8e3a::ControlFlowHelper_Bind_Label_Object(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            end,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_314: *mut bool = get_0_bool_V_Object(&raw mut parts);
        let result: *mut V_Object = get_1_bool_V_Object(&raw mut parts);
        *result
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceExternConvertAny(this: *mut Self, object: V_Object, is_nullable: bool) -> V_Object {
        rt::local!(end, Label_Object);
        Label_Object::ctor_7c47(end, Self::Asm(this), LabelBase_0_Object::kUnknown, SourceLocation::CurrentIfDebug());
        let _end = rt::guard(end);
        if is_nullable {
            {
                let mut state = rt::room!(AssemblerOpInterface_3260_ControlFlowHelper_IfState);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface_3260::ControlFlowHelper_EndIf(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterface_3260::ControlFlowHelper_BindIf(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConditionWithHint::new(
                                AssemblerOpInterface_3260::IsNull(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_cc5f
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    object,
                                    kWasmAnyRef.base.to_ValueType(),
                                ),
                                branch_hint::kNone,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_Object(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            end,
                            &tuple_V_Object::new_V_HeapObject_0(AssemblerOpInterface_3260::Null(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                kWasmExternRef.base.to_ValueType(),
                            )),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterface_3260::ControlFlowHelper_FinishIfBlock(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
        }
        AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label_Object(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_3260::IsSmi(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    object,
                ),
                branch_hint::kNone,
            ),
            end,
            &tuple_V_Object::new_V_Object_ref_0(object),
        );
        let maybe_shared = SharedFlag::base_new_bool_ref_758fd((*v8_flags.p()).wasm_shared.to_bool());
        AssemblerOpInterface_3260::ControlFlowHelper_GotoIfNot_Label_Object(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_3260::HasInstanceType(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    object,
                    instance_types::WASM_CUSTOM_MAP_TYPE,
                    maybe_shared,
                ),
                branch_hint::kNone,
            ),
            end,
            &tuple_V_Object::new_V_Object_ref_0(object),
        );
        // For WasmCustomMaps, fetch or allocate their JS wrapper.
        let maybe_wrapper = V_Object::new_OpIndex(AssemblerOpInterface_3260::Load(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            object.base,
            LoadOp_Kind::TaggedBase(),
            MemoryRepresentation::TaggedPointer(),
            offset_of!(WasmCustomMap, js_wrapper_) as i32,
        ));
        AssemblerOpInterface_3260::ControlFlowHelper_GotoIfNot_Label_Object(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_3260::IsNull(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    maybe_wrapper,
                    kWasmExternRef.base.to_ValueType(),
                ),
                branch_hint::kFalse,
            ),
            end,
            &tuple_V_Object::new_V_Object_ref_0(maybe_wrapper),
        );
        let mut wrapper = V_JSObject::new();
        if PipelineData::pipeline_kind(Assembler_GraphVisitor_bef9::data(Self::Asm(this)))
            == turboshaft_pipeline_kind::kWasm
        {
            wrapper = V_JSObject::new_OpIndex(AssemblerOpInterface_3260::WasmCallRuntime(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)),
                Runtime::kWasmExternConvertAny,
                initializer_list_const_OpIndex {
                    __begin_: &[object.base] as *const [OpIndex; 1] as *const OpIndex,
                    __size_: 1,
                },
                AssemblerOpInterface_3260::NoContextConstant(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                ),
                CanThrow::new(true),
            ));
        } else {
            wrapper = AssemblerOpInterface_3260::CallRuntime_WasmExternConvertAny(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                AssemblerOpInterface_3260::NoContextConstant(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                ),
                &runtime_WasmExternConvertAny_Arguments { object },
            );
        }
        AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_Object(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end,
            &tuple_V_Object::new_V_JSObject_ref_0(wrapper),
        );
        let mut parts = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label_Object(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_314: *mut bool = get_0_bool_V_Object(&raw mut parts);
        let result: *mut V_Object = get_1_bool_V_Object(&raw mut parts);
        *result
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceWasmTypeAnnotation(this: *mut Self, value: V_Object, type_: ValueType) -> V_Object {
        // Remove type annotation operations as they are not needed any more.
        value
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceWasmTypeAnnotation(this: *mut Self, value: V_Object, type_: ValueType) -> V_Object {
        // Remove type annotation operations as they are not needed any more.
        value
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceStructGet(
        this: *mut Self,
        object: V_bf85,
        frame_state: OptionalV_EagerFrameState,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        is_signed: bool,
        null_check: CheckForNull,
        memory_order: optional_AtomicMemoryOrder,
    ) -> V_Any {
        let mut parts = Self::null_checks_for_struct_op(this, null_check, field_index);
        let explicit_null_check: *mut bool = get_0_bool_bool(&raw mut parts);
        let implicit_null_check: *mut bool = get_1_bool_bool(&raw mut parts);
        if *explicit_null_check {
            AssemblerOpInterface_8e3a::TrapIf_OptionalV_EagerFrameState(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::IsNull(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    V_Object::new_3e32(object),
                    kWasmAnyRef.base.to_ValueType(),
                )),
                frame_state,
                trap_id::kTrapNullDereference,
            );
        }
        let mut load_kind: LoadOp_Kind =
            if *implicit_null_check { LoadOp_Kind::TrapOnNull() } else { LoadOp_Kind::TaggedBase() };
        if *SharedFlag::to_bool_ref(&StructTypeBase::is_shared(type_ as *const StructTypeBase)) {
            load_kind = load_kind.SharedBase();
        }
        if field_index == StructGetOp::kDescFieldIndex {
            // Can't use {LoadMapField} because that doesn't support specifying
            // {LoadOp::Kind::TrapOnNull}.
            let map = V_Map::new_OpIndex(AssemblerOpInterface_8e3a::Load(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                object.base,
                load_kind.Immutable(),
                MemoryRepresentation::TaggedPointer(),
                offset_of!(HeapObject, map_) as i32,
            ));
            if *SharedFlag::to_bool_ref(&StructTypeBase::is_shared(type_ as *const StructTypeBase)) {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            if (*v8_flags.p()).wasm_merged_descriptors.to_bool() {
                return V_Any::new_Map(map);
            }
            return V_Any::new_OpIndex(AssemblerOpInterface_8e3a::Load(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                map.base,
                LoadOp_Kind::TaggedBase().Immutable(),
                MemoryRepresentation::TaggedPointer(),
                offset_of!(Map, instance_descriptors_) as i32,
            ));
        }
        if !StructTypeBase::mutability(type_ as *const StructTypeBase, field_index as u32) {
            load_kind = load_kind.Immutable();
        }
        if memory_order.base.base.base.base.base.has_value() {
            // TODO(mliedtke): Support acquire release semantics if specified as the
            // memory order.
            load_kind = load_kind.Atomic();
        }
        let repr = Self::RepresentationFor(this, StructType::field(type_, field_index as u32), is_signed);
        V_Any::new_OpIndex(AssemblerOpInterface_8e3a::Load(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            object.base,
            load_kind,
            repr,
            WasmStruct::FieldOffset(type_, field_index),
        ))
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceStructGet(
        this: *mut Self,
        object: V_bf85,
        frame_state: OptionalV_EagerFrameState,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        is_signed: bool,
        null_check: CheckForNull,
        memory_order: optional_AtomicMemoryOrder,
    ) -> V_Any {
        let mut parts = Self::null_checks_for_struct_op(this, null_check, field_index);
        let explicit_null_check: *mut bool = get_0_bool_bool(&raw mut parts);
        let implicit_null_check: *mut bool = get_1_bool_bool(&raw mut parts);
        if *explicit_null_check {
            AssemblerOpInterface_3260::TrapIf_OptionalV_EagerFrameState(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::IsNull(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_Object::new_3e32(object),
                    kWasmAnyRef.base.to_ValueType(),
                )),
                frame_state,
                trap_id::kTrapNullDereference,
            );
        }
        let mut load_kind: LoadOp_Kind =
            if *implicit_null_check { LoadOp_Kind::TrapOnNull() } else { LoadOp_Kind::TaggedBase() };
        if *SharedFlag::to_bool_ref(&StructTypeBase::is_shared(type_ as *const StructTypeBase)) {
            load_kind = load_kind.SharedBase();
        }
        if field_index == StructGetOp::kDescFieldIndex {
            // Can't use {LoadMapField} because that doesn't support specifying
            // {LoadOp::Kind::TrapOnNull}.
            let map = V_Map::new_OpIndex(AssemblerOpInterface_3260::Load(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                object.base,
                load_kind.Immutable(),
                MemoryRepresentation::TaggedPointer(),
                offset_of!(HeapObject, map_) as i32,
            ));
            if *SharedFlag::to_bool_ref(&StructTypeBase::is_shared(type_ as *const StructTypeBase)) {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            if (*v8_flags.p()).wasm_merged_descriptors.to_bool() {
                return V_Any::new_Map(map);
            }
            return V_Any::new_OpIndex(AssemblerOpInterface_3260::Load(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                map.base,
                LoadOp_Kind::TaggedBase().Immutable(),
                MemoryRepresentation::TaggedPointer(),
                offset_of!(Map, instance_descriptors_) as i32,
            ));
        }
        if !StructTypeBase::mutability(type_ as *const StructTypeBase, field_index as u32) {
            load_kind = load_kind.Immutable();
        }
        if memory_order.base.base.base.base.base.has_value() {
            // TODO(mliedtke): Support acquire release semantics if specified as the
            // memory order.
            load_kind = load_kind.Atomic();
        }
        let repr = Self::RepresentationFor(this, StructType::field(type_, field_index as u32), is_signed);
        V_Any::new_OpIndex(AssemblerOpInterface_3260::Load(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            object.base,
            load_kind,
            repr,
            WasmStruct::FieldOffset(type_, field_index),
        ))
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceStructSet(
        this: *mut Self,
        object: V_bf85,
        value: V_Any,
        frame_state: OptionalV_EagerFrameState,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        mut memory_order: optional_AtomicMemoryOrder,
        write_barrier: WriteBarrierKind,
        kind: StructSetOp_Kind,
    ) -> V_None_ {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if op_eq_9d3a(&raw const memory_order, &atomic_memory_order::kAcqRel) {
            memory_order = optional_AtomicMemoryOrder::new_AtomicMemoryOrder_0(atomic_memory_order::kSeqCst);
        }
        let mut parts = Self::null_checks_for_struct_op(this, null_check, field_index);
        let explicit_null_check: *mut bool = get_0_bool_bool(&raw mut parts);
        let implicit_null_check: *mut bool = get_1_bool_bool(&raw mut parts);
        if *explicit_null_check {
            AssemblerOpInterface_8e3a::TrapIf_OptionalV_EagerFrameState(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::IsNull(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    V_Object::new_3e32(object),
                    kWasmAnyRef.base.to_ValueType(),
                )),
                frame_state,
                trap_id::kTrapNullDereference,
            );
        }
        let mut store_kind: LoadOp_Kind =
            if *implicit_null_check { LoadOp_Kind::TrapOnNull() } else { LoadOp_Kind::TaggedBase() };
        if memory_order.base.base.base.base.base.has_value() {
            store_kind = store_kind.Atomic();
        }
        let repr = Self::RepresentationFor(this, StructType::field(type_, field_index as u32), true);
        AssemblerOpInterface_8e3a::Store_optional_AtomicMemoryOrder(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            object.base,
            value.base,
            store_kind,
            repr,
            write_barrier,
            memory_order,
            WasmStruct::FieldOffset(type_, field_index),
            0,
            kind == struct_set_op_kind::kInitialize,
            kTrustedPointerNullTag,
        );
        V_None_::new_OpIndex(OpIndex::Invalid())
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceStructSet(
        this: *mut Self,
        object: V_bf85,
        value: V_Any,
        frame_state: OptionalV_EagerFrameState,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        mut memory_order: optional_AtomicMemoryOrder,
        write_barrier: WriteBarrierKind,
        kind: StructSetOp_Kind,
    ) -> V_None_ {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if op_eq_9d3a(&raw const memory_order, &atomic_memory_order::kAcqRel) {
            memory_order = optional_AtomicMemoryOrder::new_AtomicMemoryOrder_0(atomic_memory_order::kSeqCst);
        }
        let mut parts = Self::null_checks_for_struct_op(this, null_check, field_index);
        let explicit_null_check: *mut bool = get_0_bool_bool(&raw mut parts);
        let implicit_null_check: *mut bool = get_1_bool_bool(&raw mut parts);
        if *explicit_null_check {
            AssemblerOpInterface_3260::TrapIf_OptionalV_EagerFrameState(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::IsNull(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_Object::new_3e32(object),
                    kWasmAnyRef.base.to_ValueType(),
                )),
                frame_state,
                trap_id::kTrapNullDereference,
            );
        }
        let mut store_kind: LoadOp_Kind =
            if *implicit_null_check { LoadOp_Kind::TrapOnNull() } else { LoadOp_Kind::TaggedBase() };
        if memory_order.base.base.base.base.base.has_value() {
            store_kind = store_kind.Atomic();
        }
        let repr = Self::RepresentationFor(this, StructType::field(type_, field_index as u32), true);
        AssemblerOpInterface_3260::Store_optional_AtomicMemoryOrder(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            object.base,
            value.base,
            store_kind,
            repr,
            write_barrier,
            memory_order,
            WasmStruct::FieldOffset(type_, field_index),
            0,
            kind == struct_set_op_kind::kInitialize,
            kTrustedPointerNullTag,
        );
        V_None_::new_OpIndex(OpIndex::Invalid())
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceStructAtomicRMW(
        this: *mut Self,
        object: V_bf85,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOp_BinOp,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        memory_order: AtomicMemoryOrder,
    ) -> V_Word {
        let mut parts = Self::null_checks_for_struct_op(this, null_check, field_index);
        let explicit_null_check: *mut bool = get_0_bool_bool(&raw mut parts);
        let implicit_null_check: *mut bool = get_1_bool_bool(&raw mut parts);
        if *explicit_null_check {
            AssemblerOpInterface_8e3a::TrapIf(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::IsNull(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    V_Object::new_3e32(object),
                    kWasmAnyRef.base.to_ValueType(),
                )),
                trap_id::kTrapNullDereference,
            );
        }
        let repr = Self::RepresentationFor(this, StructType::field(type_, field_index as u32), false);
        let offset = AssemblerOpInterface_8e3a::WordPtrConstant(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            WasmStruct::FieldOffset(type_, field_index).wrapping_sub(kHeapObjectTag) as usize,
        );
        let kind: MemoryAccessKind =
            if *implicit_null_check { memory_access_kind::kTrapping } else { memory_access_kind::kNormal };
        if bin_op == atomic_rmw_op_bin_op::kCompareExchange {
            V_Word::new_OpIndex(AssemblerOpInterface_8e3a::AtomicCompareExchange(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                V_Any::new_8e6e(object),
                offset,
                expected.value(),
                value,
                repr.ToRegisterRepresentation(),
                repr,
                kind,
                RegisterRepresentation::Tagged(),
            ))
        } else {
            V_Word::new_OpIndex(AssemblerOpInterface_8e3a::AtomicRMW(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                V_Any::new_8e6e(object),
                offset,
                value,
                bin_op,
                repr.ToRegisterRepresentation(),
                repr,
                kind,
                RegisterRepresentation::Tagged(),
            ))
        }
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceStructAtomicRMW(
        this: *mut Self,
        object: V_bf85,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOp_BinOp,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        memory_order: AtomicMemoryOrder,
    ) -> V_Word {
        let mut parts = Self::null_checks_for_struct_op(this, null_check, field_index);
        let explicit_null_check: *mut bool = get_0_bool_bool(&raw mut parts);
        let implicit_null_check: *mut bool = get_1_bool_bool(&raw mut parts);
        if *explicit_null_check {
            AssemblerOpInterface_3260::TrapIf(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::IsNull(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_Object::new_3e32(object),
                    kWasmAnyRef.base.to_ValueType(),
                )),
                trap_id::kTrapNullDereference,
            );
        }
        let repr = Self::RepresentationFor(this, StructType::field(type_, field_index as u32), false);
        let offset = AssemblerOpInterface_3260::WordPtrConstant(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            WasmStruct::FieldOffset(type_, field_index).wrapping_sub(kHeapObjectTag) as usize,
        );
        let kind: MemoryAccessKind =
            if *implicit_null_check { memory_access_kind::kTrapping } else { memory_access_kind::kNormal };
        if bin_op == atomic_rmw_op_bin_op::kCompareExchange {
            V_Word::new_OpIndex(AssemblerOpInterface_3260::AtomicCompareExchange(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_Any::new_8e6e(object),
                offset,
                expected.value(),
                value,
                repr.ToRegisterRepresentation(),
                repr,
                kind,
                RegisterRepresentation::Tagged(),
            ))
        } else {
            V_Word::new_OpIndex(AssemblerOpInterface_3260::AtomicRMW(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_Any::new_8e6e(object),
                offset,
                value,
                bin_op,
                repr.ToRegisterRepresentation(),
                repr,
                kind,
                RegisterRepresentation::Tagged(),
            ))
        }
    }
}

impl WasmLoweringReducer_8b4a {
    // Converts the index of an array access for the address computation.
    // The index is less than the array length, which is less than 2^30 (see
    // {WasmArray::MaxLength}): the access passed its bounds check, or the
    // check was removed because it was shown to succeed. So the zero and
    // sign extensions of the index are equal (except with the test-only
    // --wasm-skip-bounds-checks). We use the zero extension, as for memory32
    // accesses: on x64 and arm64, 32-bit operations clear the upper half of
    // registers, so it is usually free. On riscv64, loong64 and mips64, which
    // keep 32-bit values sign-extended, it can cost an instruction.
    #[inline]
    pub unsafe fn ArrayIndexToIntPtr(this: *mut Self, index: V_Word32) -> V_Word64 {
        AssemblerOpInterface_8e3a::ChangeUint32ToUintPtr(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            index,
        )
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ArrayIndexToIntPtr(this: *mut Self, index: V_Word32) -> V_Word64 {
        AssemblerOpInterface_3260::ChangeUint32ToUintPtr(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            index,
        )
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceArrayGet(
        this: *mut Self,
        array: V_Union_WasmArray_WasmNull,
        index: V_Word32,
        array_type: *const ArrayType,
        is_signed: bool,
        memory_order: optional_AtomicMemoryOrder,
        shared_base: SharedFlag,
    ) -> V_Any {
        let is_mutable: bool = (*array_type).base.mutability();
        let mut load_kind = LoadOp_Kind::TaggedBase();
        if !is_mutable {
            load_kind = load_kind.Immutable();
        }
        if memory_order.base.base.base.base.base.has_value() {
            load_kind = load_kind.Atomic();
        }
        if *SharedFlag::to_bool_ref(&raw const shared_base) {
            load_kind = load_kind.SharedBase();
        }
        V_Any::new_OpIndex(
            AssemblerOpInterface_8e3a::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_90297(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                array.base,
                OptionalOpIndex::new_OpIndex(Self::ArrayIndexToIntPtr(this, index).base),
                load_kind,
                Self::RepresentationFor(this, (*array_type).element_type(), is_signed),
                WasmArray::HeaderSize((*array_type).base.is_shared()),
                (*array_type).element_type().base.value_kind_size_log2(),
            ),
        )
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceArrayGet(
        this: *mut Self,
        array: V_Union_WasmArray_WasmNull,
        index: V_Word32,
        array_type: *const ArrayType,
        is_signed: bool,
        memory_order: optional_AtomicMemoryOrder,
        shared_base: SharedFlag,
    ) -> V_Any {
        let is_mutable: bool = (*array_type).base.mutability();
        let mut load_kind = LoadOp_Kind::TaggedBase();
        if !is_mutable {
            load_kind = load_kind.Immutable();
        }
        if memory_order.base.base.base.base.base.has_value() {
            load_kind = load_kind.Atomic();
        }
        if *SharedFlag::to_bool_ref(&raw const shared_base) {
            load_kind = load_kind.SharedBase();
        }
        V_Any::new_OpIndex(
            AssemblerOpInterface_3260::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_b2e17(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                array.base,
                OptionalOpIndex::new_OpIndex(Self::ArrayIndexToIntPtr(this, index).base),
                load_kind,
                Self::RepresentationFor(this, (*array_type).element_type(), is_signed),
                WasmArray::HeaderSize((*array_type).base.is_shared()),
                (*array_type).element_type().base.value_kind_size_log2(),
            ),
        )
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceArraySet(
        this: *mut Self,
        array: V_Union_WasmArray_WasmNull,
        index: V_Word32,
        value: V_Any,
        element_type: ValueType,
        is_shared: SharedFlag,
        mut memory_order: optional_AtomicMemoryOrder,
        write_barrier: WriteBarrierKind,
        kind: ArraySetOp_Kind,
    ) -> V_None_ {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if op_eq_9d3a(&raw const memory_order, &atomic_memory_order::kAcqRel) {
            memory_order = optional_AtomicMemoryOrder::new_AtomicMemoryOrder_0(atomic_memory_order::kSeqCst);
        }
        let mut store_kind = LoadOp_Kind::TaggedBase();
        if memory_order.base.base.base.base.base.has_value() {
            store_kind = store_kind.Atomic();
        }
        AssemblerOpInterface_8e3a::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_43448(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            array.base,
            OptionalOpIndex::new_OpIndex(Self::ArrayIndexToIntPtr(this, index).base),
            value.base,
            store_kind,
            Self::RepresentationFor(this, element_type, true),
            write_barrier,
            memory_order,
            WasmArray::HeaderSize(is_shared),
            element_type.base.value_kind_size_log2(),
            kind == array_set_op_kind::kInitialize,
            kTrustedPointerNullTag,
        );
        V_None_::new()
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceArraySet(
        this: *mut Self,
        array: V_Union_WasmArray_WasmNull,
        index: V_Word32,
        value: V_Any,
        element_type: ValueType,
        is_shared: SharedFlag,
        mut memory_order: optional_AtomicMemoryOrder,
        write_barrier: WriteBarrierKind,
        kind: ArraySetOp_Kind,
    ) -> V_None_ {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if op_eq_9d3a(&raw const memory_order, &atomic_memory_order::kAcqRel) {
            memory_order = optional_AtomicMemoryOrder::new_AtomicMemoryOrder_0(atomic_memory_order::kSeqCst);
        }
        let mut store_kind = LoadOp_Kind::TaggedBase();
        if memory_order.base.base.base.base.base.has_value() {
            store_kind = store_kind.Atomic();
        }
        AssemblerOpInterface_3260::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_327c4(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            array.base,
            OptionalOpIndex::new_OpIndex(Self::ArrayIndexToIntPtr(this, index).base),
            value.base,
            store_kind,
            Self::RepresentationFor(this, element_type, true),
            write_barrier,
            memory_order,
            WasmArray::HeaderSize(is_shared),
            element_type.base.value_kind_size_log2(),
            kind == array_set_op_kind::kInitialize,
            kTrustedPointerNullTag,
        );
        V_None_::new()
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceArrayAtomicRMW(
        this: *mut Self,
        array: V_Union_WasmArray_WasmNull,
        index: V_Word32,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOp_BinOp,
        element_type: ValueType,
        is_shared: SharedFlag,
        memory_order: AtomicMemoryOrder,
    ) -> OpIndex {
        let repr = Self::RepresentationFor(this, element_type, false);
        let index_scaled = AssemblerOpInterface_8e3a::WordPtrShiftLeft(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConstOrV_Word64_usize::new_Word64(Self::ArrayIndexToIntPtr(this, index)),
            ConstOrV_Word32_u32::new(element_type.base.value_kind_size_log2() as u32),
        );
        let offset = AssemblerOpInterface_8e3a::WordPtrAdd(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConstOrV_Word64_usize::new_Word64(index_scaled),
            ConstOrV_Word64_usize::new(WasmArray::HeaderSize(is_shared).wrapping_sub(kHeapObjectTag) as usize),
        );
        if bin_op == atomic_rmw_op_bin_op::kCompareExchange {
            AssemblerOpInterface_8e3a::AtomicCompareExchange(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                V_Any::new_Union_WasmArray_WasmNull(array),
                offset,
                expected.value(),
                value,
                repr.ToRegisterRepresentation(),
                repr,
                memory_access_kind::kNormal,
                RegisterRepresentation::Tagged(),
            )
        } else {
            AssemblerOpInterface_8e3a::AtomicRMW(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                V_Any::new_Union_WasmArray_WasmNull(array),
                offset,
                value,
                bin_op,
                repr.ToRegisterRepresentation(),
                repr,
                memory_access_kind::kNormal,
                RegisterRepresentation::Tagged(),
            )
        }
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceArrayAtomicRMW(
        this: *mut Self,
        array: V_Union_WasmArray_WasmNull,
        index: V_Word32,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOp_BinOp,
        element_type: ValueType,
        is_shared: SharedFlag,
        memory_order: AtomicMemoryOrder,
    ) -> OpIndex {
        let repr = Self::RepresentationFor(this, element_type, false);
        let index_scaled = AssemblerOpInterface_3260::WordPtrShiftLeft(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word64_usize::new_Word64(Self::ArrayIndexToIntPtr(this, index)),
            ConstOrV_Word32_u32::new(element_type.base.value_kind_size_log2() as u32),
        );
        let offset = AssemblerOpInterface_3260::WordPtrAdd(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word64_usize::new_Word64(index_scaled),
            ConstOrV_Word64_usize::new(WasmArray::HeaderSize(is_shared).wrapping_sub(kHeapObjectTag) as usize),
        );
        if bin_op == atomic_rmw_op_bin_op::kCompareExchange {
            AssemblerOpInterface_3260::AtomicCompareExchange(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_Any::new_Union_WasmArray_WasmNull(array),
                offset,
                expected.value(),
                value,
                repr.ToRegisterRepresentation(),
                repr,
                memory_access_kind::kNormal,
                RegisterRepresentation::Tagged(),
            )
        } else {
            AssemblerOpInterface_3260::AtomicRMW(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_Any::new_Union_WasmArray_WasmNull(array),
                offset,
                value,
                bin_op,
                repr.ToRegisterRepresentation(),
                repr,
                memory_access_kind::kNormal,
                RegisterRepresentation::Tagged(),
            )
        }
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceArrayLength(
        this: *mut Self,
        array: V_Union_WasmArray_WasmNull,
        frame_state: OptionalV_EagerFrameState,
        null_check: CheckForNull,
        shared_base: SharedFlag,
    ) -> V_Word32 {
        let explicit_null_check: bool =
            null_check == kWithNullCheck && (*this).null_check_strategy_ == null_check_strategy::kExplicit;
        let implicit_null_check: bool =
            null_check == kWithNullCheck && (*this).null_check_strategy_ == null_check_strategy::kTrapHandler;
        if explicit_null_check {
            AssemblerOpInterface_8e3a::TrapIf_OptionalV_EagerFrameState(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::IsNull(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    V_Object::new_Union_WasmArray_WasmNull(array),
                    kWasmAnyRef.base.to_ValueType(),
                )),
                frame_state,
                trap_id::kTrapNullDereference,
            );
        }
        let mut load_kind: LoadOp_Kind = if implicit_null_check {
            LoadOp_Kind::TrapOnNull().Immutable()
        } else {
            LoadOp_Kind::TaggedBase().Immutable()
        };
        if *SharedFlag::to_bool_ref(&raw const shared_base) {
            load_kind = load_kind.SharedBase();
        }
        V_Word32::new_OpIndex(AssemblerOpInterface_8e3a::Load(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            array.base,
            load_kind,
            Self::RepresentationFor(this, kWasmI32.to_ValueType(), true),
            offset_of!(WasmArray, length_) as i32,
        ))
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceArrayLength(
        this: *mut Self,
        array: V_Union_WasmArray_WasmNull,
        frame_state: OptionalV_EagerFrameState,
        null_check: CheckForNull,
        shared_base: SharedFlag,
    ) -> V_Word32 {
        let explicit_null_check: bool =
            null_check == kWithNullCheck && (*this).null_check_strategy_ == null_check_strategy::kExplicit;
        let implicit_null_check: bool =
            null_check == kWithNullCheck && (*this).null_check_strategy_ == null_check_strategy::kTrapHandler;
        if explicit_null_check {
            AssemblerOpInterface_3260::TrapIf_OptionalV_EagerFrameState(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::IsNull(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_Object::new_Union_WasmArray_WasmNull(array),
                    kWasmAnyRef.base.to_ValueType(),
                )),
                frame_state,
                trap_id::kTrapNullDereference,
            );
        }
        let mut load_kind: LoadOp_Kind = if implicit_null_check {
            LoadOp_Kind::TrapOnNull().Immutable()
        } else {
            LoadOp_Kind::TaggedBase().Immutable()
        };
        if *SharedFlag::to_bool_ref(&raw const shared_base) {
            load_kind = load_kind.SharedBase();
        }
        V_Word32::new_OpIndex(AssemblerOpInterface_3260::Load(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            array.base,
            load_kind,
            Self::RepresentationFor(this, kWasmI32.to_ValueType(), true),
            offset_of!(WasmArray, length_) as i32,
        ))
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceWasmAllocateArray(
        this: *mut Self,
        rtt: V_Map,
        length: V_Word32,
        array_type: *const ArrayType,
    ) -> V_WasmArray {
        AssemblerOpInterface_8e3a::TrapIfNot(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::Uint32LessThanOrEqual(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(length),
                ConstOrV_Word32_u32::new(WasmArray::MaxLength_ArrayType_ptr(array_type) as u32),
            )),
            trap_id::kTrapArrayTooLarge,
        );
        let element_type: ValueType = (*array_type).element_type();
        let is_shared: SharedFlag = (*array_type).base.is_shared();
        // RoundUp(length * value_size, kObjectAlignment) =
        //   RoundDown(length * value_size + kObjectAlignment - 1,
        //             kObjectAlignment);
        let padded_length = AssemblerOpInterface_8e3a::Word32BitwiseAnd(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::Word32Add(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::Word32Mul(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(length),
                    ConstOrV_Word32_u32::new(element_type.base.value_kind_size() as u32),
                )),
                ConstOrV_Word32_u32::new((kObjectAlignment - 1) as u32),
            )),
            ConstOrV_Word32_u32::new(-kObjectAlignment as u32),
        );
        let mut a = AssemblerOpInterface_8e3a::Allocate_WasmArray(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_8e3a::ChangeUint32ToUintPtr(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                AssemblerOpInterface_8e3a::Word32Add(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(padded_length),
                    ConstOrV_Word32_u32::new(WasmArray::HeaderSize(is_shared) as u32),
                ),
            )),
            if *SharedFlag::to_bool_ref(&raw const is_shared) {
                allocation_type::kSharedOld
            } else {
                allocation_type::kYoung
            },
            if *SharedFlag::to_bool_ref(&raw const is_shared) { kDoubleAligned } else { kTaggedAligned },
        );
        AssemblerOpInterface_8e3a::InitializeField_WasmArray(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            &raw mut a,
            &AccessBuilder::ForMap(
                if *SharedFlag::to_bool_ref(&raw const is_shared) { kMapWriteBarrier } else { kNoWriteBarrier },
                is_shared,
            ),
            V_Any::new_Map(rtt),
        );
        AssemblerOpInterface_8e3a::InitializeField_WasmArray(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            &raw mut a,
            &AccessBuilder::ForJSObjectPropertiesOrHash(),
            V_Any::new_HeapObject(AssemblerOpInterface_8e3a::RootConstant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                root_index::kEmptyFixedArray,
            )),
        );
        AssemblerOpInterface_8e3a::InitializeField_WasmArray(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            &raw mut a,
            &AccessBuilder::ForWasmArrayLength(),
            V_Any::new_Word32(length),
        );
        // Note: Only the array header initialization is finished here, the elements
        // still need to be initialized by other code.
        let array = AssemblerOpInterface_8e3a::FinishInitialization_WasmArray(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            &raw mut a,
        );
        array
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceWasmAllocateArray(
        this: *mut Self,
        rtt: V_Map,
        length: V_Word32,
        array_type: *const ArrayType,
    ) -> V_WasmArray {
        AssemblerOpInterface_3260::TrapIfNot(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::Uint32LessThanOrEqual(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(length),
                ConstOrV_Word32_u32::new(WasmArray::MaxLength_ArrayType_ptr(array_type) as u32),
            )),
            trap_id::kTrapArrayTooLarge,
        );
        let element_type: ValueType = (*array_type).element_type();
        let is_shared: SharedFlag = (*array_type).base.is_shared();
        // RoundUp(length * value_size, kObjectAlignment) =
        //   RoundDown(length * value_size + kObjectAlignment - 1,
        //             kObjectAlignment);
        let padded_length = AssemblerOpInterface_3260::Word32BitwiseAnd(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::Word32Add(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::Word32Mul(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(length),
                    ConstOrV_Word32_u32::new(element_type.base.value_kind_size() as u32),
                )),
                ConstOrV_Word32_u32::new((kObjectAlignment - 1) as u32),
            )),
            ConstOrV_Word32_u32::new(-kObjectAlignment as u32),
        );
        let mut a = AssemblerOpInterface_3260::Allocate_WasmArray(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_3260::ChangeUint32ToUintPtr(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                AssemblerOpInterface_3260::Word32Add(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(padded_length),
                    ConstOrV_Word32_u32::new(WasmArray::HeaderSize(is_shared) as u32),
                ),
            )),
            if *SharedFlag::to_bool_ref(&raw const is_shared) {
                allocation_type::kSharedOld
            } else {
                allocation_type::kYoung
            },
            if *SharedFlag::to_bool_ref(&raw const is_shared) { kDoubleAligned } else { kTaggedAligned },
        );
        AssemblerOpInterface_3260::InitializeField_WasmArray(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            &raw mut a,
            &AccessBuilder::ForMap(
                if *SharedFlag::to_bool_ref(&raw const is_shared) { kMapWriteBarrier } else { kNoWriteBarrier },
                is_shared,
            ),
            V_Any::new_Map(rtt),
        );
        AssemblerOpInterface_3260::InitializeField_WasmArray(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            &raw mut a,
            &AccessBuilder::ForJSObjectPropertiesOrHash(),
            V_Any::new_HeapObject(AssemblerOpInterface_3260::RootConstant(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                root_index::kEmptyFixedArray,
            )),
        );
        AssemblerOpInterface_3260::InitializeField_WasmArray(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            &raw mut a,
            &AccessBuilder::ForWasmArrayLength(),
            V_Any::new_Word32(length),
        );
        // Note: Only the array header initialization is finished here, the elements
        // still need to be initialized by other code.
        let array = AssemblerOpInterface_3260::FinishInitialization_WasmArray(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            &raw mut a,
        );
        array
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceWasmAllocateStruct(
        this: *mut Self,
        rtt: V_Map,
        struct_type: *const StructType,
        type_index: ModuleTypeIndex,
    ) -> V_WasmStruct {
        let size = WasmStruct::Size(struct_type);
        let mut s = AssemblerOpInterface_8e3a::Allocate_WasmStruct(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConstOrV_Word64_usize::new(size as usize),
            if *SharedFlag::to_bool_ref(&StructTypeBase::is_shared(struct_type as *const StructTypeBase)) {
                allocation_type::kSharedOld
            } else {
                allocation_type::kYoung
            },
            if *SharedFlag::to_bool_ref(&StructTypeBase::is_shared(struct_type as *const StructTypeBase)) {
                kDoubleAligned
            } else {
                kTaggedAligned
            },
        );
        AssemblerOpInterface_8e3a::InitializeField_WasmStruct(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            &raw mut s,
            &AccessBuilder::ForMap(
                if *SharedFlag::to_bool_ref(&StructTypeBase::is_shared(struct_type as *const StructTypeBase)) {
                    kMapWriteBarrier
                } else {
                    kNoWriteBarrier
                },
                StructTypeBase::is_shared(struct_type as *const StructTypeBase),
            ),
            V_Any::new_Map(rtt),
        );
        AssemblerOpInterface_8e3a::InitializeField_WasmStruct(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            &raw mut s,
            &AccessBuilder::ForJSObjectPropertiesOrHash(),
            V_Any::new_HeapObject(AssemblerOpInterface_8e3a::RootConstant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                root_index::kEmptyFixedArray,
            )),
        );
        // Note: Struct initialization isn't finished here, the user defined fields
        // still need to be initialized by other operations.
        let struct_value = AssemblerOpInterface_8e3a::FinishInitialization_WasmStruct(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            &raw mut s,
        );
        struct_value
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceWasmAllocateStruct(
        this: *mut Self,
        rtt: V_Map,
        struct_type: *const StructType,
        type_index: ModuleTypeIndex,
    ) -> V_WasmStruct {
        let size = WasmStruct::Size(struct_type);
        let mut s = AssemblerOpInterface_3260::Allocate_WasmStruct(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word64_usize::new(size as usize),
            if *SharedFlag::to_bool_ref(&StructTypeBase::is_shared(struct_type as *const StructTypeBase)) {
                allocation_type::kSharedOld
            } else {
                allocation_type::kYoung
            },
            if *SharedFlag::to_bool_ref(&StructTypeBase::is_shared(struct_type as *const StructTypeBase)) {
                kDoubleAligned
            } else {
                kTaggedAligned
            },
        );
        AssemblerOpInterface_3260::InitializeField_WasmStruct(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            &raw mut s,
            &AccessBuilder::ForMap(
                if *SharedFlag::to_bool_ref(&StructTypeBase::is_shared(struct_type as *const StructTypeBase)) {
                    kMapWriteBarrier
                } else {
                    kNoWriteBarrier
                },
                StructTypeBase::is_shared(struct_type as *const StructTypeBase),
            ),
            V_Any::new_Map(rtt),
        );
        AssemblerOpInterface_3260::InitializeField_WasmStruct(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            &raw mut s,
            &AccessBuilder::ForJSObjectPropertiesOrHash(),
            V_Any::new_HeapObject(AssemblerOpInterface_3260::RootConstant(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                root_index::kEmptyFixedArray,
            )),
        );
        // Note: Struct initialization isn't finished here, the user defined fields
        // still need to be initialized by other operations.
        let struct_value = AssemblerOpInterface_3260::FinishInitialization_WasmStruct(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            &raw mut s,
        );
        struct_value
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceWasmRefFunc(
        this: *mut Self,
        wasm_instance: V_WasmTrustedInstanceData,
        function_index: u32,
    ) -> V_WasmFuncRef {
        let func_refs = V_FixedArray::new_OpIndex(AssemblerOpInterface_8e3a::Load(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            wasm_instance.base,
            LoadOp_Kind::TaggedBase().Immutable(),
            MemoryRepresentation::TaggedPointer(),
            WasmTrustedInstanceData::kFuncRefsOffset as i32,
        ));
        let maybe_func_ref = AssemblerOpInterface_8e3a::LoadFixedArrayElement(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            func_refs,
            function_index as i32,
        );
        rt::local!(done, Label_WasmFuncRef);
        Label_WasmFuncRef::ctor_1c3a(
            done,
            Self::Asm(this),
            LabelBase_0_WasmFuncRef::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        {
            let mut state = rt::room!(AssemblerOpInterface_8e3a_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_8e3a::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_8e3a::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_8e3a::IsSmi(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_f667
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                maybe_func_ref,
                            ),
                            branch_hint::kFalse,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let from_builtin = AssemblerOpInterface_8e3a::CallWasmBuiltin_WasmRefFunc(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        &builtin_WasmRefFunc_Arguments {
                            wasm_instance,
                            function_index: AssemblerOpInterface_8e3a::Word32Constant_u32(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_f667
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                function_index,
                            ),
                        },
                    );
                    AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_Label_WasmFuncRef(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        done,
                        &tuple_V_WasmFuncRef::new_V_WasmFuncRef_ref_0(from_builtin),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_8e3a::ControlFlowHelper_BindElse(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_Label_WasmFuncRef(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        done,
                        &tuple_V_WasmFuncRef::new_V_WasmFuncRef_0(V_WasmFuncRef::Cast_Object(maybe_func_ref)),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_8e3a::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let mut parts = AssemblerOpInterface_8e3a::ControlFlowHelper_Bind_Label_WasmFuncRef(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_631: *mut bool = get_0_bool_V_WasmFuncRef(&raw mut parts);
        let result_value: *mut V_WasmFuncRef = get_1_bool_V_WasmFuncRef(&raw mut parts);
        *result_value
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceWasmRefFunc(
        this: *mut Self,
        wasm_instance: V_WasmTrustedInstanceData,
        function_index: u32,
    ) -> V_WasmFuncRef {
        let func_refs = V_FixedArray::new_OpIndex(AssemblerOpInterface_3260::Load(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            wasm_instance.base,
            LoadOp_Kind::TaggedBase().Immutable(),
            MemoryRepresentation::TaggedPointer(),
            WasmTrustedInstanceData::kFuncRefsOffset as i32,
        ));
        let maybe_func_ref = AssemblerOpInterface_3260::LoadFixedArrayElement(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            func_refs,
            function_index as i32,
        );
        rt::local!(done, Label_WasmFuncRef);
        Label_WasmFuncRef::ctor_3d60(
            done,
            Self::Asm(this),
            LabelBase_0_WasmFuncRef::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        {
            let mut state = rt::room!(AssemblerOpInterface_3260_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_3260::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_3260::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_3260::IsSmi(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                maybe_func_ref,
                            ),
                            branch_hint::kFalse,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let from_builtin = AssemblerOpInterface_3260::CallWasmBuiltin_WasmRefFunc(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &builtin_WasmRefFunc_Arguments {
                            wasm_instance,
                            function_index: AssemblerOpInterface_3260::Word32Constant_u32(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                function_index,
                            ),
                        },
                    );
                    AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_WasmFuncRef(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        done,
                        &tuple_V_WasmFuncRef::new_V_WasmFuncRef_ref_0(from_builtin),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_3260::ControlFlowHelper_BindElse(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_WasmFuncRef(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        done,
                        &tuple_V_WasmFuncRef::new_V_WasmFuncRef_0(V_WasmFuncRef::Cast_Object(maybe_func_ref)),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_3260::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let mut parts = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label_WasmFuncRef(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_631: *mut bool = get_0_bool_V_WasmFuncRef(&raw mut parts);
        let result_value: *mut V_WasmFuncRef = get_1_bool_V_WasmFuncRef(&raw mut parts);
        *result_value
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceStringAsWtf16(this: *mut Self, string: V_String_) -> V_String_ {
        rt::local!(done, Label_String_);
        Label_String_::ctor_b7a8(
            done,
            Self::Asm(this),
            LabelBase_0_String_::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        let instance_type = AssemblerOpInterface_8e3a::LoadInstanceTypeField(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            AssemblerOpInterface_8e3a::LoadMapField(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                V_Object::new_String_(string),
                SharedFlag::base_new_bool_ref_758fd(false),
            ),
        );
        let string_representation = AssemblerOpInterface_8e3a::Word32BitwiseAnd(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConstOrV_Word32_u32::new_Word32(instance_type),
            ConstOrV_Word32_u32::new(kStringRepresentationMask),
        );
        AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label_String_(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConditionWithHint::new(
                AssemblerOpInterface_8e3a::Word32Equal(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(string_representation),
                    ConstOrV_Word32_u32::new(kSeqStringTag),
                ),
                branch_hint::kNone,
            ),
            done,
            &tuple_V_String_::new_V_String__ref_0(string),
        );
        AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_Label_String_(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            done,
            &tuple_V_String_::new_V_String__0(
                AssemblerOpInterface_8e3a::WasmCallBuiltinThroughJumptable_WasmStringAsWtf16(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    &tuple_V_String_::new_V_String__ref_0(string),
                ),
            ),
        );
        let mut parts = AssemblerOpInterface_8e3a::ControlFlowHelper_Bind_Label_String_(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_645: *mut bool = get_0_bool_V_String_(&raw mut parts);
        let result: *mut V_String_ = get_1_bool_V_String_(&raw mut parts);
        *result
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceStringAsWtf16(this: *mut Self, string: V_String_) -> V_String_ {
        rt::local!(done, Label_String_);
        Label_String_::ctor_6fbe(
            done,
            Self::Asm(this),
            LabelBase_0_String_::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        let instance_type = AssemblerOpInterface_3260::LoadInstanceTypeField(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            AssemblerOpInterface_3260::LoadMapField(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_Object::new_String_(string),
                SharedFlag::base_new_bool_ref_758fd(false),
            ),
        );
        let string_representation = AssemblerOpInterface_3260::Word32BitwiseAnd(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(instance_type),
            ConstOrV_Word32_u32::new(kStringRepresentationMask),
        );
        AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label_String_(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_3260::Word32Equal(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(string_representation),
                    ConstOrV_Word32_u32::new(kSeqStringTag),
                ),
                branch_hint::kNone,
            ),
            done,
            &tuple_V_String_::new_V_String__ref_0(string),
        );
        AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_String_(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &tuple_V_String_::new_V_String__0(
                AssemblerOpInterface_3260::WasmCallBuiltinThroughJumptable_WasmStringAsWtf16(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    &tuple_V_String_::new_V_String__ref_0(string),
                ),
            ),
        );
        let mut parts = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label_String_(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_645: *mut bool = get_0_bool_V_String_(&raw mut parts);
        let result: *mut V_String_ = get_1_bool_V_String_(&raw mut parts);
        *result
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceStringPrepareForGetCodeUnit(this: *mut Self, original_string: V_Object) -> OpIndex {
        rt::local!(dispatch, LoopLabel_Object_Word32_Word32);
        LoopLabel_Object_Word32_Word32::ctor_9a8c(dispatch, Self::Asm(this), SourceLocation::CurrentIfDebug());
        let _dispatch = rt::guard(dispatch);
        rt::local!(direct_string, Label_Object_Word32_Word32);
        Label_Object_Word32_Word32::ctor_c468(
            direct_string,
            Self::Asm(this),
            LabelBase_0_Object_Word32_Word32::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _direct_string = rt::guard(direct_string);
        // These values will be used to replace the original node's projections.
        // The first, "string", is either a SeqString or Tagged<Smi>(0) (in case of
        // external string). Notably this makes it GC-safe: if that string moves,
        // this pointer will be updated accordingly. The second, "offset", has full
        // register width so that it can be used to store external pointers: for
        // external strings, we add up the character backing store's base address
        // and any slice offset. The third, "character width", is a shift width,
        // i.e. it is 0 for one-byte strings, 1 for two-byte strings,
        // kCharWidthBailoutSentinel for uncached external strings (for which
        // "string"/"offset" are invalid and unusable).
        rt::local!(done, Label_Object_Word64_Word32);
        Label_Object_Word64_Word32::ctor_1138(
            done,
            Self::Asm(this),
            LabelBase_0_Object_Word64_Word32::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        let original_type = AssemblerOpInterface_8e3a::LoadInstanceTypeField(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            AssemblerOpInterface_8e3a::LoadMapField(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                original_string,
                SharedFlag::base_new_bool_ref_758fd(false),
            ),
        );
        AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_LoopLabel_Object_Word32_Word32(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            dispatch,
            &tuple_V_Object_0ee8::new_V_Object_ref_V_Word32_ref_i32_0(original_string, original_type, 0),
        );
        let mut parts = AssemblerOpInterface_8e3a::ControlFlowHelper_BindLoop_LoopLabel_Object_Word32_Word32(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            dispatch,
            SourceLocation::CurrentIfDebug(),
        );
        let run_loop_672: *mut bool = get_0_bool_V_Object_b542(&raw mut parts);
        let string: *mut V_Object = get_1_bool_V_Object_8bbc(&raw mut parts);
        let instance_type: *mut V_Word32 = get_2_bool_V_Object_1de4(&raw mut parts);
        let offset: *mut V_Word32 = get_3_bool_V_Object_053e(&raw mut parts);
        while *run_loop_672 {
            {
                rt::local!(thin_string, Label);
                Label::ctor_dd16(thin_string, Self::Asm(this), LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
                let _thin_string = rt::guard(thin_string);
                rt::local!(cons_string, Label);
                Label::ctor_dd16(cons_string, Self::Asm(this), LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
                let _cons_string = rt::guard(cons_string);
                AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label_Object_Word32_Word32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_8e3a::Word32Equal(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::Word32BitwiseAnd(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_f667
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(*instance_type),
                                ConstOrV_Word32_u32::new(kIsIndirectStringMask),
                            )),
                            ConstOrV_Word32_u32::new(
                                WasmLoweringReducer_8b4a_ReduceStringPrepareForGetCodeUnit_kIsDirectStringTag as u32,
                            ),
                        ),
                        branch_hint::kNone,
                    ),
                    direct_string,
                    &tuple_V_Object_0ee8::new_V_Object_ref_9998(*string, *instance_type, *offset),
                );
                // Handle indirect strings.
                let string_representation = AssemblerOpInterface_8e3a::Word32BitwiseAnd(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(*instance_type),
                    ConstOrV_Word32_u32::new(kStringRepresentationMask),
                );
                AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_8e3a::Word32Equal(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            ConstOrV_Word32_u32::new_Word32(string_representation),
                            ConstOrV_Word32_u32::new(kThinStringTag),
                        ),
                        branch_hint::kNone,
                    ),
                    thin_string,
                    rt::zeroed!(tuple),
                );
                AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_8e3a::Word32Equal(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            ConstOrV_Word32_u32::new_Word32(string_representation),
                            ConstOrV_Word32_u32::new(kConsStringTag),
                        ),
                        branch_hint::kNone,
                    ),
                    cons_string,
                    rt::zeroed!(tuple),
                );
                // Sliced string.
                let new_offset = AssemblerOpInterface_8e3a::Word32Add(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(*offset),
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::UntagSmi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        AssemblerOpInterface_8e3a::LoadField_Smi(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            *string,
                            &AccessBuilder::ForSlicedStringOffset(),
                        ),
                    )),
                );
                let parent = AssemblerOpInterface_8e3a::LoadField_Object(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    *string,
                    &AccessBuilder::ForSlicedStringParent(),
                );
                let parent_type = AssemblerOpInterface_8e3a::LoadInstanceTypeField(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    AssemblerOpInterface_8e3a::LoadMapField(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        parent,
                        SharedFlag::base_new_bool_ref_758fd(false),
                    ),
                );
                AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_LoopLabel_Object_Word32_Word32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    dispatch,
                    &tuple_V_Object_0ee8::new_V_Object_ref_9998(parent, parent_type, new_offset),
                );
                let mut parts_2 = AssemblerOpInterface_8e3a::ControlFlowHelper_Bind_Label(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    thin_string,
                    SourceLocation::CurrentIfDebug(),
                );
                let is_bound_701: *mut bool = get_0_bool_1102(&raw mut parts_2);
                let actual = AssemblerOpInterface_8e3a::LoadField_Object(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    *string,
                    &AccessBuilder::ForThinStringActual(),
                );
                let actual_type = AssemblerOpInterface_8e3a::LoadInstanceTypeField(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    AssemblerOpInterface_8e3a::LoadMapField(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        actual,
                        SharedFlag::base_new_bool_ref_758fd(false),
                    ),
                );
                AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_Label_Object_Word32_Word32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    direct_string,
                    &tuple_V_Object_0ee8::new_V_Object_ref_9998(actual, actual_type, *offset),
                );
                let mut parts_3 = AssemblerOpInterface_8e3a::ControlFlowHelper_Bind_Label(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    cons_string,
                    SourceLocation::CurrentIfDebug(),
                );
                let is_bound_710: *mut bool = get_0_bool_1102(&raw mut parts_3);
                let first = AssemblerOpInterface_8e3a::LoadField_Object(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    *string,
                    &AccessBuilder::ForConsStringFirst(),
                );
                let first_type = AssemblerOpInterface_8e3a::LoadInstanceTypeField(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    AssemblerOpInterface_8e3a::LoadMapField(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        first,
                        SharedFlag::base_new_bool_ref_758fd(false),
                    ),
                );
                AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_LoopLabel_Object_Word32_Word32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    dispatch,
                    &tuple_V_Object_0ee8::new_V_Object_ref_9998(first, first_type, *offset),
                );
            }
            AssemblerOpInterface_8e3a::ControlFlowHelper_EndLoop_LoopLabel_Object_Word32_Word32(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                dispatch,
            );
            *run_loop_672 = false;
        }
        {
            let mut parts_4 = AssemblerOpInterface_8e3a::ControlFlowHelper_Bind_Label_Object_Word32_Word32(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                direct_string,
                SourceLocation::CurrentIfDebug(),
            );
            let is_bound_717: *mut bool = get_0_bool_V_Object_b542(&raw mut parts_4);
            let string: *mut V_Object = get_1_bool_V_Object_8bbc(&raw mut parts_4);
            let instance_type: *mut V_Word32 = get_2_bool_V_Object_1de4(&raw mut parts_4);
            let offset: *mut V_Word32 = get_3_bool_V_Object_053e(&raw mut parts_4);
            let is_onebyte = AssemblerOpInterface_8e3a::Word32BitwiseAnd(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(*instance_type),
                ConstOrV_Word32_u32::new(kStringEncodingMask),
            );
            // Char width shift is 1 - (is_onebyte).
            let charwidth_shift = AssemblerOpInterface_8e3a::Word32Sub(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new(1),
                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::Word32ShiftRightLogical(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(is_onebyte),
                    ConstOrV_Word32_u32::new(3),
                )),
            );
            rt::local!(external, Label);
            Label::ctor_dd16(external, Self::Asm(this), LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
            let _external = rt::guard(external);
            let string_representation = AssemblerOpInterface_8e3a::Word32BitwiseAnd(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(*instance_type),
                ConstOrV_Word32_u32::new(kStringRepresentationMask),
            );
            AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                ConditionWithHint::new(
                    AssemblerOpInterface_8e3a::Word32Equal(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_Word32(string_representation),
                        ConstOrV_Word32_u32::new(kExternalStringTag),
                    ),
                    branch_hint::kNone,
                ),
                external,
                rt::zeroed!(tuple),
            );
            let chars_start_offset = AccessBuilder::ForSeqOneByteStringCharacter().header_size;
            let final_offset = AssemblerOpInterface_8e3a::Word32Add(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new(chars_start_offset.wrapping_sub(kHeapObjectTag) as u32),
                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::Word32ShiftLeft(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(*offset),
                    ConstOrV_Word32_u32::new_Word32(charwidth_shift),
                )),
            );
            AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_Label_Object_Word64_Word32(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                done,
                &{
                    let a_5 = AssemblerOpInterface_8e3a::ChangeInt32ToIntPtr(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_Word32(final_offset),
                    );
                    tuple_V_Object_7238::new_V_Object_ref_68e5(*string, a_5, charwidth_shift)
                },
            );
            let mut parts_5 = AssemblerOpInterface_8e3a::ControlFlowHelper_Bind_Label(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                external,
                SourceLocation::CurrentIfDebug(),
            );
            let is_bound_743: *mut bool = get_0_bool_1102(&raw mut parts_5);
            AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label_Object_Word64_Word32(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                ConditionWithHint::new(
                    AssemblerOpInterface_8e3a::Word32BitwiseAnd(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_Word32(*instance_type),
                        ConstOrV_Word32_u32::new(kUncachedExternalStringMask),
                    ),
                    branch_hint::kNone,
                ),
                done,
                &tuple_V_Object_7238::new_V_Object_ref_i32_i32_ref_0(*string, 0, kCharWidthBailoutSentinel),
            );
            let field_access = AccessBuilder::ForExternalStringResourceData();
            let resource = AssemblerOpInterface_8e3a::LoadExternalPointerFromObject(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                *string,
                field_access.offset,
                field_access.external_pointer_tag,
            );
            let shifted_offset = AssemblerOpInterface_8e3a::Word32ShiftLeft(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(*offset),
                ConstOrV_Word32_u32::new_Word32(charwidth_shift),
            );
            let final_offset_external = AssemblerOpInterface_8e3a::WordPtrAdd(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                ConstOrV_Word64_usize::new_Word64(resource),
                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_8e3a::ChangeInt32ToIntPtr(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(shifted_offset),
                )),
            );
            AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_Label_Object_Word64_Word32(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                done,
                &tuple_V_Object_7238::new_V_Smi_2d0a(
                    AssemblerOpInterface_8e3a::SmiConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        Smi::FromInt(0),
                    ),
                    final_offset_external,
                    charwidth_shift,
                ),
            );
        }
        let mut parts_6 = AssemblerOpInterface_8e3a::ControlFlowHelper_Bind_Label_Object_Word64_Word32(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_756: *mut bool = get_0_bool_V_Object_4c9a(&raw mut parts_6);
        let base: *mut V_Object = get_1_bool_V_Object_37e0(&raw mut parts_6);
        let final_offset: *mut V_Word64 = get_2_bool_V_Object_757f(&raw mut parts_6);
        let charwidth_shift: *mut V_Word32 = get_3_bool_V_Object_143f(&raw mut parts_6);
        AssemblerOpInterface_8e3a::MakeTuple_initializer_list_V_Any(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            initializer_list_V_Any {
                __begin_: &[
                    V_Any::new_Object(*base),
                    V_Any::new_Word64(*final_offset),
                    V_Any::new_Word32(*charwidth_shift),
                ] as *const [V_Any; 3] as *const V_Any,
                __size_: 3,
            },
        )
        .base
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceStringPrepareForGetCodeUnit(this: *mut Self, original_string: V_Object) -> OpIndex {
        rt::local!(dispatch, LoopLabel_Object_Word32_Word32);
        LoopLabel_Object_Word32_Word32::ctor_b009(dispatch, Self::Asm(this), SourceLocation::CurrentIfDebug());
        let _dispatch = rt::guard(dispatch);
        rt::local!(direct_string, Label_Object_Word32_Word32);
        Label_Object_Word32_Word32::ctor_859f(
            direct_string,
            Self::Asm(this),
            LabelBase_0_Object_Word32_Word32::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _direct_string = rt::guard(direct_string);
        // These values will be used to replace the original node's projections.
        // The first, "string", is either a SeqString or Tagged<Smi>(0) (in case of
        // external string). Notably this makes it GC-safe: if that string moves,
        // this pointer will be updated accordingly. The second, "offset", has full
        // register width so that it can be used to store external pointers: for
        // external strings, we add up the character backing store's base address
        // and any slice offset. The third, "character width", is a shift width,
        // i.e. it is 0 for one-byte strings, 1 for two-byte strings,
        // kCharWidthBailoutSentinel for uncached external strings (for which
        // "string"/"offset" are invalid and unusable).
        rt::local!(done, Label_Object_Word64_Word32);
        Label_Object_Word64_Word32::ctor_84b4(
            done,
            Self::Asm(this),
            LabelBase_0_Object_Word64_Word32::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        let original_type = AssemblerOpInterface_3260::LoadInstanceTypeField(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            AssemblerOpInterface_3260::LoadMapField(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                original_string,
                SharedFlag::base_new_bool_ref_758fd(false),
            ),
        );
        AssemblerOpInterface_3260::ControlFlowHelper_Goto_LoopLabel_Object_Word32_Word32(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            dispatch,
            &tuple_V_Object_0ee8::new_V_Object_ref_V_Word32_ref_i32_0(original_string, original_type, 0),
        );
        let mut parts = AssemblerOpInterface_3260::ControlFlowHelper_BindLoop_LoopLabel_Object_Word32_Word32(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            dispatch,
            SourceLocation::CurrentIfDebug(),
        );
        let run_loop_672: *mut bool = get_0_bool_V_Object_b542(&raw mut parts);
        let string: *mut V_Object = get_1_bool_V_Object_8bbc(&raw mut parts);
        let instance_type: *mut V_Word32 = get_2_bool_V_Object_1de4(&raw mut parts);
        let offset: *mut V_Word32 = get_3_bool_V_Object_053e(&raw mut parts);
        while *run_loop_672 {
            {
                rt::local!(thin_string, Label);
                Label::ctor_5bb9(thin_string, Self::Asm(this), LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
                let _thin_string = rt::guard(thin_string);
                rt::local!(cons_string, Label);
                Label::ctor_5bb9(cons_string, Self::Asm(this), LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
                let _cons_string = rt::guard(cons_string);
                AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label_Object_Word32_Word32(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_3260::Word32Equal(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::Word32BitwiseAnd(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(*instance_type),
                                ConstOrV_Word32_u32::new(kIsIndirectStringMask),
                            )),
                            ConstOrV_Word32_u32::new(
                                WasmLoweringReducer_3ac1_ReduceStringPrepareForGetCodeUnit_kIsDirectStringTag as u32,
                            ),
                        ),
                        branch_hint::kNone,
                    ),
                    direct_string,
                    &tuple_V_Object_0ee8::new_V_Object_ref_9998(*string, *instance_type, *offset),
                );
                // Handle indirect strings.
                let string_representation = AssemblerOpInterface_3260::Word32BitwiseAnd(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(*instance_type),
                    ConstOrV_Word32_u32::new(kStringRepresentationMask),
                );
                AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_3260::Word32Equal(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(string_representation),
                            ConstOrV_Word32_u32::new(kThinStringTag),
                        ),
                        branch_hint::kNone,
                    ),
                    thin_string,
                    rt::zeroed!(tuple),
                );
                AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_3260::Word32Equal(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(string_representation),
                            ConstOrV_Word32_u32::new(kConsStringTag),
                        ),
                        branch_hint::kNone,
                    ),
                    cons_string,
                    rt::zeroed!(tuple),
                );
                // Sliced string.
                let new_offset = AssemblerOpInterface_3260::Word32Add(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(*offset),
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::UntagSmi(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        AssemblerOpInterface_3260::LoadField_Smi(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            *string,
                            &AccessBuilder::ForSlicedStringOffset(),
                        ),
                    )),
                );
                let parent = AssemblerOpInterface_3260::LoadField_Object(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    *string,
                    &AccessBuilder::ForSlicedStringParent(),
                );
                let parent_type = AssemblerOpInterface_3260::LoadInstanceTypeField(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_3260::LoadMapField(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        parent,
                        SharedFlag::base_new_bool_ref_758fd(false),
                    ),
                );
                AssemblerOpInterface_3260::ControlFlowHelper_Goto_LoopLabel_Object_Word32_Word32(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    dispatch,
                    &tuple_V_Object_0ee8::new_V_Object_ref_9998(parent, parent_type, new_offset),
                );
                let mut parts_2 = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    thin_string,
                    SourceLocation::CurrentIfDebug(),
                );
                let is_bound_701: *mut bool = get_0_bool_1102(&raw mut parts_2);
                let actual = AssemblerOpInterface_3260::LoadField_Object(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    *string,
                    &AccessBuilder::ForThinStringActual(),
                );
                let actual_type = AssemblerOpInterface_3260::LoadInstanceTypeField(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_3260::LoadMapField(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        actual,
                        SharedFlag::base_new_bool_ref_758fd(false),
                    ),
                );
                AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_Object_Word32_Word32(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    direct_string,
                    &tuple_V_Object_0ee8::new_V_Object_ref_9998(actual, actual_type, *offset),
                );
                let mut parts_3 = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    cons_string,
                    SourceLocation::CurrentIfDebug(),
                );
                let is_bound_710: *mut bool = get_0_bool_1102(&raw mut parts_3);
                let first = AssemblerOpInterface_3260::LoadField_Object(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    *string,
                    &AccessBuilder::ForConsStringFirst(),
                );
                let first_type = AssemblerOpInterface_3260::LoadInstanceTypeField(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_3260::LoadMapField(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        first,
                        SharedFlag::base_new_bool_ref_758fd(false),
                    ),
                );
                AssemblerOpInterface_3260::ControlFlowHelper_Goto_LoopLabel_Object_Word32_Word32(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    dispatch,
                    &tuple_V_Object_0ee8::new_V_Object_ref_9998(first, first_type, *offset),
                );
            }
            AssemblerOpInterface_3260::ControlFlowHelper_EndLoop_LoopLabel_Object_Word32_Word32(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                dispatch,
            );
            *run_loop_672 = false;
        }
        {
            let mut parts_4 = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label_Object_Word32_Word32(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                direct_string,
                SourceLocation::CurrentIfDebug(),
            );
            let is_bound_717: *mut bool = get_0_bool_V_Object_b542(&raw mut parts_4);
            let string: *mut V_Object = get_1_bool_V_Object_8bbc(&raw mut parts_4);
            let instance_type: *mut V_Word32 = get_2_bool_V_Object_1de4(&raw mut parts_4);
            let offset: *mut V_Word32 = get_3_bool_V_Object_053e(&raw mut parts_4);
            let is_onebyte = AssemblerOpInterface_3260::Word32BitwiseAnd(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(*instance_type),
                ConstOrV_Word32_u32::new(kStringEncodingMask),
            );
            // Char width shift is 1 - (is_onebyte).
            let charwidth_shift = AssemblerOpInterface_3260::Word32Sub(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new(1),
                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::Word32ShiftRightLogical(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(is_onebyte),
                    ConstOrV_Word32_u32::new(3),
                )),
            );
            rt::local!(external, Label);
            Label::ctor_5bb9(external, Self::Asm(this), LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
            let _external = rt::guard(external);
            let string_representation = AssemblerOpInterface_3260::Word32BitwiseAnd(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(*instance_type),
                ConstOrV_Word32_u32::new(kStringRepresentationMask),
            );
            AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(
                    AssemblerOpInterface_3260::Word32Equal(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(string_representation),
                        ConstOrV_Word32_u32::new(kExternalStringTag),
                    ),
                    branch_hint::kNone,
                ),
                external,
                rt::zeroed!(tuple),
            );
            let chars_start_offset = AccessBuilder::ForSeqOneByteStringCharacter().header_size;
            let final_offset = AssemblerOpInterface_3260::Word32Add(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new(chars_start_offset.wrapping_sub(kHeapObjectTag) as u32),
                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::Word32ShiftLeft(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(*offset),
                    ConstOrV_Word32_u32::new_Word32(charwidth_shift),
                )),
            );
            AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_Object_Word64_Word32(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                done,
                &{
                    let a_5 = AssemblerOpInterface_3260::ChangeInt32ToIntPtr(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(final_offset),
                    );
                    tuple_V_Object_7238::new_V_Object_ref_68e5(*string, a_5, charwidth_shift)
                },
            );
            let mut parts_5 = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                external,
                SourceLocation::CurrentIfDebug(),
            );
            let is_bound_743: *mut bool = get_0_bool_1102(&raw mut parts_5);
            AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label_Object_Word64_Word32(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(
                    AssemblerOpInterface_3260::Word32BitwiseAnd(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(*instance_type),
                        ConstOrV_Word32_u32::new(kUncachedExternalStringMask),
                    ),
                    branch_hint::kNone,
                ),
                done,
                &tuple_V_Object_7238::new_V_Object_ref_i32_i32_ref_0(*string, 0, kCharWidthBailoutSentinel),
            );
            let field_access = AccessBuilder::ForExternalStringResourceData();
            let resource = AssemblerOpInterface_3260::LoadExternalPointerFromObject(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                *string,
                field_access.offset,
                field_access.external_pointer_tag,
            );
            let shifted_offset = AssemblerOpInterface_3260::Word32ShiftLeft(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(*offset),
                ConstOrV_Word32_u32::new_Word32(charwidth_shift),
            );
            let final_offset_external = AssemblerOpInterface_3260::WordPtrAdd(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_Word64(resource),
                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_3260::ChangeInt32ToIntPtr(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(shifted_offset),
                )),
            );
            AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_Object_Word64_Word32(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                done,
                &tuple_V_Object_7238::new_V_Smi_2d0a(
                    AssemblerOpInterface_3260::SmiConstant(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        Smi::FromInt(0),
                    ),
                    final_offset_external,
                    charwidth_shift,
                ),
            );
        }
        let mut parts_6 = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label_Object_Word64_Word32(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_756: *mut bool = get_0_bool_V_Object_4c9a(&raw mut parts_6);
        let base: *mut V_Object = get_1_bool_V_Object_37e0(&raw mut parts_6);
        let final_offset: *mut V_Word64 = get_2_bool_V_Object_757f(&raw mut parts_6);
        let charwidth_shift: *mut V_Word32 = get_3_bool_V_Object_143f(&raw mut parts_6);
        AssemblerOpInterface_3260::MakeTuple_initializer_list_V_Any(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            initializer_list_V_Any {
                __begin_: &[
                    V_Any::new_Object(*base),
                    V_Any::new_Word64(*final_offset),
                    V_Any::new_Word32(*charwidth_shift),
                ] as *const [V_Any; 3] as *const V_Any,
                __size_: 3,
            },
        )
        .base
    }
}

pub const WasmLoweringReducer_8b4a_ReduceStringPrepareForGetCodeUnit_kIsDirectStringTag: i32 = 0;

pub const WasmLoweringReducer_3ac1_ReduceStringPrepareForGetCodeUnit_kIsDirectStringTag: i32 = 0;

pub type WasmLoweringReducer_8b4a_GlobalMode = i32;
pub mod wasm_lowering_reducer_8b4a_global_mode {
    pub const kLoad: i32 = 0;
    pub const kStore: i32 = 1;
}

pub type WasmLoweringReducer_3ac1_GlobalMode = i32;
pub mod wasm_lowering_reducer_3ac1_global_mode {
    pub const kLoad: i32 = 0;
    pub const kStore: i32 = 1;
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn RepresentationFor(this: *mut Self, type_: ValueType, is_signed: bool) -> MemoryRepresentation {
        match type_.base.kind() {
            kI8 => return if is_signed { MemoryRepresentation::Int8() } else { MemoryRepresentation::Uint8() },
            kI16 => return if is_signed { MemoryRepresentation::Int16() } else { MemoryRepresentation::Uint16() },
            kI32 => return if is_signed { MemoryRepresentation::Int32() } else { MemoryRepresentation::Uint32() },
            kI64 => return if is_signed { MemoryRepresentation::Int64() } else { MemoryRepresentation::Uint64() },
            kF16 => return MemoryRepresentation::Float16(),
            kF32 => return MemoryRepresentation::Float32(),
            kF64 => return MemoryRepresentation::Float64(),
            kS128 => return MemoryRepresentation::Simd128(),
            kRef | kRefNull => return MemoryRepresentation::AnyTagged(),
            kVoid | kTop | kBottom => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn RepresentationFor(this: *mut Self, type_: ValueType, is_signed: bool) -> MemoryRepresentation {
        match type_.base.kind() {
            kI8 => return if is_signed { MemoryRepresentation::Int8() } else { MemoryRepresentation::Uint8() },
            kI16 => return if is_signed { MemoryRepresentation::Int16() } else { MemoryRepresentation::Uint16() },
            kI32 => return if is_signed { MemoryRepresentation::Int32() } else { MemoryRepresentation::Uint32() },
            kI64 => return if is_signed { MemoryRepresentation::Int64() } else { MemoryRepresentation::Uint64() },
            kF16 => return MemoryRepresentation::Float16(),
            kF32 => return MemoryRepresentation::Float32(),
            kF64 => return MemoryRepresentation::Float64(),
            kS128 => return MemoryRepresentation::Simd128(),
            kRef | kRefNull => return MemoryRepresentation::AnyTagged(),
            kVoid | kTop | kBottom => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ObjectIsUnshared(this: *mut Self, object: V_HeapObject) -> V_Word32 {
        let flags = AssemblerOpInterface_8e3a::LoadPageFlags(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            object,
        );
        let is_shared = AssemblerOpInterface_8e3a::WordPtrBitwiseAnd(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConstOrV_Word64_usize::new_Word64(flags),
            ConstOrV_Word64_usize::new(MemoryChunk::IN_WRITABLE_SHARED_SPACE),
        );
        AssemblerOpInterface_8e3a::WordPtrEqual(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConstOrV_Word64_usize::new_Word64(is_shared),
            ConstOrV_Word64_usize::new(0),
        )
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ObjectIsUnshared(this: *mut Self, object: V_HeapObject) -> V_Word32 {
        let flags = AssemblerOpInterface_3260::LoadPageFlags(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            object,
        );
        let is_shared = AssemblerOpInterface_3260::WordPtrBitwiseAnd(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word64_usize::new_Word64(flags),
            ConstOrV_Word64_usize::new(MemoryChunk::IN_WRITABLE_SHARED_SPACE),
        );
        AssemblerOpInterface_3260::WordPtrEqual(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word64_usize::new_Word64(is_shared),
            ConstOrV_Word64_usize::new(0),
        )
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn RejectSharedWasmObjectsIfUnshared(
        this: *mut Self,
        object: V_HeapObject,
        config: WasmTypeCheckConfig,
        result_label: *mut Label_Word32,
    ) {
        if !(*v8_flags.p()).wasm_shared.to_bool()
            || *SharedFlag::to_bool_ref(&config.to.base.is_shared())
            || *SharedFlag::to_bool_ref(&config.from.base.is_shared())
            || !config.from.base.is_reference_to(generic_kind::kAny)
        {
            return;
        }
        AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIfNot_Label_Word32(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConditionWithHint::new(Self::ObjectIsUnshared(this, object), branch_hint::kTrue),
            result_label,
            &tuple_ConstOrV_Word32_u32::new_V_Word32_0(AssemblerOpInterface_8e3a::Word32Constant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                0,
            )),
        );
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn RejectSharedWasmObjectsIfUnshared(
        this: *mut Self,
        object: V_HeapObject,
        config: WasmTypeCheckConfig,
        result_label: *mut Label_Word32,
    ) {
        if !(*v8_flags.p()).wasm_shared.to_bool()
            || *SharedFlag::to_bool_ref(&config.to.base.is_shared())
            || *SharedFlag::to_bool_ref(&config.from.base.is_shared())
            || !config.from.base.is_reference_to(generic_kind::kAny)
        {
            return;
        }
        AssemblerOpInterface_3260::ControlFlowHelper_GotoIfNot_Label_Word32(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(Self::ObjectIsUnshared(this, object), branch_hint::kTrue),
            result_label,
            &tuple_ConstOrV_Word32_u32::new_V_Word32_0(AssemblerOpInterface_3260::Word32Constant(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                0,
            )),
        );
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceWasmTypeCheckAbstract(
        this: *mut Self,
        object: V_Object,
        config: WasmTypeCheckConfig,
    ) -> V_Word32 {
        let object_can_be_i31: bool =
            config.from.base.can_be_i31() || config.from.base.is_reference_to(generic_kind::kExtern);
        // anyref may contain shared objects. However, since we reject shared
        // objects before accessing object fields in that case, we can just pass
        // `config.from.is_shared()` as `shared_base`.
        let shared_base = SharedFlag::base_new_bool_ref_758fd(
            (*v8_flags.p()).wasm_shared.to_bool() && *SharedFlag::to_bool_ref(&config.from.base.is_shared()),
        );
        let mut result = V_Word32::new();
        rt::local!(end_label, Label_Word32);
        Label_Word32::ctor_b15a(
            end_label,
            Self::Asm(this),
            LabelBase_0_Word32::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _end_label = rt::guard(end_label);
        let to_kind: GenericKind = config.to.base.generic_kind();
        'once: {
            // The none-types only perform a null check. They need no control flow.
            if IsNullKind(to_kind) {
                result = AssemblerOpInterface_8e3a::IsNull(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    object,
                    config.from,
                );
                break 'once;
            }
            let only_needs_not_smi_check: bool = !config.to.base.can_be_i31()
                && IsHeapSubtypeOf(config.from.AsNonI31().heap_type(), config.to.heap_type(), (*this).module_);
            // Null checks performed by any other type check need control flow. We can
            // skip the null check if success is determined by a Smi check.
            if config.from.base.is_nullable()
                && !kWasmRefI31.base.op_eq(config.to)
                && !(only_needs_not_smi_check && config.to.base.is_nullable())
            {
                let kResult: i32 = if config.to.base.is_nullable() { 1 } else { 0 };
                AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_8e3a::IsNull(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            object,
                            config.from,
                        ),
                        branch_hint::kFalse,
                    ),
                    end_label,
                    &tuple_ConstOrV_Word32_u32::new_V_Word32_0(AssemblerOpInterface_8e3a::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        kResult,
                    )),
                );
            }
            // i31 is special in that the Smi check is the last thing to do.
            if to_kind == generic_kind::kI31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                result = if object_can_be_i31 {
                    AssemblerOpInterface_8e3a::IsSmi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        object,
                    )
                } else {
                    AssemblerOpInterface_8e3a::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        0,
                    )
                };
                break 'once;
            }
            if only_needs_not_smi_check {
                result = if object_can_be_i31 {
                    AssemblerOpInterface_8e3a::Word32Equal(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::IsSmi(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            object,
                        )),
                        ConstOrV_Word32_u32::new(0),
                    )
                } else {
                    AssemblerOpInterface_8e3a::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        1,
                    )
                };
                break 'once;
            }
            if object_can_be_i31 {
                AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_8e3a::IsSmi(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            object,
                        ),
                        branch_hint::kFalse,
                    ),
                    end_label,
                    &tuple_ConstOrV_Word32_u32::new_i32_0(if config.to.base.can_be_i31() { 1 } else { 0 }),
                );
            }
            if to_kind == generic_kind::kEq {
                Self::RejectSharedWasmObjectsIfUnshared(this, V_HeapObject::Cast_Object(object), config, end_label);
                // TODO(jkummerow): Here and elsewhere in this file, use
                // {LoadImmutableMapField} whenever the input is guaranteed to be a
                // Wasm object (i.e. not a string).
                Self::RejectNonWasmObject(
                    this,
                    AssemblerOpInterface_8e3a::LoadMapField(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        V_Object::new_HeapObject(V_HeapObject::Cast_Object(object)),
                        SharedFlag::base_new_bool_ref_758fd(false),
                    ),
                    end_label,
                );
                AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    end_label,
                    &tuple_ConstOrV_Word32_u32::new_i32_0(1),
                );
                break 'once;
            }
            if to_kind == generic_kind::kArray {
                Self::RejectSharedWasmObjectsIfUnshared(this, V_HeapObject::Cast_Object(object), config, end_label);
                result = AssemblerOpInterface_8e3a::HasInstanceType(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    object,
                    instance_types::WASM_ARRAY_TYPE,
                    shared_base,
                );
                break 'once;
            }
            if to_kind == generic_kind::kStruct {
                Self::RejectSharedWasmObjectsIfUnshared(this, V_HeapObject::Cast_Object(object), config, end_label);
                AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_8e3a::HasInstanceType(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            object,
                            instance_types::WASM_STRUCT_TYPE,
                            shared_base,
                        ),
                        branch_hint::kTrue,
                    ),
                    end_label,
                    &tuple_ConstOrV_Word32_u32::new_i32_0(1),
                );
                // Only the first access to an object needs to set the right
                // right {shared_base} as long as that's only used for TSan, but let's
                // be consistent and future-proof.
                result = AssemblerOpInterface_8e3a::HasInstanceType(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    object,
                    instance_types::WASM_CUSTOM_MAP_TYPE,
                    shared_base,
                );
                break 'once;
            }
            if to_kind == generic_kind::kString || to_kind == generic_kind::kExternString {
                // TODO(manoskouk): Refine `shared_base` if needed.
                let instance_type = AssemblerOpInterface_8e3a::LoadInstanceTypeField(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    AssemblerOpInterface_8e3a::LoadMapField(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        object,
                        shared_base,
                    ),
                );
                result = AssemblerOpInterface_8e3a::Uint32LessThan(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(instance_type),
                    ConstOrV_Word32_u32::new(instance_types::FIRST_NONSTRING_TYPE as u32),
                );
                break 'once;
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_Label_Word32(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            end_label,
            &tuple_ConstOrV_Word32_u32::new_V_Word32_ref_0(result),
        );
        let mut parts = AssemblerOpInterface_8e3a::ControlFlowHelper_Bind_Label_Word32(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            end_label,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_912: *mut bool = get_0_bool_V_Word32(&raw mut parts);
        let final_result: *mut V_Word32 = get_1_bool_V_Word32(&raw mut parts);
        *final_result
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceWasmTypeCheckAbstract(
        this: *mut Self,
        object: V_Object,
        config: WasmTypeCheckConfig,
    ) -> V_Word32 {
        let object_can_be_i31: bool =
            config.from.base.can_be_i31() || config.from.base.is_reference_to(generic_kind::kExtern);
        // anyref may contain shared objects. However, since we reject shared
        // objects before accessing object fields in that case, we can just pass
        // `config.from.is_shared()` as `shared_base`.
        let shared_base = SharedFlag::base_new_bool_ref_758fd(
            (*v8_flags.p()).wasm_shared.to_bool() && *SharedFlag::to_bool_ref(&config.from.base.is_shared()),
        );
        let mut result = V_Word32::new();
        rt::local!(end_label, Label_Word32);
        Label_Word32::ctor_b79a(
            end_label,
            Self::Asm(this),
            LabelBase_0_Word32::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _end_label = rt::guard(end_label);
        let to_kind: GenericKind = config.to.base.generic_kind();
        'once: {
            // The none-types only perform a null check. They need no control flow.
            if IsNullKind(to_kind) {
                result = AssemblerOpInterface_3260::IsNull(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    object,
                    config.from,
                );
                break 'once;
            }
            let only_needs_not_smi_check: bool = !config.to.base.can_be_i31()
                && IsHeapSubtypeOf(config.from.AsNonI31().heap_type(), config.to.heap_type(), (*this).module_);
            // Null checks performed by any other type check need control flow. We can
            // skip the null check if success is determined by a Smi check.
            if config.from.base.is_nullable()
                && !kWasmRefI31.base.op_eq(config.to)
                && !(only_needs_not_smi_check && config.to.base.is_nullable())
            {
                let kResult: i32 = if config.to.base.is_nullable() { 1 } else { 0 };
                AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label_Word32(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_3260::IsNull(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            object,
                            config.from,
                        ),
                        branch_hint::kFalse,
                    ),
                    end_label,
                    &tuple_ConstOrV_Word32_u32::new_V_Word32_0(AssemblerOpInterface_3260::Word32Constant(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        kResult,
                    )),
                );
            }
            // i31 is special in that the Smi check is the last thing to do.
            if to_kind == generic_kind::kI31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                result = if object_can_be_i31 {
                    AssemblerOpInterface_3260::IsSmi(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        object,
                    )
                } else {
                    AssemblerOpInterface_3260::Word32Constant(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0,
                    )
                };
                break 'once;
            }
            if only_needs_not_smi_check {
                result = if object_can_be_i31 {
                    AssemblerOpInterface_3260::Word32Equal(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::IsSmi(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            object,
                        )),
                        ConstOrV_Word32_u32::new(0),
                    )
                } else {
                    AssemblerOpInterface_3260::Word32Constant(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        1,
                    )
                };
                break 'once;
            }
            if object_can_be_i31 {
                AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label_Word32(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_3260::IsSmi(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            object,
                        ),
                        branch_hint::kFalse,
                    ),
                    end_label,
                    &tuple_ConstOrV_Word32_u32::new_i32_0(if config.to.base.can_be_i31() { 1 } else { 0 }),
                );
            }
            if to_kind == generic_kind::kEq {
                Self::RejectSharedWasmObjectsIfUnshared(this, V_HeapObject::Cast_Object(object), config, end_label);
                // TODO(jkummerow): Here and elsewhere in this file, use
                // {LoadImmutableMapField} whenever the input is guaranteed to be a
                // Wasm object (i.e. not a string).
                Self::RejectNonWasmObject(
                    this,
                    AssemblerOpInterface_3260::LoadMapField(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_Object::new_HeapObject(V_HeapObject::Cast_Object(object)),
                        SharedFlag::base_new_bool_ref_758fd(false),
                    ),
                    end_label,
                );
                AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_Word32(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    end_label,
                    &tuple_ConstOrV_Word32_u32::new_i32_0(1),
                );
                break 'once;
            }
            if to_kind == generic_kind::kArray {
                Self::RejectSharedWasmObjectsIfUnshared(this, V_HeapObject::Cast_Object(object), config, end_label);
                result = AssemblerOpInterface_3260::HasInstanceType(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    object,
                    instance_types::WASM_ARRAY_TYPE,
                    shared_base,
                );
                break 'once;
            }
            if to_kind == generic_kind::kStruct {
                Self::RejectSharedWasmObjectsIfUnshared(this, V_HeapObject::Cast_Object(object), config, end_label);
                AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label_Word32(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_3260::HasInstanceType(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            object,
                            instance_types::WASM_STRUCT_TYPE,
                            shared_base,
                        ),
                        branch_hint::kTrue,
                    ),
                    end_label,
                    &tuple_ConstOrV_Word32_u32::new_i32_0(1),
                );
                // Only the first access to an object needs to set the right
                // right {shared_base} as long as that's only used for TSan, but let's
                // be consistent and future-proof.
                result = AssemblerOpInterface_3260::HasInstanceType(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    object,
                    instance_types::WASM_CUSTOM_MAP_TYPE,
                    shared_base,
                );
                break 'once;
            }
            if to_kind == generic_kind::kString || to_kind == generic_kind::kExternString {
                // TODO(manoskouk): Refine `shared_base` if needed.
                let instance_type = AssemblerOpInterface_3260::LoadInstanceTypeField(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_3260::LoadMapField(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        object,
                        shared_base,
                    ),
                );
                result = AssemblerOpInterface_3260::Uint32LessThan(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(instance_type),
                    ConstOrV_Word32_u32::new(instance_types::FIRST_NONSTRING_TYPE as u32),
                );
                break 'once;
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_Word32(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end_label,
            &tuple_ConstOrV_Word32_u32::new_V_Word32_ref_0(result),
        );
        let mut parts = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label_Word32(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end_label,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_912: *mut bool = get_0_bool_V_Word32(&raw mut parts);
        let final_result: *mut V_Word32 = get_1_bool_V_Word32(&raw mut parts);
        *final_result
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn TrapOnSharedWasmObjectsIfUnshared(
        this: *mut Self,
        object: V_HeapObject,
        config: WasmTypeCheckConfig,
        frame_state: OptionalV_EagerFrameState,
    ) {
        if !(*v8_flags.p()).wasm_shared.to_bool()
            || *SharedFlag::to_bool_ref(&config.to.base.is_shared())
            || *SharedFlag::to_bool_ref(&config.from.base.is_shared())
            || !config.from.base.is_reference_to(generic_kind::kAny)
        {
            return;
        }
        AssemblerOpInterface_8e3a::TrapIfNot_OptionalV_EagerFrameState(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConstOrV_Word32_u32::new_Word32(Self::ObjectIsUnshared(this, object)),
            frame_state,
            trap_id::kTrapIllegalCast,
        );
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn TrapOnSharedWasmObjectsIfUnshared(
        this: *mut Self,
        object: V_HeapObject,
        config: WasmTypeCheckConfig,
        frame_state: OptionalV_EagerFrameState,
    ) {
        if !(*v8_flags.p()).wasm_shared.to_bool()
            || *SharedFlag::to_bool_ref(&config.to.base.is_shared())
            || *SharedFlag::to_bool_ref(&config.from.base.is_shared())
            || !config.from.base.is_reference_to(generic_kind::kAny)
        {
            return;
        }
        AssemblerOpInterface_3260::TrapIfNot_OptionalV_EagerFrameState(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(Self::ObjectIsUnshared(this, object)),
            frame_state,
            trap_id::kTrapIllegalCast,
        );
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceWasmTypeCastAbstract(
        this: *mut Self,
        object: V_Object,
        frame_state: OptionalV_EagerFrameState,
        config: WasmTypeCheckConfig,
    ) -> V_Object {
        let object_can_be_i31: bool =
            config.from.base.can_be_i31() || config.from.base.is_reference_to(generic_kind::kExtern);
        // anyref may contain shared objects. However, since we reject shared
        // objects before accessing object fields in that case, we can just pass
        // `config.from.is_shared()` as `shared_base`.
        let shared_base = SharedFlag::base_new_bool_ref_758fd(
            (*v8_flags.p()).wasm_shared.to_bool() && *SharedFlag::to_bool_ref(&config.from.base.is_shared()),
        );
        rt::local!(end_label, Label);
        Label::ctor_dd16(end_label, Self::Asm(this), LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
        let _end_label = rt::guard(end_label);
        let to_kind: GenericKind = config.to.base.generic_kind();
        'once: {
            // The none-types only perform a null check.
            if IsNullKind(to_kind) {
                AssemblerOpInterface_8e3a::TrapIfNot_OptionalV_EagerFrameState(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::IsNull(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        object,
                        config.from,
                    )),
                    frame_state,
                    trap_id::kTrapIllegalCast,
                );
                break 'once;
            }
            let only_needs_not_smi_check: bool = !config.to.base.can_be_i31()
                && IsHeapSubtypeOf(config.from.AsNonI31().heap_type(), config.to.heap_type(), (*this).module_);
            // Null checks performed by any other type cast can only be skipped if
            // a Smi check is the only operation we'll need.
            if config.from.base.is_nullable()
                && !kWasmRefI31.base.op_eq(config.to)
                && !(only_needs_not_smi_check && config.to.base.is_nullable())
            {
                let is_null = AssemblerOpInterface_8e3a::IsNull(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    object,
                    config.from,
                );
                if config.to.base.is_nullable() {
                    AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        ConditionWithHint::new(is_null, branch_hint::kFalse),
                        end_label,
                        rt::zeroed!(tuple),
                    );
                } else if !(*v8_flags.p()).wasm_skip_null_checks.to_bool() {
                    AssemblerOpInterface_8e3a::TrapIf_OptionalV_EagerFrameState(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_Word32(is_null),
                        frame_state,
                        trap_id::kTrapIllegalCast,
                    );
                }
            }
            if to_kind == generic_kind::kI31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                let success: V_Word32 = if object_can_be_i31 {
                    AssemblerOpInterface_8e3a::IsSmi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        object,
                    )
                } else {
                    AssemblerOpInterface_8e3a::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        0,
                    )
                };
                AssemblerOpInterface_8e3a::TrapIfNot_OptionalV_EagerFrameState(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(success),
                    frame_state,
                    trap_id::kTrapIllegalCast,
                );
                break 'once;
            }
            if only_needs_not_smi_check {
                if object_can_be_i31 {
                    AssemblerOpInterface_8e3a::TrapIf_OptionalV_EagerFrameState(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::IsSmi(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            object,
                        )),
                        frame_state,
                        trap_id::kTrapIllegalCast,
                    );
                }
                break 'once;
            }
            if object_can_be_i31 {
                if config.to.base.can_be_i31() {
                    AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_8e3a::IsSmi(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_f667
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                object,
                            ),
                            branch_hint::kFalse,
                        ),
                        end_label,
                        rt::zeroed!(tuple),
                    );
                } else {
                    AssemblerOpInterface_8e3a::TrapIf_OptionalV_EagerFrameState(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::IsSmi(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            object,
                        )),
                        frame_state,
                        trap_id::kTrapIllegalCast,
                    );
                }
            }
            if to_kind == generic_kind::kEq {
                Self::TrapOnSharedWasmObjectsIfUnshared(this, V_HeapObject::Cast_Object(object), config, frame_state);
                Self::TrapOnNonWasmObject(
                    this,
                    AssemblerOpInterface_8e3a::LoadMapField(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        V_Object::new_HeapObject(V_HeapObject::Cast_Object(object)),
                        shared_base,
                    ),
                    frame_state,
                );
                break 'once;
            }
            if to_kind == generic_kind::kArray {
                Self::TrapOnSharedWasmObjectsIfUnshared(this, V_HeapObject::Cast_Object(object), config, frame_state);
                AssemblerOpInterface_8e3a::TrapIfNot_OptionalV_EagerFrameState(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::HasInstanceType(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        object,
                        instance_types::WASM_ARRAY_TYPE,
                        shared_base,
                    )),
                    frame_state,
                    trap_id::kTrapIllegalCast,
                );
                break 'once;
            }
            if to_kind == generic_kind::kStruct {
                Self::TrapOnSharedWasmObjectsIfUnshared(this, V_HeapObject::Cast_Object(object), config, frame_state);
                rt::local!(fallthrough, Label);
                Label::ctor_dd16(fallthrough, Self::Asm(this), LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
                let _fallthrough = rt::guard(fallthrough);
                AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_8e3a::HasInstanceType(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            object,
                            instance_types::WASM_STRUCT_TYPE,
                            shared_base,
                        ),
                        branch_hint::kTrue,
                    ),
                    fallthrough,
                    rt::zeroed!(tuple),
                );
                AssemblerOpInterface_8e3a::TrapIfNot_OptionalV_EagerFrameState(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::HasInstanceType(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        object,
                        instance_types::WASM_CUSTOM_MAP_TYPE,
                        shared_base,
                    )),
                    frame_state,
                    trap_id::kTrapIllegalCast,
                );
                AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_Label(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    fallthrough,
                    rt::zeroed!(tuple),
                );
                let mut parts = AssemblerOpInterface_8e3a::ControlFlowHelper_Bind_Label(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    fallthrough,
                    SourceLocation::CurrentIfDebug(),
                );
                let is_bound_1017: *mut bool = get_0_bool_1102(&raw mut parts);
                break 'once;
            }
            if to_kind == generic_kind::kString || to_kind == generic_kind::kExternString {
                // TODO(manoskouk): Refine `shared_base` if needed.
                let instance_type = AssemblerOpInterface_8e3a::LoadInstanceTypeField(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    AssemblerOpInterface_8e3a::LoadMapField(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        object,
                        shared_base,
                    ),
                );
                AssemblerOpInterface_8e3a::TrapIfNot_OptionalV_EagerFrameState(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::Uint32LessThan(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_Word32(instance_type),
                        ConstOrV_Word32_u32::new(instance_types::FIRST_NONSTRING_TYPE as u32),
                    )),
                    frame_state,
                    trap_id::kTrapIllegalCast,
                );
                break 'once;
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_Label(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            end_label,
            rt::zeroed!(tuple),
        );
        let mut parts_2 = AssemblerOpInterface_8e3a::ControlFlowHelper_Bind_Label(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            end_label,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_1033: *mut bool = get_0_bool_1102(&raw mut parts_2);
        object
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceWasmTypeCastAbstract(
        this: *mut Self,
        object: V_Object,
        frame_state: OptionalV_EagerFrameState,
        config: WasmTypeCheckConfig,
    ) -> V_Object {
        let object_can_be_i31: bool =
            config.from.base.can_be_i31() || config.from.base.is_reference_to(generic_kind::kExtern);
        // anyref may contain shared objects. However, since we reject shared
        // objects before accessing object fields in that case, we can just pass
        // `config.from.is_shared()` as `shared_base`.
        let shared_base = SharedFlag::base_new_bool_ref_758fd(
            (*v8_flags.p()).wasm_shared.to_bool() && *SharedFlag::to_bool_ref(&config.from.base.is_shared()),
        );
        rt::local!(end_label, Label);
        Label::ctor_5bb9(end_label, Self::Asm(this), LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
        let _end_label = rt::guard(end_label);
        let to_kind: GenericKind = config.to.base.generic_kind();
        'once: {
            // The none-types only perform a null check.
            if IsNullKind(to_kind) {
                AssemblerOpInterface_3260::TrapIfNot_OptionalV_EagerFrameState(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::IsNull(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        object,
                        config.from,
                    )),
                    frame_state,
                    trap_id::kTrapIllegalCast,
                );
                break 'once;
            }
            let only_needs_not_smi_check: bool = !config.to.base.can_be_i31()
                && IsHeapSubtypeOf(config.from.AsNonI31().heap_type(), config.to.heap_type(), (*this).module_);
            // Null checks performed by any other type cast can only be skipped if
            // a Smi check is the only operation we'll need.
            if config.from.base.is_nullable()
                && !kWasmRefI31.base.op_eq(config.to)
                && !(only_needs_not_smi_check && config.to.base.is_nullable())
            {
                let is_null = AssemblerOpInterface_3260::IsNull(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    object,
                    config.from,
                );
                if config.to.base.is_nullable() {
                    AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(is_null, branch_hint::kFalse),
                        end_label,
                        rt::zeroed!(tuple),
                    );
                } else if !(*v8_flags.p()).wasm_skip_null_checks.to_bool() {
                    AssemblerOpInterface_3260::TrapIf_OptionalV_EagerFrameState(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(is_null),
                        frame_state,
                        trap_id::kTrapIllegalCast,
                    );
                }
            }
            if to_kind == generic_kind::kI31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                let success: V_Word32 = if object_can_be_i31 {
                    AssemblerOpInterface_3260::IsSmi(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        object,
                    )
                } else {
                    AssemblerOpInterface_3260::Word32Constant(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0,
                    )
                };
                AssemblerOpInterface_3260::TrapIfNot_OptionalV_EagerFrameState(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(success),
                    frame_state,
                    trap_id::kTrapIllegalCast,
                );
                break 'once;
            }
            if only_needs_not_smi_check {
                if object_can_be_i31 {
                    AssemblerOpInterface_3260::TrapIf_OptionalV_EagerFrameState(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::IsSmi(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            object,
                        )),
                        frame_state,
                        trap_id::kTrapIllegalCast,
                    );
                }
                break 'once;
            }
            if object_can_be_i31 {
                if config.to.base.can_be_i31() {
                    AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_3260::IsSmi(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                object,
                            ),
                            branch_hint::kFalse,
                        ),
                        end_label,
                        rt::zeroed!(tuple),
                    );
                } else {
                    AssemblerOpInterface_3260::TrapIf_OptionalV_EagerFrameState(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::IsSmi(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            object,
                        )),
                        frame_state,
                        trap_id::kTrapIllegalCast,
                    );
                }
            }
            if to_kind == generic_kind::kEq {
                Self::TrapOnSharedWasmObjectsIfUnshared(this, V_HeapObject::Cast_Object(object), config, frame_state);
                Self::TrapOnNonWasmObject(
                    this,
                    AssemblerOpInterface_3260::LoadMapField(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_Object::new_HeapObject(V_HeapObject::Cast_Object(object)),
                        shared_base,
                    ),
                    frame_state,
                );
                break 'once;
            }
            if to_kind == generic_kind::kArray {
                Self::TrapOnSharedWasmObjectsIfUnshared(this, V_HeapObject::Cast_Object(object), config, frame_state);
                AssemblerOpInterface_3260::TrapIfNot_OptionalV_EagerFrameState(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::HasInstanceType(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        object,
                        instance_types::WASM_ARRAY_TYPE,
                        shared_base,
                    )),
                    frame_state,
                    trap_id::kTrapIllegalCast,
                );
                break 'once;
            }
            if to_kind == generic_kind::kStruct {
                Self::TrapOnSharedWasmObjectsIfUnshared(this, V_HeapObject::Cast_Object(object), config, frame_state);
                rt::local!(fallthrough, Label);
                Label::ctor_5bb9(fallthrough, Self::Asm(this), LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
                let _fallthrough = rt::guard(fallthrough);
                AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_3260::HasInstanceType(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            object,
                            instance_types::WASM_STRUCT_TYPE,
                            shared_base,
                        ),
                        branch_hint::kTrue,
                    ),
                    fallthrough,
                    rt::zeroed!(tuple),
                );
                AssemblerOpInterface_3260::TrapIfNot_OptionalV_EagerFrameState(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::HasInstanceType(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        object,
                        instance_types::WASM_CUSTOM_MAP_TYPE,
                        shared_base,
                    )),
                    frame_state,
                    trap_id::kTrapIllegalCast,
                );
                AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    fallthrough,
                    rt::zeroed!(tuple),
                );
                let mut parts = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    fallthrough,
                    SourceLocation::CurrentIfDebug(),
                );
                let is_bound_1017: *mut bool = get_0_bool_1102(&raw mut parts);
                break 'once;
            }
            if to_kind == generic_kind::kString || to_kind == generic_kind::kExternString {
                // TODO(manoskouk): Refine `shared_base` if needed.
                let instance_type = AssemblerOpInterface_3260::LoadInstanceTypeField(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_3260::LoadMapField(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        object,
                        shared_base,
                    ),
                );
                AssemblerOpInterface_3260::TrapIfNot_OptionalV_EagerFrameState(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::Uint32LessThan(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(instance_type),
                        ConstOrV_Word32_u32::new(instance_types::FIRST_NONSTRING_TYPE as u32),
                    )),
                    frame_state,
                    trap_id::kTrapIllegalCast,
                );
                break 'once;
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end_label,
            rt::zeroed!(tuple),
        );
        let mut parts_2 = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end_label,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_1033: *mut bool = get_0_bool_1102(&raw mut parts_2);
        object
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn LoadImmediateSuperRTT(this: *mut Self, map: V_Map) -> V_Object {
        V_Object::new_OpIndex(AssemblerOpInterface_8e3a::Load(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            map.base,
            LoadOp_Kind::TaggedBase().Immutable(),
            MemoryRepresentation::TaggedPointer(),
            offset_of!(Map, dependent_code_) as i32,
        ))
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn LoadImmediateSuperRTT(this: *mut Self, map: V_Map) -> V_Object {
        V_Object::new_OpIndex(AssemblerOpInterface_3260::Load(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            map.base,
            LoadOp_Kind::TaggedBase().Immutable(),
            MemoryRepresentation::TaggedPointer(),
            offset_of!(Map, dependent_code_) as i32,
        ))
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceWasmTypeCastRtt(
        this: *mut Self,
        object: V_Object,
        rtt: OptionalV_Map,
        frame_state: OptionalV_EagerFrameState,
        config: WasmTypeCheckConfig,
    ) -> V_Object {
        rt::local!(end_label, Label);
        Label::ctor_dd16(end_label, Self::Asm(this), LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
        let _end_label = rt::guard(end_label);
        // TODO(jkummerow): Consider using a trapping map load instead of the null
        // check, and adjusting its message to be "illegal cast" instead of "null
        // deref".
        Self::turboshaft_EmitWasmTypeCheckRtt_Lambda_Lambda_V_Object_V_Map_WasmTypeCheckConfig_bool_Lambda__c9517(
            this,
            object,
            rtt.value(),
            config,
            (*v8_flags.p()).wasm_skip_null_checks.to_bool(),
            WasmLoweringReducer_8b4a_ReduceWasmTypeCastRtt_Lambda_1053 { this_: this, frame_state, end_label },
            WasmLoweringReducer_8b4a_ReduceWasmTypeCastRtt_Lambda_1069 { this_: this, frame_state, end_label },
        );
        let mut parts = AssemblerOpInterface_8e3a::ControlFlowHelper_Bind_Label(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            end_label,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_1073: *mut bool = get_0_bool_1102(&raw mut parts);
        object
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceWasmTypeCastRtt(
        this: *mut Self,
        object: V_Object,
        rtt: OptionalV_Map,
        frame_state: OptionalV_EagerFrameState,
        config: WasmTypeCheckConfig,
    ) -> V_Object {
        rt::local!(end_label, Label);
        Label::ctor_5bb9(end_label, Self::Asm(this), LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
        let _end_label = rt::guard(end_label);
        // TODO(jkummerow): Consider using a trapping map load instead of the null
        // check, and adjusting its message to be "illegal cast" instead of "null
        // deref".
        Self::turboshaft_EmitWasmTypeCheckRtt_Lambda_Lambda_V_Object_V_Map_WasmTypeCheckConfig_bool_Lambda__99af8(
            this,
            object,
            rtt.value(),
            config,
            (*v8_flags.p()).wasm_skip_null_checks.to_bool(),
            WasmLoweringReducer_3ac1_ReduceWasmTypeCastRtt_Lambda_1053 { this_: this, frame_state, end_label },
            WasmLoweringReducer_3ac1_ReduceWasmTypeCastRtt_Lambda_1069 { this_: this, frame_state, end_label },
        );
        let mut parts = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end_label,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_1073: *mut bool = get_0_bool_1102(&raw mut parts);
        object
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_8b4a_ReduceWasmTypeCastRtt_Lambda_1053 {
    pub this_: *mut WasmLoweringReducer_8b4a,
    pub frame_state: OptionalV_EagerFrameState,
    pub end_label: *mut Label,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_3ac1_ReduceWasmTypeCastRtt_Lambda_1053 {
    pub this_: *mut WasmLoweringReducer_3ac1,
    pub frame_state: OptionalV_EagerFrameState,
    pub end_label: *mut Label,
}

impl WasmLoweringReducer_8b4a_ReduceWasmTypeCastRtt_Lambda_1053 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: WasmLoweringReducer_8b4a_EarlyExitConfig,
    ) {
        if early_exit.result_value {
            if early_exit.negated {
                AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIfNot_Label(
                    &raw mut (*WasmLoweringReducer_8b4a::Asm((*this).this_))
                        .base_GraphVisitor_f667
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    condition,
                    (*this).end_label,
                    rt::zeroed!(tuple),
                );
            } else {
                AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label(
                    &raw mut (*WasmLoweringReducer_8b4a::Asm((*this).this_))
                        .base_GraphVisitor_f667
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    condition,
                    (*this).end_label,
                    rt::zeroed!(tuple),
                );
            }
        } else if early_exit.negated {
            AssemblerOpInterface_8e3a::TrapIfNot_OptionalV_EagerFrameState(
                &raw mut (*WasmLoweringReducer_8b4a::Asm((*this).this_))
                    .base_GraphVisitor_f667
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(condition.condition()),
                (*this).frame_state,
                trap_id::kTrapIllegalCast,
            );
        } else {
            AssemblerOpInterface_8e3a::TrapIf_OptionalV_EagerFrameState(
                &raw mut (*WasmLoweringReducer_8b4a::Asm((*this).this_))
                    .base_GraphVisitor_f667
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(condition.condition()),
                (*this).frame_state,
                trap_id::kTrapIllegalCast,
            );
        }
    }
}

impl WasmLoweringReducer_3ac1_ReduceWasmTypeCastRtt_Lambda_1053 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: WasmLoweringReducer_3ac1_EarlyExitConfig,
    ) {
        if early_exit.result_value {
            if early_exit.negated {
                AssemblerOpInterface_3260::ControlFlowHelper_GotoIfNot_Label(
                    &raw mut (*WasmLoweringReducer_3ac1::Asm((*this).this_))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    condition,
                    (*this).end_label,
                    rt::zeroed!(tuple),
                );
            } else {
                AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label(
                    &raw mut (*WasmLoweringReducer_3ac1::Asm((*this).this_))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    condition,
                    (*this).end_label,
                    rt::zeroed!(tuple),
                );
            }
        } else if early_exit.negated {
            AssemblerOpInterface_3260::TrapIfNot_OptionalV_EagerFrameState(
                &raw mut (*WasmLoweringReducer_3ac1::Asm((*this).this_))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(condition.condition()),
                (*this).frame_state,
                trap_id::kTrapIllegalCast,
            );
        } else {
            AssemblerOpInterface_3260::TrapIf_OptionalV_EagerFrameState(
                &raw mut (*WasmLoweringReducer_3ac1::Asm((*this).this_))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(condition.condition()),
                (*this).frame_state,
                trap_id::kTrapIllegalCast,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_8b4a_ReduceWasmTypeCastRtt_Lambda_1069 {
    pub this_: *mut WasmLoweringReducer_8b4a,
    pub frame_state: OptionalV_EagerFrameState,
    pub end_label: *mut Label,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_3ac1_ReduceWasmTypeCastRtt_Lambda_1069 {
    pub this_: *mut WasmLoweringReducer_3ac1,
    pub frame_state: OptionalV_EagerFrameState,
    pub end_label: *mut Label,
}

impl WasmLoweringReducer_8b4a_ReduceWasmTypeCastRtt_Lambda_1069 {
    #[inline]
    pub unsafe fn call(this: *const Self, condition: V_Word32) {
        AssemblerOpInterface_8e3a::TrapIfNot_OptionalV_EagerFrameState(
            &raw mut (*WasmLoweringReducer_8b4a::Asm((*this).this_))
                .base_GraphVisitor_f667
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(condition),
            (*this).frame_state,
            trap_id::kTrapIllegalCast,
        );
        AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_Label(
            &raw mut (*WasmLoweringReducer_8b4a::Asm((*this).this_))
                .base_GraphVisitor_f667
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            (*this).end_label,
            rt::zeroed!(tuple),
        );
    }
}

impl WasmLoweringReducer_3ac1_ReduceWasmTypeCastRtt_Lambda_1069 {
    #[inline]
    pub unsafe fn call(this: *const Self, condition: V_Word32) {
        AssemblerOpInterface_3260::TrapIfNot_OptionalV_EagerFrameState(
            &raw mut (*WasmLoweringReducer_3ac1::Asm((*this).this_))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(condition),
            (*this).frame_state,
            trap_id::kTrapIllegalCast,
        );
        AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label(
            &raw mut (*WasmLoweringReducer_3ac1::Asm((*this).this_))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            (*this).end_label,
            rt::zeroed!(tuple),
        );
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ReduceWasmTypeCheckRtt(
        this: *mut Self,
        object: V_Object,
        rtt: OptionalV_Map,
        config: WasmTypeCheckConfig,
    ) -> V_Word32 {
        rt::local!(end_label, Label_Word32);
        Label_Word32::ctor_b15a(
            end_label,
            Self::Asm(this),
            LabelBase_0_Word32::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _end_label = rt::guard(end_label);
        Self::turboshaft_EmitWasmTypeCheckRtt_Lambda_Lambda_V_Object_V_Map_WasmTypeCheckConfig_bool_Lambda__0a135(
            this,
            object,
            rtt.value(),
            config,
            false,
            WasmLoweringReducer_8b4a_ReduceWasmTypeCheckRtt_Lambda_1083 { this_: this, end_label },
            WasmLoweringReducer_8b4a_ReduceWasmTypeCheckRtt_Lambda_1091 { this_: this, end_label },
        );
        let mut parts = AssemblerOpInterface_8e3a::ControlFlowHelper_Bind_Label_Word32(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            end_label,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_1094: *mut bool = get_0_bool_V_Word32(&raw mut parts);
        let result: *mut V_Word32 = get_1_bool_V_Word32(&raw mut parts);
        *result
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ReduceWasmTypeCheckRtt(
        this: *mut Self,
        object: V_Object,
        rtt: OptionalV_Map,
        config: WasmTypeCheckConfig,
    ) -> V_Word32 {
        rt::local!(end_label, Label_Word32);
        Label_Word32::ctor_b79a(
            end_label,
            Self::Asm(this),
            LabelBase_0_Word32::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _end_label = rt::guard(end_label);
        Self::turboshaft_EmitWasmTypeCheckRtt_Lambda_Lambda_V_Object_V_Map_WasmTypeCheckConfig_bool_Lambda__87081(
            this,
            object,
            rtt.value(),
            config,
            false,
            WasmLoweringReducer_3ac1_ReduceWasmTypeCheckRtt_Lambda_1083 { this_: this, end_label },
            WasmLoweringReducer_3ac1_ReduceWasmTypeCheckRtt_Lambda_1091 { this_: this, end_label },
        );
        let mut parts = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label_Word32(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end_label,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_1094: *mut bool = get_0_bool_V_Word32(&raw mut parts);
        let result: *mut V_Word32 = get_1_bool_V_Word32(&raw mut parts);
        *result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_8b4a_ReduceWasmTypeCheckRtt_Lambda_1083 {
    pub this_: *mut WasmLoweringReducer_8b4a,
    pub end_label: *mut Label_Word32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_3ac1_ReduceWasmTypeCheckRtt_Lambda_1083 {
    pub this_: *mut WasmLoweringReducer_3ac1,
    pub end_label: *mut Label_Word32,
}

impl WasmLoweringReducer_8b4a_ReduceWasmTypeCheckRtt_Lambda_1083 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: WasmLoweringReducer_8b4a_EarlyExitConfig,
    ) {
        if early_exit.negated {
            AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIfNot_Label_Word32(
                &raw mut (*WasmLoweringReducer_8b4a::Asm((*this).this_))
                    .base_GraphVisitor_f667
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                condition,
                (*this).end_label,
                &tuple_ConstOrV_Word32_u32::new_bool_ref_0(early_exit.result_value),
            );
        } else {
            AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIf_Label_Word32(
                &raw mut (*WasmLoweringReducer_8b4a::Asm((*this).this_))
                    .base_GraphVisitor_f667
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                condition,
                (*this).end_label,
                &tuple_ConstOrV_Word32_u32::new_bool_ref_0(early_exit.result_value),
            );
        }
    }
}

impl WasmLoweringReducer_3ac1_ReduceWasmTypeCheckRtt_Lambda_1083 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: WasmLoweringReducer_3ac1_EarlyExitConfig,
    ) {
        if early_exit.negated {
            AssemblerOpInterface_3260::ControlFlowHelper_GotoIfNot_Label_Word32(
                &raw mut (*WasmLoweringReducer_3ac1::Asm((*this).this_))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                condition,
                (*this).end_label,
                &tuple_ConstOrV_Word32_u32::new_bool_ref_0(early_exit.result_value),
            );
        } else {
            AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label_Word32(
                &raw mut (*WasmLoweringReducer_3ac1::Asm((*this).this_))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                condition,
                (*this).end_label,
                &tuple_ConstOrV_Word32_u32::new_bool_ref_0(early_exit.result_value),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_8b4a_ReduceWasmTypeCheckRtt_Lambda_1091 {
    pub this_: *mut WasmLoweringReducer_8b4a,
    pub end_label: *mut Label_Word32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_3ac1_ReduceWasmTypeCheckRtt_Lambda_1091 {
    pub this_: *mut WasmLoweringReducer_3ac1,
    pub end_label: *mut Label_Word32,
}

impl WasmLoweringReducer_8b4a_ReduceWasmTypeCheckRtt_Lambda_1091 {
    #[inline]
    pub unsafe fn call(this: *const Self, condition: V_Word32) {
        AssemblerOpInterface_8e3a::ControlFlowHelper_Goto_Label_Word32(
            &raw mut (*WasmLoweringReducer_8b4a::Asm((*this).this_))
                .base_GraphVisitor_f667
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            (*this).end_label,
            &tuple_ConstOrV_Word32_u32::new_V_Word32_ref_0(condition),
        );
    }
}

impl WasmLoweringReducer_3ac1_ReduceWasmTypeCheckRtt_Lambda_1091 {
    #[inline]
    pub unsafe fn call(this: *const Self, condition: V_Word32) {
        AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_Word32(
            &raw mut (*WasmLoweringReducer_3ac1::Asm((*this).this_))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            (*this).end_label,
            &tuple_ConstOrV_Word32_u32::new_V_Word32_ref_0(condition),
        );
    }
}

// An early exit of a type check: when its condition is true (or false, if
// {negated}), the result of the type check is {result_value}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_8b4a_EarlyExitConfig {
    pub negated: bool,
    pub result_value: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_3ac1_EarlyExitConfig {
    pub negated: bool,
    pub result_value: bool,
}

impl WasmLoweringReducer_8b4a {
    // Checks that {map} is the map of a Wasm object (one of the Wasm object
    // instance types, or a WasmCustomMap); otherwise, the type check fails: this
    // early exit is passed to {early_exit_handler} (see EmitWasmTypeCheckRtt).
    #[inline]
    pub unsafe fn turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_6ceb6(
        this: *mut Self,
        map: V_Map,
        early_exit_handler: *mut WasmLoweringReducer_8b4a_ReduceWasmTypeCastRtt_Lambda_1053,
    ) {
        let instance_type = AssemblerOpInterface_8e3a::LoadInstanceTypeField(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            map,
        );
        // We're going to test a range of WasmObject instance types with a single
        // unsigned comparison.
        let comparison_value = AssemblerOpInterface_8e3a::Word32Sub(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConstOrV_Word32_u32::new_Word32(instance_type),
            ConstOrV_Word32_u32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_8e3a_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_8e3a::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_8e3a::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_8e3a::Uint32LessThan(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_f667
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new(
                                    (instance_types::LAST_WASM_OBJECT_TYPE as i32
                                        - instance_types::FIRST_WASM_OBJECT_TYPE as i32)
                                        as u32,
                                ),
                                ConstOrV_Word32_u32::new_Word32(comparison_value),
                            ),
                            branch_hint::kFalse,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    WasmLoweringReducer_8b4a_ReduceWasmTypeCastRtt_Lambda_1053::call(
                        early_exit_handler,
                        ConditionWithHint::new(
                            AssemblerOpInterface_8e3a::Word32Equal(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_f667
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(comparison_value),
                                ConstOrV_Word32_u32::new(
                                    (instance_types::WASM_CUSTOM_MAP_TYPE as i32
                                        - instance_types::FIRST_WASM_OBJECT_TYPE as i32)
                                        as u32,
                                ),
                            ),
                            branch_hint::kTrue,
                        ),
                        WasmLoweringReducer_8b4a_EarlyExitConfig { negated: true, result_value: false },
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_8e3a::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_4907f(
        this: *mut Self,
        map: V_Map,
        early_exit_handler: *mut WasmLoweringReducer_8b4a_ReduceWasmTypeCheckRtt_Lambda_1083,
    ) {
        let instance_type = AssemblerOpInterface_8e3a::LoadInstanceTypeField(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            map,
        );
        // We're going to test a range of WasmObject instance types with a single
        // unsigned comparison.
        let comparison_value = AssemblerOpInterface_8e3a::Word32Sub(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConstOrV_Word32_u32::new_Word32(instance_type),
            ConstOrV_Word32_u32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_8e3a_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_8e3a::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_8e3a::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_8e3a::Uint32LessThan(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_f667
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new(
                                    (instance_types::LAST_WASM_OBJECT_TYPE as i32
                                        - instance_types::FIRST_WASM_OBJECT_TYPE as i32)
                                        as u32,
                                ),
                                ConstOrV_Word32_u32::new_Word32(comparison_value),
                            ),
                            branch_hint::kFalse,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    WasmLoweringReducer_8b4a_ReduceWasmTypeCheckRtt_Lambda_1083::call(
                        early_exit_handler,
                        ConditionWithHint::new(
                            AssemblerOpInterface_8e3a::Word32Equal(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_f667
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(comparison_value),
                                ConstOrV_Word32_u32::new(
                                    (instance_types::WASM_CUSTOM_MAP_TYPE as i32
                                        - instance_types::FIRST_WASM_OBJECT_TYPE as i32)
                                        as u32,
                                ),
                            ),
                            branch_hint::kTrue,
                        ),
                        WasmLoweringReducer_8b4a_EarlyExitConfig { negated: true, result_value: false },
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_8e3a::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_6954c(
        this: *mut Self,
        map: V_Map,
        early_exit_handler: *mut WasmLoweringReducer_8b4a_BranchOnWasmTypeCheckRtt_Lambda_1253,
    ) {
        let instance_type = AssemblerOpInterface_8e3a::LoadInstanceTypeField(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            map,
        );
        // We're going to test a range of WasmObject instance types with a single
        // unsigned comparison.
        let comparison_value = AssemblerOpInterface_8e3a::Word32Sub(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConstOrV_Word32_u32::new_Word32(instance_type),
            ConstOrV_Word32_u32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_8e3a_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_8e3a::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_8e3a::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_8e3a::Uint32LessThan(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_f667
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new(
                                    (instance_types::LAST_WASM_OBJECT_TYPE as i32
                                        - instance_types::FIRST_WASM_OBJECT_TYPE as i32)
                                        as u32,
                                ),
                                ConstOrV_Word32_u32::new_Word32(comparison_value),
                            ),
                            branch_hint::kFalse,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    WasmLoweringReducer_8b4a_BranchOnWasmTypeCheckRtt_Lambda_1253::call(
                        early_exit_handler,
                        ConditionWithHint::new(
                            AssemblerOpInterface_8e3a::Word32Equal(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_f667
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(comparison_value),
                                ConstOrV_Word32_u32::new(
                                    (instance_types::WASM_CUSTOM_MAP_TYPE as i32
                                        - instance_types::FIRST_WASM_OBJECT_TYPE as i32)
                                        as u32,
                                ),
                            ),
                            branch_hint::kTrue,
                        ),
                        WasmLoweringReducer_8b4a_EarlyExitConfig { negated: true, result_value: false },
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_8e3a::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmObjectCheck_Lambda_V_Map_Lambda_ref_1109_be903(
        this: *mut Self,
        map: V_Map,
        early_exit_handler: *mut WasmLoweringReducer_8b4a_RejectNonWasmObject_Lambda,
    ) {
        let instance_type = AssemblerOpInterface_8e3a::LoadInstanceTypeField(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            map,
        );
        // We're going to test a range of WasmObject instance types with a single
        // unsigned comparison.
        let comparison_value = AssemblerOpInterface_8e3a::Word32Sub(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConstOrV_Word32_u32::new_Word32(instance_type),
            ConstOrV_Word32_u32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_8e3a_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_8e3a::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_8e3a::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_8e3a::Uint32LessThan(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_f667
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new(
                                    (instance_types::LAST_WASM_OBJECT_TYPE as i32
                                        - instance_types::FIRST_WASM_OBJECT_TYPE as i32)
                                        as u32,
                                ),
                                ConstOrV_Word32_u32::new_Word32(comparison_value),
                            ),
                            branch_hint::kFalse,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    WasmLoweringReducer_8b4a_RejectNonWasmObject_Lambda::call(
                        early_exit_handler,
                        ConditionWithHint::new(
                            AssemblerOpInterface_8e3a::Word32Equal(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_f667
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(comparison_value),
                                ConstOrV_Word32_u32::new(
                                    (instance_types::WASM_CUSTOM_MAP_TYPE as i32
                                        - instance_types::FIRST_WASM_OBJECT_TYPE as i32)
                                        as u32,
                                ),
                            ),
                            branch_hint::kTrue,
                        ),
                        WasmLoweringReducer_8b4a_EarlyExitConfig { negated: true, result_value: false },
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_8e3a::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmObjectCheck_Lambda_V_Map_Lambda_ref_1109_a3f5f(
        this: *mut Self,
        map: V_Map,
        early_exit_handler: *mut WasmLoweringReducer_8b4a_TrapOnNonWasmObject_Lambda,
    ) {
        let instance_type = AssemblerOpInterface_8e3a::LoadInstanceTypeField(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            map,
        );
        // We're going to test a range of WasmObject instance types with a single
        // unsigned comparison.
        let comparison_value = AssemblerOpInterface_8e3a::Word32Sub(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            ConstOrV_Word32_u32::new_Word32(instance_type),
            ConstOrV_Word32_u32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_8e3a_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_8e3a::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_8e3a::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_8e3a::Uint32LessThan(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_f667
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new(
                                    (instance_types::LAST_WASM_OBJECT_TYPE as i32
                                        - instance_types::FIRST_WASM_OBJECT_TYPE as i32)
                                        as u32,
                                ),
                                ConstOrV_Word32_u32::new_Word32(comparison_value),
                            ),
                            branch_hint::kFalse,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    WasmLoweringReducer_8b4a_TrapOnNonWasmObject_Lambda::call(
                        early_exit_handler,
                        ConditionWithHint::new(
                            AssemblerOpInterface_8e3a::Word32Equal(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_f667
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(comparison_value),
                                ConstOrV_Word32_u32::new(
                                    (instance_types::WASM_CUSTOM_MAP_TYPE as i32
                                        - instance_types::FIRST_WASM_OBJECT_TYPE as i32)
                                        as u32,
                                ),
                            ),
                            branch_hint::kTrue,
                        ),
                        WasmLoweringReducer_8b4a_EarlyExitConfig { negated: true, result_value: false },
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_8e3a::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_ec4df(
        this: *mut Self,
        map: V_Map,
        early_exit_handler: *mut WasmLoweringReducer_3ac1_ReduceWasmTypeCastRtt_Lambda_1053,
    ) {
        let instance_type = AssemblerOpInterface_3260::LoadInstanceTypeField(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            map,
        );
        // We're going to test a range of WasmObject instance types with a single
        // unsigned comparison.
        let comparison_value = AssemblerOpInterface_3260::Word32Sub(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(instance_type),
            ConstOrV_Word32_u32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_3260_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_3260::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_3260::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_3260::Uint32LessThan(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new(
                                    (instance_types::LAST_WASM_OBJECT_TYPE as i32
                                        - instance_types::FIRST_WASM_OBJECT_TYPE as i32)
                                        as u32,
                                ),
                                ConstOrV_Word32_u32::new_Word32(comparison_value),
                            ),
                            branch_hint::kFalse,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    WasmLoweringReducer_3ac1_ReduceWasmTypeCastRtt_Lambda_1053::call(
                        early_exit_handler,
                        ConditionWithHint::new(
                            AssemblerOpInterface_3260::Word32Equal(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(comparison_value),
                                ConstOrV_Word32_u32::new(
                                    (instance_types::WASM_CUSTOM_MAP_TYPE as i32
                                        - instance_types::FIRST_WASM_OBJECT_TYPE as i32)
                                        as u32,
                                ),
                            ),
                            branch_hint::kTrue,
                        ),
                        WasmLoweringReducer_3ac1_EarlyExitConfig { negated: true, result_value: false },
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_3260::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_fbaa5(
        this: *mut Self,
        map: V_Map,
        early_exit_handler: *mut WasmLoweringReducer_3ac1_ReduceWasmTypeCheckRtt_Lambda_1083,
    ) {
        let instance_type = AssemblerOpInterface_3260::LoadInstanceTypeField(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            map,
        );
        // We're going to test a range of WasmObject instance types with a single
        // unsigned comparison.
        let comparison_value = AssemblerOpInterface_3260::Word32Sub(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(instance_type),
            ConstOrV_Word32_u32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_3260_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_3260::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_3260::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_3260::Uint32LessThan(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new(
                                    (instance_types::LAST_WASM_OBJECT_TYPE as i32
                                        - instance_types::FIRST_WASM_OBJECT_TYPE as i32)
                                        as u32,
                                ),
                                ConstOrV_Word32_u32::new_Word32(comparison_value),
                            ),
                            branch_hint::kFalse,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    WasmLoweringReducer_3ac1_ReduceWasmTypeCheckRtt_Lambda_1083::call(
                        early_exit_handler,
                        ConditionWithHint::new(
                            AssemblerOpInterface_3260::Word32Equal(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(comparison_value),
                                ConstOrV_Word32_u32::new(
                                    (instance_types::WASM_CUSTOM_MAP_TYPE as i32
                                        - instance_types::FIRST_WASM_OBJECT_TYPE as i32)
                                        as u32,
                                ),
                            ),
                            branch_hint::kTrue,
                        ),
                        WasmLoweringReducer_3ac1_EarlyExitConfig { negated: true, result_value: false },
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_3260::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_d980d(
        this: *mut Self,
        map: V_Map,
        early_exit_handler: *mut WasmLoweringReducer_3ac1_BranchOnWasmTypeCheckRtt_Lambda_1253,
    ) {
        let instance_type = AssemblerOpInterface_3260::LoadInstanceTypeField(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            map,
        );
        // We're going to test a range of WasmObject instance types with a single
        // unsigned comparison.
        let comparison_value = AssemblerOpInterface_3260::Word32Sub(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(instance_type),
            ConstOrV_Word32_u32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_3260_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_3260::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_3260::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_3260::Uint32LessThan(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new(
                                    (instance_types::LAST_WASM_OBJECT_TYPE as i32
                                        - instance_types::FIRST_WASM_OBJECT_TYPE as i32)
                                        as u32,
                                ),
                                ConstOrV_Word32_u32::new_Word32(comparison_value),
                            ),
                            branch_hint::kFalse,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    WasmLoweringReducer_3ac1_BranchOnWasmTypeCheckRtt_Lambda_1253::call(
                        early_exit_handler,
                        ConditionWithHint::new(
                            AssemblerOpInterface_3260::Word32Equal(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(comparison_value),
                                ConstOrV_Word32_u32::new(
                                    (instance_types::WASM_CUSTOM_MAP_TYPE as i32
                                        - instance_types::FIRST_WASM_OBJECT_TYPE as i32)
                                        as u32,
                                ),
                            ),
                            branch_hint::kTrue,
                        ),
                        WasmLoweringReducer_3ac1_EarlyExitConfig { negated: true, result_value: false },
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_3260::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmObjectCheck_Lambda_V_Map_Lambda_ref_1109_de214(
        this: *mut Self,
        map: V_Map,
        early_exit_handler: *mut WasmLoweringReducer_3ac1_RejectNonWasmObject_Lambda,
    ) {
        let instance_type = AssemblerOpInterface_3260::LoadInstanceTypeField(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            map,
        );
        // We're going to test a range of WasmObject instance types with a single
        // unsigned comparison.
        let comparison_value = AssemblerOpInterface_3260::Word32Sub(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(instance_type),
            ConstOrV_Word32_u32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_3260_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_3260::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_3260::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_3260::Uint32LessThan(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new(
                                    (instance_types::LAST_WASM_OBJECT_TYPE as i32
                                        - instance_types::FIRST_WASM_OBJECT_TYPE as i32)
                                        as u32,
                                ),
                                ConstOrV_Word32_u32::new_Word32(comparison_value),
                            ),
                            branch_hint::kFalse,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    WasmLoweringReducer_3ac1_RejectNonWasmObject_Lambda::call(
                        early_exit_handler,
                        ConditionWithHint::new(
                            AssemblerOpInterface_3260::Word32Equal(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(comparison_value),
                                ConstOrV_Word32_u32::new(
                                    (instance_types::WASM_CUSTOM_MAP_TYPE as i32
                                        - instance_types::FIRST_WASM_OBJECT_TYPE as i32)
                                        as u32,
                                ),
                            ),
                            branch_hint::kTrue,
                        ),
                        WasmLoweringReducer_3ac1_EarlyExitConfig { negated: true, result_value: false },
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_3260::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmObjectCheck_Lambda_V_Map_Lambda_ref_1109_86158(
        this: *mut Self,
        map: V_Map,
        early_exit_handler: *mut WasmLoweringReducer_3ac1_TrapOnNonWasmObject_Lambda,
    ) {
        let instance_type = AssemblerOpInterface_3260::LoadInstanceTypeField(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            map,
        );
        // We're going to test a range of WasmObject instance types with a single
        // unsigned comparison.
        let comparison_value = AssemblerOpInterface_3260::Word32Sub(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(instance_type),
            ConstOrV_Word32_u32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_3260_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_3260::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_3260::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_3260::Uint32LessThan(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new(
                                    (instance_types::LAST_WASM_OBJECT_TYPE as i32
                                        - instance_types::FIRST_WASM_OBJECT_TYPE as i32)
                                        as u32,
                                ),
                                ConstOrV_Word32_u32::new_Word32(comparison_value),
                            ),
                            branch_hint::kFalse,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    WasmLoweringReducer_3ac1_TrapOnNonWasmObject_Lambda::call(
                        early_exit_handler,
                        ConditionWithHint::new(
                            AssemblerOpInterface_3260::Word32Equal(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(comparison_value),
                                ConstOrV_Word32_u32::new(
                                    (instance_types::WASM_CUSTOM_MAP_TYPE as i32
                                        - instance_types::FIRST_WASM_OBJECT_TYPE as i32)
                                        as u32,
                                ),
                            ),
                            branch_hint::kTrue,
                        ),
                        WasmLoweringReducer_3ac1_EarlyExitConfig { negated: true, result_value: false },
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_3260::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }
}

impl WasmLoweringReducer_8b4a {
    // Emits the checks of a type check or cast against {rtt}. Each check that
    // can determine the result early is passed to {early_exit_handler}, with its
    // condition and an EarlyExitConfig. The last comparison, which determines
    // the result otherwise, is passed to {result_handler}.
    // With {skip_failing_null_check}, there is no check for null when null
    // fails the type check (for casts with --wasm-skip-null-checks).
    #[inline]
    pub unsafe fn turboshaft_EmitWasmTypeCheckRtt_Lambda_Lambda_V_Object_V_Map_WasmTypeCheckConfig_bool_Lambda__c9517(
        this: *mut Self,
        object: V_Object,
        rtt: V_Map,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        mut early_exit_handler: WasmLoweringReducer_8b4a_ReduceWasmTypeCastRtt_Lambda_1053,
        result_handler: WasmLoweringReducer_8b4a_ReduceWasmTypeCastRtt_Lambda_1069,
    ) {
        let rtt_depth = GetSubtypingDepth((*this).module_, config.to.ref_index());
        let object_can_be_i31: bool = config.from.base.can_be_i31();
        let is_cast_from_any: bool = config.from.base.is_reference_to(generic_kind::kAny);
        // Non-shared anyref may contain shared objects.
        let shared_base = SharedFlag::base_new_bool_ref_758fd(
            (*v8_flags.p()).wasm_shared.to_bool()
                && (*SharedFlag::to_bool_ref(&config.from.base.is_shared())
                    || config.from.base.is_reference_to(generic_kind::kAny)),
        );
        let only_needs_not_smi_check: bool = !config.to.base.can_be_i31()
            && IsHeapSubtypeOf(config.from.AsNonI31().heap_type(), config.to.heap_type(), (*this).module_)
            && !(TypeDefinition::has_descriptor(WasmModule::type_((*this).module_, config.to.ref_index()))
                && config.exactness == kExactMatchOnly);
        if config.from.base.is_nullable()
            && if config.to.base.is_nullable() { !only_needs_not_smi_check } else { !skip_failing_null_check }
        {
            WasmLoweringReducer_8b4a_ReduceWasmTypeCastRtt_Lambda_1053::call(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface_8e3a::IsNull(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        object,
                        kWasmAnyRef.base.to_ValueType(),
                    ),
                    branch_hint::kFalse,
                ),
                WasmLoweringReducer_8b4a_EarlyExitConfig { negated: false, result_value: config.to.base.is_nullable() },
            );
        }
        if only_needs_not_smi_check {
            WasmLoweringReducer_8b4a_ReduceWasmTypeCastRtt_Lambda_1069::call(
                &raw const result_handler,
                if object_can_be_i31 {
                    AssemblerOpInterface_8e3a::Word32Equal(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::IsSmi(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            object,
                        )),
                        ConstOrV_Word32_u32::new(0),
                    )
                } else {
                    AssemblerOpInterface_8e3a::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        1,
                    )
                },
            );
            return;
        }
        if object_can_be_i31 {
            WasmLoweringReducer_8b4a_ReduceWasmTypeCastRtt_Lambda_1053::call(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface_8e3a::IsSmi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        object,
                    ),
                    branch_hint::kNone,
                ),
                WasmLoweringReducer_8b4a_EarlyExitConfig { negated: false, result_value: config.to.base.can_be_i31() },
            );
        }
        let map = AssemblerOpInterface_8e3a::LoadMapField(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            object,
            shared_base,
        );
        if config.exactness == kExactMatchOnly {
            WasmLoweringReducer_8b4a_ReduceWasmTypeCastRtt_Lambda_1069::call(
                &raw const result_handler,
                AssemblerOpInterface_8e3a::TaggedEqual(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    V_MaybeObject::new_Map(map),
                    V_MaybeObject::new_Map(rtt),
                ),
            );
        } else if config.exactness == kExactMatchLastSupertype {
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_6ceb6(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let maybe_match = Self::LoadImmediateSuperRTT(this, map);
            WasmLoweringReducer_8b4a_ReduceWasmTypeCastRtt_Lambda_1069::call(
                &raw const result_handler,
                AssemblerOpInterface_8e3a::TaggedEqual(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    V_MaybeObject::new_Object(maybe_match),
                    V_MaybeObject::new_Map(rtt),
                ),
            );
        } else {
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            WasmLoweringReducer_8b4a_ReduceWasmTypeCastRtt_Lambda_1053::call(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface_8e3a::TaggedEqual(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        V_MaybeObject::new_Map(map),
                        V_MaybeObject::new_Map(rtt),
                    ),
                    branch_hint::kTrue,
                ),
                WasmLoweringReducer_8b4a_EarlyExitConfig { negated: false, result_value: true },
            );
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_6ceb6(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let type_info = AssemblerOpInterface_8e3a::LoadWasmTypeInfo(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                map,
            );
            // If the depth of the rtt is known to be less that the minimum supertype
            // array length, we can access the supertype without bounds-checking the
            // supertype array.
            if rtt_depth as u32 >= kMinimumSupertypeArraySize {
                let supertypes_length = AssemblerOpInterface_8e3a::UntagSmi(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    V_Smi::new_OpIndex(AssemblerOpInterface_8e3a::Load(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        type_info.base,
                        LoadOp_Kind::TaggedBase().Immutable(),
                        MemoryRepresentation::TaggedSigned(),
                        offset_of!(WasmTypeInfo, supertypes_length_) as i32,
                    )),
                );
                WasmLoweringReducer_8b4a_ReduceWasmTypeCastRtt_Lambda_1053::call(
                    &raw const early_exit_handler,
                    ConditionWithHint::new(
                        AssemblerOpInterface_8e3a::Uint32LessThan(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            ConstOrV_Word32_u32::new(rtt_depth as u32),
                            ConstOrV_Word32_u32::new_Word32(supertypes_length),
                        ),
                        branch_hint::kTrue,
                    ),
                    WasmLoweringReducer_8b4a_EarlyExitConfig { negated: true, result_value: false },
                );
            }
            let maybe_match = V_Object::new_OpIndex(AssemblerOpInterface_8e3a::Load(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                type_info.base,
                LoadOp_Kind::TaggedBase().Immutable(),
                MemoryRepresentation::TaggedPointer(),
                WasmTypeInfo::kSupertypesOffset.wrapping_add(kTaggedSize.wrapping_mul(rtt_depth)),
            ));
            WasmLoweringReducer_8b4a_ReduceWasmTypeCastRtt_Lambda_1069::call(
                &raw const result_handler,
                AssemblerOpInterface_8e3a::TaggedEqual(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    V_MaybeObject::new_Object(maybe_match),
                    V_MaybeObject::new_Map(rtt),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmTypeCheckRtt_Lambda_Lambda_V_Object_V_Map_WasmTypeCheckConfig_bool_Lambda__0a135(
        this: *mut Self,
        object: V_Object,
        rtt: V_Map,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        mut early_exit_handler: WasmLoweringReducer_8b4a_ReduceWasmTypeCheckRtt_Lambda_1083,
        result_handler: WasmLoweringReducer_8b4a_ReduceWasmTypeCheckRtt_Lambda_1091,
    ) {
        let rtt_depth = GetSubtypingDepth((*this).module_, config.to.ref_index());
        let object_can_be_i31: bool = config.from.base.can_be_i31();
        let is_cast_from_any: bool = config.from.base.is_reference_to(generic_kind::kAny);
        // Non-shared anyref may contain shared objects.
        let shared_base = SharedFlag::base_new_bool_ref_758fd(
            (*v8_flags.p()).wasm_shared.to_bool()
                && (*SharedFlag::to_bool_ref(&config.from.base.is_shared())
                    || config.from.base.is_reference_to(generic_kind::kAny)),
        );
        let only_needs_not_smi_check: bool = !config.to.base.can_be_i31()
            && IsHeapSubtypeOf(config.from.AsNonI31().heap_type(), config.to.heap_type(), (*this).module_)
            && !(TypeDefinition::has_descriptor(WasmModule::type_((*this).module_, config.to.ref_index()))
                && config.exactness == kExactMatchOnly);
        if config.from.base.is_nullable()
            && if config.to.base.is_nullable() { !only_needs_not_smi_check } else { !skip_failing_null_check }
        {
            WasmLoweringReducer_8b4a_ReduceWasmTypeCheckRtt_Lambda_1083::call(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface_8e3a::IsNull(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        object,
                        kWasmAnyRef.base.to_ValueType(),
                    ),
                    branch_hint::kFalse,
                ),
                WasmLoweringReducer_8b4a_EarlyExitConfig { negated: false, result_value: config.to.base.is_nullable() },
            );
        }
        if only_needs_not_smi_check {
            WasmLoweringReducer_8b4a_ReduceWasmTypeCheckRtt_Lambda_1091::call(
                &raw const result_handler,
                if object_can_be_i31 {
                    AssemblerOpInterface_8e3a::Word32Equal(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::IsSmi(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            object,
                        )),
                        ConstOrV_Word32_u32::new(0),
                    )
                } else {
                    AssemblerOpInterface_8e3a::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        1,
                    )
                },
            );
            return;
        }
        if object_can_be_i31 {
            WasmLoweringReducer_8b4a_ReduceWasmTypeCheckRtt_Lambda_1083::call(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface_8e3a::IsSmi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        object,
                    ),
                    branch_hint::kNone,
                ),
                WasmLoweringReducer_8b4a_EarlyExitConfig { negated: false, result_value: config.to.base.can_be_i31() },
            );
        }
        let map = AssemblerOpInterface_8e3a::LoadMapField(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            object,
            shared_base,
        );
        if config.exactness == kExactMatchOnly {
            WasmLoweringReducer_8b4a_ReduceWasmTypeCheckRtt_Lambda_1091::call(
                &raw const result_handler,
                AssemblerOpInterface_8e3a::TaggedEqual(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    V_MaybeObject::new_Map(map),
                    V_MaybeObject::new_Map(rtt),
                ),
            );
        } else if config.exactness == kExactMatchLastSupertype {
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_4907f(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let maybe_match = Self::LoadImmediateSuperRTT(this, map);
            WasmLoweringReducer_8b4a_ReduceWasmTypeCheckRtt_Lambda_1091::call(
                &raw const result_handler,
                AssemblerOpInterface_8e3a::TaggedEqual(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    V_MaybeObject::new_Object(maybe_match),
                    V_MaybeObject::new_Map(rtt),
                ),
            );
        } else {
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            WasmLoweringReducer_8b4a_ReduceWasmTypeCheckRtt_Lambda_1083::call(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface_8e3a::TaggedEqual(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        V_MaybeObject::new_Map(map),
                        V_MaybeObject::new_Map(rtt),
                    ),
                    branch_hint::kTrue,
                ),
                WasmLoweringReducer_8b4a_EarlyExitConfig { negated: false, result_value: true },
            );
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_4907f(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let type_info = AssemblerOpInterface_8e3a::LoadWasmTypeInfo(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                map,
            );
            // If the depth of the rtt is known to be less that the minimum supertype
            // array length, we can access the supertype without bounds-checking the
            // supertype array.
            if rtt_depth as u32 >= kMinimumSupertypeArraySize {
                let supertypes_length = AssemblerOpInterface_8e3a::UntagSmi(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    V_Smi::new_OpIndex(AssemblerOpInterface_8e3a::Load(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        type_info.base,
                        LoadOp_Kind::TaggedBase().Immutable(),
                        MemoryRepresentation::TaggedSigned(),
                        offset_of!(WasmTypeInfo, supertypes_length_) as i32,
                    )),
                );
                WasmLoweringReducer_8b4a_ReduceWasmTypeCheckRtt_Lambda_1083::call(
                    &raw const early_exit_handler,
                    ConditionWithHint::new(
                        AssemblerOpInterface_8e3a::Uint32LessThan(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            ConstOrV_Word32_u32::new(rtt_depth as u32),
                            ConstOrV_Word32_u32::new_Word32(supertypes_length),
                        ),
                        branch_hint::kTrue,
                    ),
                    WasmLoweringReducer_8b4a_EarlyExitConfig { negated: true, result_value: false },
                );
            }
            let maybe_match = V_Object::new_OpIndex(AssemblerOpInterface_8e3a::Load(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                type_info.base,
                LoadOp_Kind::TaggedBase().Immutable(),
                MemoryRepresentation::TaggedPointer(),
                WasmTypeInfo::kSupertypesOffset.wrapping_add(kTaggedSize.wrapping_mul(rtt_depth)),
            ));
            WasmLoweringReducer_8b4a_ReduceWasmTypeCheckRtt_Lambda_1091::call(
                &raw const result_handler,
                AssemblerOpInterface_8e3a::TaggedEqual(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    V_MaybeObject::new_Object(maybe_match),
                    V_MaybeObject::new_Map(rtt),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmTypeCheckRtt_Lambda_Lambda_V_Object_V_Map_WasmTypeCheckConfig_bool_Lambda__4b0c1(
        this: *mut Self,
        object: V_Object,
        rtt: V_Map,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        mut early_exit_handler: WasmLoweringReducer_8b4a_BranchOnWasmTypeCheckRtt_Lambda_1253,
        result_handler: WasmLoweringReducer_8b4a_BranchOnWasmTypeCheckRtt_Lambda_1262,
    ) {
        let rtt_depth = GetSubtypingDepth((*this).module_, config.to.ref_index());
        let object_can_be_i31: bool = config.from.base.can_be_i31();
        let is_cast_from_any: bool = config.from.base.is_reference_to(generic_kind::kAny);
        // Non-shared anyref may contain shared objects.
        let shared_base = SharedFlag::base_new_bool_ref_758fd(
            (*v8_flags.p()).wasm_shared.to_bool()
                && (*SharedFlag::to_bool_ref(&config.from.base.is_shared())
                    || config.from.base.is_reference_to(generic_kind::kAny)),
        );
        let only_needs_not_smi_check: bool = !config.to.base.can_be_i31()
            && IsHeapSubtypeOf(config.from.AsNonI31().heap_type(), config.to.heap_type(), (*this).module_)
            && !(TypeDefinition::has_descriptor(WasmModule::type_((*this).module_, config.to.ref_index()))
                && config.exactness == kExactMatchOnly);
        if config.from.base.is_nullable()
            && if config.to.base.is_nullable() { !only_needs_not_smi_check } else { !skip_failing_null_check }
        {
            WasmLoweringReducer_8b4a_BranchOnWasmTypeCheckRtt_Lambda_1253::call(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface_8e3a::IsNull(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        object,
                        kWasmAnyRef.base.to_ValueType(),
                    ),
                    branch_hint::kFalse,
                ),
                WasmLoweringReducer_8b4a_EarlyExitConfig { negated: false, result_value: config.to.base.is_nullable() },
            );
        }
        if only_needs_not_smi_check {
            WasmLoweringReducer_8b4a_BranchOnWasmTypeCheckRtt_Lambda_1262::call(
                &raw const result_handler,
                if object_can_be_i31 {
                    AssemblerOpInterface_8e3a::Word32Equal(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_8e3a::IsSmi(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            object,
                        )),
                        ConstOrV_Word32_u32::new(0),
                    )
                } else {
                    AssemblerOpInterface_8e3a::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        1,
                    )
                },
            );
            return;
        }
        if object_can_be_i31 {
            WasmLoweringReducer_8b4a_BranchOnWasmTypeCheckRtt_Lambda_1253::call(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface_8e3a::IsSmi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        object,
                    ),
                    branch_hint::kNone,
                ),
                WasmLoweringReducer_8b4a_EarlyExitConfig { negated: false, result_value: config.to.base.can_be_i31() },
            );
        }
        let map = AssemblerOpInterface_8e3a::LoadMapField(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
            object,
            shared_base,
        );
        if config.exactness == kExactMatchOnly {
            WasmLoweringReducer_8b4a_BranchOnWasmTypeCheckRtt_Lambda_1262::call(
                &raw const result_handler,
                AssemblerOpInterface_8e3a::TaggedEqual(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    V_MaybeObject::new_Map(map),
                    V_MaybeObject::new_Map(rtt),
                ),
            );
        } else if config.exactness == kExactMatchLastSupertype {
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_6954c(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let maybe_match = Self::LoadImmediateSuperRTT(this, map);
            WasmLoweringReducer_8b4a_BranchOnWasmTypeCheckRtt_Lambda_1262::call(
                &raw const result_handler,
                AssemblerOpInterface_8e3a::TaggedEqual(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    V_MaybeObject::new_Object(maybe_match),
                    V_MaybeObject::new_Map(rtt),
                ),
            );
        } else {
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            WasmLoweringReducer_8b4a_BranchOnWasmTypeCheckRtt_Lambda_1253::call(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface_8e3a::TaggedEqual(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        V_MaybeObject::new_Map(map),
                        V_MaybeObject::new_Map(rtt),
                    ),
                    branch_hint::kTrue,
                ),
                WasmLoweringReducer_8b4a_EarlyExitConfig { negated: false, result_value: true },
            );
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_6954c(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let type_info = AssemblerOpInterface_8e3a::LoadWasmTypeInfo(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                map,
            );
            // If the depth of the rtt is known to be less that the minimum supertype
            // array length, we can access the supertype without bounds-checking the
            // supertype array.
            if rtt_depth as u32 >= kMinimumSupertypeArraySize {
                let supertypes_length = AssemblerOpInterface_8e3a::UntagSmi(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    V_Smi::new_OpIndex(AssemblerOpInterface_8e3a::Load(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        type_info.base,
                        LoadOp_Kind::TaggedBase().Immutable(),
                        MemoryRepresentation::TaggedSigned(),
                        offset_of!(WasmTypeInfo, supertypes_length_) as i32,
                    )),
                );
                WasmLoweringReducer_8b4a_BranchOnWasmTypeCheckRtt_Lambda_1253::call(
                    &raw const early_exit_handler,
                    ConditionWithHint::new(
                        AssemblerOpInterface_8e3a::Uint32LessThan(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                            ConstOrV_Word32_u32::new(rtt_depth as u32),
                            ConstOrV_Word32_u32::new_Word32(supertypes_length),
                        ),
                        branch_hint::kTrue,
                    ),
                    WasmLoweringReducer_8b4a_EarlyExitConfig { negated: true, result_value: false },
                );
            }
            let maybe_match = V_Object::new_OpIndex(AssemblerOpInterface_8e3a::Load(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                type_info.base,
                LoadOp_Kind::TaggedBase().Immutable(),
                MemoryRepresentation::TaggedPointer(),
                WasmTypeInfo::kSupertypesOffset.wrapping_add(kTaggedSize.wrapping_mul(rtt_depth)),
            ));
            WasmLoweringReducer_8b4a_BranchOnWasmTypeCheckRtt_Lambda_1262::call(
                &raw const result_handler,
                AssemblerOpInterface_8e3a::TaggedEqual(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    V_MaybeObject::new_Object(maybe_match),
                    V_MaybeObject::new_Map(rtt),
                ),
            );
        }
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn turboshaft_EmitWasmTypeCheckRtt_Lambda_Lambda_V_Object_V_Map_WasmTypeCheckConfig_bool_Lambda__99af8(
        this: *mut Self,
        object: V_Object,
        rtt: V_Map,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        mut early_exit_handler: WasmLoweringReducer_3ac1_ReduceWasmTypeCastRtt_Lambda_1053,
        result_handler: WasmLoweringReducer_3ac1_ReduceWasmTypeCastRtt_Lambda_1069,
    ) {
        let rtt_depth = GetSubtypingDepth((*this).module_, config.to.ref_index());
        let object_can_be_i31: bool = config.from.base.can_be_i31();
        let is_cast_from_any: bool = config.from.base.is_reference_to(generic_kind::kAny);
        // Non-shared anyref may contain shared objects.
        let shared_base = SharedFlag::base_new_bool_ref_758fd(
            (*v8_flags.p()).wasm_shared.to_bool()
                && (*SharedFlag::to_bool_ref(&config.from.base.is_shared())
                    || config.from.base.is_reference_to(generic_kind::kAny)),
        );
        let only_needs_not_smi_check: bool = !config.to.base.can_be_i31()
            && IsHeapSubtypeOf(config.from.AsNonI31().heap_type(), config.to.heap_type(), (*this).module_)
            && !(TypeDefinition::has_descriptor(WasmModule::type_((*this).module_, config.to.ref_index()))
                && config.exactness == kExactMatchOnly);
        if config.from.base.is_nullable()
            && if config.to.base.is_nullable() { !only_needs_not_smi_check } else { !skip_failing_null_check }
        {
            WasmLoweringReducer_3ac1_ReduceWasmTypeCastRtt_Lambda_1053::call(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface_3260::IsNull(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        object,
                        kWasmAnyRef.base.to_ValueType(),
                    ),
                    branch_hint::kFalse,
                ),
                WasmLoweringReducer_3ac1_EarlyExitConfig { negated: false, result_value: config.to.base.is_nullable() },
            );
        }
        if only_needs_not_smi_check {
            WasmLoweringReducer_3ac1_ReduceWasmTypeCastRtt_Lambda_1069::call(
                &raw const result_handler,
                if object_can_be_i31 {
                    AssemblerOpInterface_3260::Word32Equal(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::IsSmi(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            object,
                        )),
                        ConstOrV_Word32_u32::new(0),
                    )
                } else {
                    AssemblerOpInterface_3260::Word32Constant(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        1,
                    )
                },
            );
            return;
        }
        if object_can_be_i31 {
            WasmLoweringReducer_3ac1_ReduceWasmTypeCastRtt_Lambda_1053::call(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface_3260::IsSmi(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        object,
                    ),
                    branch_hint::kNone,
                ),
                WasmLoweringReducer_3ac1_EarlyExitConfig { negated: false, result_value: config.to.base.can_be_i31() },
            );
        }
        let map = AssemblerOpInterface_3260::LoadMapField(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            object,
            shared_base,
        );
        if config.exactness == kExactMatchOnly {
            WasmLoweringReducer_3ac1_ReduceWasmTypeCastRtt_Lambda_1069::call(
                &raw const result_handler,
                AssemblerOpInterface_3260::TaggedEqual(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_MaybeObject::new_Map(map),
                    V_MaybeObject::new_Map(rtt),
                ),
            );
        } else if config.exactness == kExactMatchLastSupertype {
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_ec4df(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let maybe_match = Self::LoadImmediateSuperRTT(this, map);
            WasmLoweringReducer_3ac1_ReduceWasmTypeCastRtt_Lambda_1069::call(
                &raw const result_handler,
                AssemblerOpInterface_3260::TaggedEqual(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_MaybeObject::new_Object(maybe_match),
                    V_MaybeObject::new_Map(rtt),
                ),
            );
        } else {
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            WasmLoweringReducer_3ac1_ReduceWasmTypeCastRtt_Lambda_1053::call(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface_3260::TaggedEqual(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_MaybeObject::new_Map(map),
                        V_MaybeObject::new_Map(rtt),
                    ),
                    branch_hint::kTrue,
                ),
                WasmLoweringReducer_3ac1_EarlyExitConfig { negated: false, result_value: true },
            );
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_ec4df(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let type_info = AssemblerOpInterface_3260::LoadWasmTypeInfo(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                map,
            );
            // If the depth of the rtt is known to be less that the minimum supertype
            // array length, we can access the supertype without bounds-checking the
            // supertype array.
            if rtt_depth as u32 >= kMinimumSupertypeArraySize {
                let supertypes_length = AssemblerOpInterface_3260::UntagSmi(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_Smi::new_OpIndex(AssemblerOpInterface_3260::Load(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        type_info.base,
                        LoadOp_Kind::TaggedBase().Immutable(),
                        MemoryRepresentation::TaggedSigned(),
                        offset_of!(WasmTypeInfo, supertypes_length_) as i32,
                    )),
                );
                WasmLoweringReducer_3ac1_ReduceWasmTypeCastRtt_Lambda_1053::call(
                    &raw const early_exit_handler,
                    ConditionWithHint::new(
                        AssemblerOpInterface_3260::Uint32LessThan(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new(rtt_depth as u32),
                            ConstOrV_Word32_u32::new_Word32(supertypes_length),
                        ),
                        branch_hint::kTrue,
                    ),
                    WasmLoweringReducer_3ac1_EarlyExitConfig { negated: true, result_value: false },
                );
            }
            let maybe_match = V_Object::new_OpIndex(AssemblerOpInterface_3260::Load(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                type_info.base,
                LoadOp_Kind::TaggedBase().Immutable(),
                MemoryRepresentation::TaggedPointer(),
                WasmTypeInfo::kSupertypesOffset.wrapping_add(kTaggedSize.wrapping_mul(rtt_depth)),
            ));
            WasmLoweringReducer_3ac1_ReduceWasmTypeCastRtt_Lambda_1069::call(
                &raw const result_handler,
                AssemblerOpInterface_3260::TaggedEqual(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_MaybeObject::new_Object(maybe_match),
                    V_MaybeObject::new_Map(rtt),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmTypeCheckRtt_Lambda_Lambda_V_Object_V_Map_WasmTypeCheckConfig_bool_Lambda__87081(
        this: *mut Self,
        object: V_Object,
        rtt: V_Map,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        mut early_exit_handler: WasmLoweringReducer_3ac1_ReduceWasmTypeCheckRtt_Lambda_1083,
        result_handler: WasmLoweringReducer_3ac1_ReduceWasmTypeCheckRtt_Lambda_1091,
    ) {
        let rtt_depth = GetSubtypingDepth((*this).module_, config.to.ref_index());
        let object_can_be_i31: bool = config.from.base.can_be_i31();
        let is_cast_from_any: bool = config.from.base.is_reference_to(generic_kind::kAny);
        // Non-shared anyref may contain shared objects.
        let shared_base = SharedFlag::base_new_bool_ref_758fd(
            (*v8_flags.p()).wasm_shared.to_bool()
                && (*SharedFlag::to_bool_ref(&config.from.base.is_shared())
                    || config.from.base.is_reference_to(generic_kind::kAny)),
        );
        let only_needs_not_smi_check: bool = !config.to.base.can_be_i31()
            && IsHeapSubtypeOf(config.from.AsNonI31().heap_type(), config.to.heap_type(), (*this).module_)
            && !(TypeDefinition::has_descriptor(WasmModule::type_((*this).module_, config.to.ref_index()))
                && config.exactness == kExactMatchOnly);
        if config.from.base.is_nullable()
            && if config.to.base.is_nullable() { !only_needs_not_smi_check } else { !skip_failing_null_check }
        {
            WasmLoweringReducer_3ac1_ReduceWasmTypeCheckRtt_Lambda_1083::call(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface_3260::IsNull(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        object,
                        kWasmAnyRef.base.to_ValueType(),
                    ),
                    branch_hint::kFalse,
                ),
                WasmLoweringReducer_3ac1_EarlyExitConfig { negated: false, result_value: config.to.base.is_nullable() },
            );
        }
        if only_needs_not_smi_check {
            WasmLoweringReducer_3ac1_ReduceWasmTypeCheckRtt_Lambda_1091::call(
                &raw const result_handler,
                if object_can_be_i31 {
                    AssemblerOpInterface_3260::Word32Equal(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::IsSmi(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            object,
                        )),
                        ConstOrV_Word32_u32::new(0),
                    )
                } else {
                    AssemblerOpInterface_3260::Word32Constant(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        1,
                    )
                },
            );
            return;
        }
        if object_can_be_i31 {
            WasmLoweringReducer_3ac1_ReduceWasmTypeCheckRtt_Lambda_1083::call(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface_3260::IsSmi(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        object,
                    ),
                    branch_hint::kNone,
                ),
                WasmLoweringReducer_3ac1_EarlyExitConfig { negated: false, result_value: config.to.base.can_be_i31() },
            );
        }
        let map = AssemblerOpInterface_3260::LoadMapField(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            object,
            shared_base,
        );
        if config.exactness == kExactMatchOnly {
            WasmLoweringReducer_3ac1_ReduceWasmTypeCheckRtt_Lambda_1091::call(
                &raw const result_handler,
                AssemblerOpInterface_3260::TaggedEqual(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_MaybeObject::new_Map(map),
                    V_MaybeObject::new_Map(rtt),
                ),
            );
        } else if config.exactness == kExactMatchLastSupertype {
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_fbaa5(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let maybe_match = Self::LoadImmediateSuperRTT(this, map);
            WasmLoweringReducer_3ac1_ReduceWasmTypeCheckRtt_Lambda_1091::call(
                &raw const result_handler,
                AssemblerOpInterface_3260::TaggedEqual(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_MaybeObject::new_Object(maybe_match),
                    V_MaybeObject::new_Map(rtt),
                ),
            );
        } else {
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            WasmLoweringReducer_3ac1_ReduceWasmTypeCheckRtt_Lambda_1083::call(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface_3260::TaggedEqual(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_MaybeObject::new_Map(map),
                        V_MaybeObject::new_Map(rtt),
                    ),
                    branch_hint::kTrue,
                ),
                WasmLoweringReducer_3ac1_EarlyExitConfig { negated: false, result_value: true },
            );
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_fbaa5(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let type_info = AssemblerOpInterface_3260::LoadWasmTypeInfo(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                map,
            );
            // If the depth of the rtt is known to be less that the minimum supertype
            // array length, we can access the supertype without bounds-checking the
            // supertype array.
            if rtt_depth as u32 >= kMinimumSupertypeArraySize {
                let supertypes_length = AssemblerOpInterface_3260::UntagSmi(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_Smi::new_OpIndex(AssemblerOpInterface_3260::Load(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        type_info.base,
                        LoadOp_Kind::TaggedBase().Immutable(),
                        MemoryRepresentation::TaggedSigned(),
                        offset_of!(WasmTypeInfo, supertypes_length_) as i32,
                    )),
                );
                WasmLoweringReducer_3ac1_ReduceWasmTypeCheckRtt_Lambda_1083::call(
                    &raw const early_exit_handler,
                    ConditionWithHint::new(
                        AssemblerOpInterface_3260::Uint32LessThan(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new(rtt_depth as u32),
                            ConstOrV_Word32_u32::new_Word32(supertypes_length),
                        ),
                        branch_hint::kTrue,
                    ),
                    WasmLoweringReducer_3ac1_EarlyExitConfig { negated: true, result_value: false },
                );
            }
            let maybe_match = V_Object::new_OpIndex(AssemblerOpInterface_3260::Load(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                type_info.base,
                LoadOp_Kind::TaggedBase().Immutable(),
                MemoryRepresentation::TaggedPointer(),
                WasmTypeInfo::kSupertypesOffset.wrapping_add(kTaggedSize.wrapping_mul(rtt_depth)),
            ));
            WasmLoweringReducer_3ac1_ReduceWasmTypeCheckRtt_Lambda_1091::call(
                &raw const result_handler,
                AssemblerOpInterface_3260::TaggedEqual(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_MaybeObject::new_Object(maybe_match),
                    V_MaybeObject::new_Map(rtt),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmTypeCheckRtt_Lambda_Lambda_V_Object_V_Map_WasmTypeCheckConfig_bool_Lambda__533f8(
        this: *mut Self,
        object: V_Object,
        rtt: V_Map,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        mut early_exit_handler: WasmLoweringReducer_3ac1_BranchOnWasmTypeCheckRtt_Lambda_1253,
        result_handler: WasmLoweringReducer_3ac1_BranchOnWasmTypeCheckRtt_Lambda_1262,
    ) {
        let rtt_depth = GetSubtypingDepth((*this).module_, config.to.ref_index());
        let object_can_be_i31: bool = config.from.base.can_be_i31();
        let is_cast_from_any: bool = config.from.base.is_reference_to(generic_kind::kAny);
        // Non-shared anyref may contain shared objects.
        let shared_base = SharedFlag::base_new_bool_ref_758fd(
            (*v8_flags.p()).wasm_shared.to_bool()
                && (*SharedFlag::to_bool_ref(&config.from.base.is_shared())
                    || config.from.base.is_reference_to(generic_kind::kAny)),
        );
        let only_needs_not_smi_check: bool = !config.to.base.can_be_i31()
            && IsHeapSubtypeOf(config.from.AsNonI31().heap_type(), config.to.heap_type(), (*this).module_)
            && !(TypeDefinition::has_descriptor(WasmModule::type_((*this).module_, config.to.ref_index()))
                && config.exactness == kExactMatchOnly);
        if config.from.base.is_nullable()
            && if config.to.base.is_nullable() { !only_needs_not_smi_check } else { !skip_failing_null_check }
        {
            WasmLoweringReducer_3ac1_BranchOnWasmTypeCheckRtt_Lambda_1253::call(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface_3260::IsNull(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        object,
                        kWasmAnyRef.base.to_ValueType(),
                    ),
                    branch_hint::kFalse,
                ),
                WasmLoweringReducer_3ac1_EarlyExitConfig { negated: false, result_value: config.to.base.is_nullable() },
            );
        }
        if only_needs_not_smi_check {
            WasmLoweringReducer_3ac1_BranchOnWasmTypeCheckRtt_Lambda_1262::call(
                &raw const result_handler,
                if object_can_be_i31 {
                    AssemblerOpInterface_3260::Word32Equal(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::IsSmi(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            object,
                        )),
                        ConstOrV_Word32_u32::new(0),
                    )
                } else {
                    AssemblerOpInterface_3260::Word32Constant(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        1,
                    )
                },
            );
            return;
        }
        if object_can_be_i31 {
            WasmLoweringReducer_3ac1_BranchOnWasmTypeCheckRtt_Lambda_1253::call(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface_3260::IsSmi(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        object,
                    ),
                    branch_hint::kNone,
                ),
                WasmLoweringReducer_3ac1_EarlyExitConfig { negated: false, result_value: config.to.base.can_be_i31() },
            );
        }
        let map = AssemblerOpInterface_3260::LoadMapField(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            object,
            shared_base,
        );
        if config.exactness == kExactMatchOnly {
            WasmLoweringReducer_3ac1_BranchOnWasmTypeCheckRtt_Lambda_1262::call(
                &raw const result_handler,
                AssemblerOpInterface_3260::TaggedEqual(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_MaybeObject::new_Map(map),
                    V_MaybeObject::new_Map(rtt),
                ),
            );
        } else if config.exactness == kExactMatchLastSupertype {
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_d980d(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let maybe_match = Self::LoadImmediateSuperRTT(this, map);
            WasmLoweringReducer_3ac1_BranchOnWasmTypeCheckRtt_Lambda_1262::call(
                &raw const result_handler,
                AssemblerOpInterface_3260::TaggedEqual(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_MaybeObject::new_Object(maybe_match),
                    V_MaybeObject::new_Map(rtt),
                ),
            );
        } else {
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            WasmLoweringReducer_3ac1_BranchOnWasmTypeCheckRtt_Lambda_1253::call(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface_3260::TaggedEqual(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_MaybeObject::new_Map(map),
                        V_MaybeObject::new_Map(rtt),
                    ),
                    branch_hint::kTrue,
                ),
                WasmLoweringReducer_3ac1_EarlyExitConfig { negated: false, result_value: true },
            );
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_d980d(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let type_info = AssemblerOpInterface_3260::LoadWasmTypeInfo(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                map,
            );
            // If the depth of the rtt is known to be less that the minimum supertype
            // array length, we can access the supertype without bounds-checking the
            // supertype array.
            if rtt_depth as u32 >= kMinimumSupertypeArraySize {
                let supertypes_length = AssemblerOpInterface_3260::UntagSmi(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_Smi::new_OpIndex(AssemblerOpInterface_3260::Load(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        type_info.base,
                        LoadOp_Kind::TaggedBase().Immutable(),
                        MemoryRepresentation::TaggedSigned(),
                        offset_of!(WasmTypeInfo, supertypes_length_) as i32,
                    )),
                );
                WasmLoweringReducer_3ac1_BranchOnWasmTypeCheckRtt_Lambda_1253::call(
                    &raw const early_exit_handler,
                    ConditionWithHint::new(
                        AssemblerOpInterface_3260::Uint32LessThan(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new(rtt_depth as u32),
                            ConstOrV_Word32_u32::new_Word32(supertypes_length),
                        ),
                        branch_hint::kTrue,
                    ),
                    WasmLoweringReducer_3ac1_EarlyExitConfig { negated: true, result_value: false },
                );
            }
            let maybe_match = V_Object::new_OpIndex(AssemblerOpInterface_3260::Load(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                type_info.base,
                LoadOp_Kind::TaggedBase().Immutable(),
                MemoryRepresentation::TaggedPointer(),
                WasmTypeInfo::kSupertypesOffset.wrapping_add(kTaggedSize.wrapping_mul(rtt_depth)),
            ));
            WasmLoweringReducer_3ac1_BranchOnWasmTypeCheckRtt_Lambda_1262::call(
                &raw const result_handler,
                AssemblerOpInterface_3260::TaggedEqual(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_MaybeObject::new_Object(maybe_match),
                    V_MaybeObject::new_Map(rtt),
                ),
            );
        }
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn ShouldLowerIntoBranch(this: *mut Self, ig_index: OpIndex, check: *const WasmTypeCheckOp) -> bool {
        if !WasmTypeCheckOp::rtt(check).base.has_value() || !(*check).base.base.saturated_use_count.Is(1) {
            return false;
        }
        // The type check and the branch must be in the same block: this is the
        // only case where the branch using the type check can be found cheaply (it
        // ends the block). This function is called twice: when visiting the type
        // check, to decide whether to skip it, and when visiting the branch, to
        // decide whether to lower the type check into it. Without this condition,
        // a type check in a previous block would be emitted twice: in value form
        // when visited (a dead copy, left for dead-code elimination to remove),
        // and again in the branch.
        let block = GraphVisitor_f667::current_input_block(&raw mut (*Self::Asm(this)).base_GraphVisitor_f667);
        if !Block::Contains(block, ig_index) {
            return false;
        }
        let branch = Operation::TryCast_BranchOp_const(Block::turboshaft_LastOperation_Graph_ref_const_7c866(
            block,
            Assembler_GraphVisitor_c47c::input_graph(Self::Asm(this)),
        ));
        !branch.is_null() && BranchOp::condition(branch).base.op_eq(ig_index)
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn ShouldLowerIntoBranch(this: *mut Self, ig_index: OpIndex, check: *const WasmTypeCheckOp) -> bool {
        if !WasmTypeCheckOp::rtt(check).base.has_value() || !(*check).base.base.saturated_use_count.Is(1) {
            return false;
        }
        // The type check and the branch must be in the same block: this is the
        // only case where the branch using the type check can be found cheaply (it
        // ends the block). This function is called twice: when visiting the type
        // check, to decide whether to skip it, and when visiting the branch, to
        // decide whether to lower the type check into it. Without this condition,
        // a type check in a previous block would be emitted twice: in value form
        // when visited (a dead copy, left for dead-code elimination to remove),
        // and again in the branch.
        let block = GraphVisitor_cc5f::current_input_block(&raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f);
        if !Block::Contains(block, ig_index) {
            return false;
        }
        let branch = Operation::TryCast_BranchOp_const(Block::turboshaft_LastOperation_Graph_ref_const_7c866(
            block,
            Assembler_GraphVisitor_bef9::input_graph(Self::Asm(this)),
        ));
        !branch.is_null() && BranchOp::condition(branch).base.op_eq(ig_index)
    }
}

impl WasmLoweringReducer_8b4a {
    // Same checks as ReduceWasmTypeCheckRtt, jumping to {if_true} or {if_false}
    // instead of producing a value.
    #[inline]
    pub unsafe fn BranchOnWasmTypeCheckRtt(
        this: *mut Self,
        object: V_Object,
        rtt: V_Map,
        config: WasmTypeCheckConfig,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) {
        Self::turboshaft_EmitWasmTypeCheckRtt_Lambda_Lambda_V_Object_V_Map_WasmTypeCheckConfig_bool_Lambda__4b0c1(
            this,
            object,
            rtt,
            config,
            false,
            WasmLoweringReducer_8b4a_BranchOnWasmTypeCheckRtt_Lambda_1253 { this_: this, if_true, if_false },
            WasmLoweringReducer_8b4a_BranchOnWasmTypeCheckRtt_Lambda_1262 { this_: this, if_true, if_false, hint },
        );
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn BranchOnWasmTypeCheckRtt(
        this: *mut Self,
        object: V_Object,
        rtt: V_Map,
        config: WasmTypeCheckConfig,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) {
        Self::turboshaft_EmitWasmTypeCheckRtt_Lambda_Lambda_V_Object_V_Map_WasmTypeCheckConfig_bool_Lambda__533f8(
            this,
            object,
            rtt,
            config,
            false,
            WasmLoweringReducer_3ac1_BranchOnWasmTypeCheckRtt_Lambda_1253 { this_: this, if_true, if_false },
            WasmLoweringReducer_3ac1_BranchOnWasmTypeCheckRtt_Lambda_1262 { this_: this, if_true, if_false, hint },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_8b4a_BranchOnWasmTypeCheckRtt_Lambda_1253 {
    pub this_: *mut WasmLoweringReducer_8b4a,
    pub if_true: *mut Block,
    pub if_false: *mut Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_3ac1_BranchOnWasmTypeCheckRtt_Lambda_1253 {
    pub this_: *mut WasmLoweringReducer_3ac1,
    pub if_true: *mut Block,
    pub if_false: *mut Block,
}

impl WasmLoweringReducer_8b4a_BranchOnWasmTypeCheckRtt_Lambda_1253 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: WasmLoweringReducer_8b4a_EarlyExitConfig,
    ) {
        let target: *mut Block = if early_exit.result_value { (*this).if_true } else { (*this).if_false };
        if early_exit.negated {
            AssemblerOpInterface_8e3a::GotoIfNot(
                &raw mut (*WasmLoweringReducer_8b4a::Asm((*this).this_))
                    .base_GraphVisitor_f667
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                condition,
                target,
            );
        } else {
            AssemblerOpInterface_8e3a::GotoIf(
                &raw mut (*WasmLoweringReducer_8b4a::Asm((*this).this_))
                    .base_GraphVisitor_f667
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                condition,
                target,
            );
        }
    }
}

impl WasmLoweringReducer_3ac1_BranchOnWasmTypeCheckRtt_Lambda_1253 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: WasmLoweringReducer_3ac1_EarlyExitConfig,
    ) {
        let target: *mut Block = if early_exit.result_value { (*this).if_true } else { (*this).if_false };
        if early_exit.negated {
            AssemblerOpInterface_3260::GotoIfNot(
                &raw mut (*WasmLoweringReducer_3ac1::Asm((*this).this_))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                condition,
                target,
            );
        } else {
            AssemblerOpInterface_3260::GotoIf(
                &raw mut (*WasmLoweringReducer_3ac1::Asm((*this).this_))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                condition,
                target,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_8b4a_BranchOnWasmTypeCheckRtt_Lambda_1262 {
    pub this_: *mut WasmLoweringReducer_8b4a,
    pub if_true: *mut Block,
    pub if_false: *mut Block,
    pub hint: BranchHint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_3ac1_BranchOnWasmTypeCheckRtt_Lambda_1262 {
    pub this_: *mut WasmLoweringReducer_3ac1,
    pub if_true: *mut Block,
    pub if_false: *mut Block,
    pub hint: BranchHint,
}

impl WasmLoweringReducer_8b4a_BranchOnWasmTypeCheckRtt_Lambda_1262 {
    #[inline]
    pub unsafe fn call(this: *const Self, condition: V_Word32) {
        AssemblerOpInterface_8e3a::Branch(
            &raw mut (*WasmLoweringReducer_8b4a::Asm((*this).this_))
                .base_GraphVisitor_f667
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(condition, (*this).hint),
            (*this).if_true,
            (*this).if_false,
        );
    }
}

impl WasmLoweringReducer_3ac1_BranchOnWasmTypeCheckRtt_Lambda_1262 {
    #[inline]
    pub unsafe fn call(this: *const Self, condition: V_Word32) {
        AssemblerOpInterface_3260::Branch(
            &raw mut (*WasmLoweringReducer_3ac1::Asm((*this).this_))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(condition, (*this).hint),
            (*this).if_true,
            (*this).if_false,
        );
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn LowerGlobalSetOrGet(
        this: *mut Self,
        instance: V_WasmTrustedInstanceData,
        value: V_Any,
        global: *const WasmGlobal,
        mode: WasmLoweringReducer_8b4a_GlobalMode,
    ) -> OpIndex {
        let is_mutable = (*global).mutability;
        if is_mutable && (*global).imported {
            let buffers = V_FixedArray::new_OpIndex(AssemblerOpInterface_8e3a::Load(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                instance.base,
                LoadOp_Kind::TaggedBase().Immutable(),
                MemoryRepresentation::TaggedPointer(),
                WasmTrustedInstanceData::kImportedMutableGlobalsBuffersOffset as i32,
            ));
            let offsets = V_FixedArray::new_OpIndex(AssemblerOpInterface_8e3a::Load(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                instance.base,
                LoadOp_Kind::TaggedBase().Immutable(),
                MemoryRepresentation::TaggedPointer(),
                WasmTrustedInstanceData::kImportedMutableGlobalsOffsetsOffset as i32,
            ));
            let buffer = V_Union_ByteArray_FixedArray::new_OpIndex(AssemblerOpInterface_8e3a::Load(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                buffers.base,
                LoadOp_Kind::TaggedBase().Immutable(),
                MemoryRepresentation::AnyTagged(),
                TaggedArrayBase_FixedArray_Object::OffsetOfElementAt((*global).mutable_imported_global_index as i32),
            ));
            let offset_from_tagged_buffer = AssemblerOpInterface_8e3a::ChangeUint32ToUintPtr(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                V_Word32::new_OpIndex(
                    AssemblerOpInterface_8e3a::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_90297(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                        offsets.base,
                        OptionalOpIndex::new_OpIndex(OpIndex::Invalid()),
                        LoadOp_Kind::TaggedBase(),
                        MemoryRepresentation::Uint32(),
                        FixedUInt32Array::OffsetOfElementAt((*global).mutable_imported_global_index as i32),
                        0,
                    ),
                ),
            );
            // Note: We need to use `{Load,Store}Op::Kind::TaggedBase()` below for
            // correct typing, but that automatically subtracts `kHeapObjectTag` so we
            // explicitly add it back as immediate offset.
            // This results in a more compact memory operand (no immediate).
            if mode == wasm_lowering_reducer_8b4a_global_mode::kLoad {
                return AssemblerOpInterface_8e3a::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_90297(&raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, buffer.base, OptionalOpIndex::new_OpIndex(offset_from_tagged_buffer.base), LoadOp_Kind::TaggedBase(), Self::RepresentationFor(this, (*global).type_, true), kHeapObjectTag, 0);
            } else {
                AssemblerOpInterface_8e3a::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_d2c59(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    buffer.base,
                    OptionalOpIndex::new_OpIndex(offset_from_tagged_buffer.base),
                    value.base,
                    LoadOp_Kind::TaggedBase(),
                    Self::RepresentationFor(this, (*global).type_, true),
                    if (*global).type_.base.is_ref() { kFullWriteBarrier } else { kNoWriteBarrier },
                    kHeapObjectTag,
                    0,
                    false,
                    kTrustedPointerNullTag,
                );
            }
            OpIndex::Invalid()
        } else if (*global).type_.base.is_ref() {
            let buffer = V_FixedArray::new_OpIndex(AssemblerOpInterface_8e3a::Load(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                instance.base,
                LoadOp_Kind::TaggedBase().Immutable(),
                MemoryRepresentation::TaggedPointer(),
                WasmTrustedInstanceData::kTaggedGlobalsBufferOffset as i32,
            ));
            let offset = TaggedArrayBase_FixedArray_Object::OffsetOfElementAt(*(*global).index_in_buffer() as i32);
            if mode == wasm_lowering_reducer_8b4a_global_mode::kLoad {
                let mut load_kind = LoadOp_Kind::TaggedBase();
                if !is_mutable {
                    load_kind = load_kind.Immutable();
                }
                AssemblerOpInterface_8e3a::Load(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    buffer.base,
                    load_kind,
                    MemoryRepresentation::AnyTagged(),
                    offset,
                )
            } else {
                AssemblerOpInterface_8e3a::Store(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    buffer.base,
                    value.base,
                    LoadOp_Kind::TaggedBase(),
                    MemoryRepresentation::AnyTagged(),
                    kFullWriteBarrier,
                    offset,
                    false,
                    kTrustedPointerNullTag,
                );
                OpIndex::Invalid()
            }
        } else {
            let buffer = V_ByteArray::new_OpIndex(AssemblerOpInterface_8e3a::Load(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                instance.base,
                LoadOp_Kind::TaggedBase().Immutable(),
                MemoryRepresentation::TaggedPointer(),
                WasmTrustedInstanceData::kUntaggedGlobalsBufferOffset as i32,
            ));
            let offset = PrimitiveArrayBase_ByteArray_u8::OffsetOfElementAt(*(*global).index_in_buffer() as i32);
            if mode == wasm_lowering_reducer_8b4a_global_mode::kLoad {
                let mut load_kind = LoadOp_Kind::TaggedBase();
                if !is_mutable {
                    load_kind = load_kind.Immutable();
                }
                AssemblerOpInterface_8e3a::Load(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    buffer.base,
                    load_kind,
                    Self::RepresentationFor(this, (*global).type_, true),
                    offset,
                )
            } else {
                AssemblerOpInterface_8e3a::Store(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base,
                    buffer.base,
                    value.base,
                    LoadOp_Kind::TaggedBase(),
                    Self::RepresentationFor(this, (*global).type_, true),
                    kNoWriteBarrier,
                    offset,
                    false,
                    kTrustedPointerNullTag,
                );
                OpIndex::Invalid()
            }
        }
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn LowerGlobalSetOrGet(
        this: *mut Self,
        instance: V_WasmTrustedInstanceData,
        value: V_Any,
        global: *const WasmGlobal,
        mode: WasmLoweringReducer_3ac1_GlobalMode,
    ) -> OpIndex {
        let is_mutable = (*global).mutability;
        if is_mutable && (*global).imported {
            let buffers = V_FixedArray::new_OpIndex(AssemblerOpInterface_3260::Load(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                instance.base,
                LoadOp_Kind::TaggedBase().Immutable(),
                MemoryRepresentation::TaggedPointer(),
                WasmTrustedInstanceData::kImportedMutableGlobalsBuffersOffset as i32,
            ));
            let offsets = V_FixedArray::new_OpIndex(AssemblerOpInterface_3260::Load(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                instance.base,
                LoadOp_Kind::TaggedBase().Immutable(),
                MemoryRepresentation::TaggedPointer(),
                WasmTrustedInstanceData::kImportedMutableGlobalsOffsetsOffset as i32,
            ));
            let buffer = V_Union_ByteArray_FixedArray::new_OpIndex(AssemblerOpInterface_3260::Load(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                buffers.base,
                LoadOp_Kind::TaggedBase().Immutable(),
                MemoryRepresentation::AnyTagged(),
                TaggedArrayBase_FixedArray_Object::OffsetOfElementAt((*global).mutable_imported_global_index as i32),
            ));
            let offset_from_tagged_buffer = AssemblerOpInterface_3260::ChangeUint32ToUintPtr(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_Word32::new_OpIndex(
                    AssemblerOpInterface_3260::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_b2e17(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        offsets.base,
                        OptionalOpIndex::new_OpIndex(OpIndex::Invalid()),
                        LoadOp_Kind::TaggedBase(),
                        MemoryRepresentation::Uint32(),
                        FixedUInt32Array::OffsetOfElementAt((*global).mutable_imported_global_index as i32),
                        0,
                    ),
                ),
            );
            // Note: We need to use `{Load,Store}Op::Kind::TaggedBase()` below for
            // correct typing, but that automatically subtracts `kHeapObjectTag` so we
            // explicitly add it back as immediate offset.
            // This results in a more compact memory operand (no immediate).
            if mode == wasm_lowering_reducer_3ac1_global_mode::kLoad {
                return AssemblerOpInterface_3260::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_b2e17(&raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, buffer.base, OptionalOpIndex::new_OpIndex(offset_from_tagged_buffer.base), LoadOp_Kind::TaggedBase(), Self::RepresentationFor(this, (*global).type_, true), kHeapObjectTag, 0);
            } else {
                AssemblerOpInterface_3260::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_a8e5c(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    buffer.base,
                    OptionalOpIndex::new_OpIndex(offset_from_tagged_buffer.base),
                    value.base,
                    LoadOp_Kind::TaggedBase(),
                    Self::RepresentationFor(this, (*global).type_, true),
                    if (*global).type_.base.is_ref() { kFullWriteBarrier } else { kNoWriteBarrier },
                    kHeapObjectTag,
                    0,
                    false,
                    kTrustedPointerNullTag,
                );
            }
            OpIndex::Invalid()
        } else if (*global).type_.base.is_ref() {
            let buffer = V_FixedArray::new_OpIndex(AssemblerOpInterface_3260::Load(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                instance.base,
                LoadOp_Kind::TaggedBase().Immutable(),
                MemoryRepresentation::TaggedPointer(),
                WasmTrustedInstanceData::kTaggedGlobalsBufferOffset as i32,
            ));
            let offset = TaggedArrayBase_FixedArray_Object::OffsetOfElementAt(*(*global).index_in_buffer() as i32);
            if mode == wasm_lowering_reducer_3ac1_global_mode::kLoad {
                let mut load_kind = LoadOp_Kind::TaggedBase();
                if !is_mutable {
                    load_kind = load_kind.Immutable();
                }
                AssemblerOpInterface_3260::Load(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    buffer.base,
                    load_kind,
                    MemoryRepresentation::AnyTagged(),
                    offset,
                )
            } else {
                AssemblerOpInterface_3260::Store(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    buffer.base,
                    value.base,
                    LoadOp_Kind::TaggedBase(),
                    MemoryRepresentation::AnyTagged(),
                    kFullWriteBarrier,
                    offset,
                    false,
                    kTrustedPointerNullTag,
                );
                OpIndex::Invalid()
            }
        } else {
            let buffer = V_ByteArray::new_OpIndex(AssemblerOpInterface_3260::Load(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                instance.base,
                LoadOp_Kind::TaggedBase().Immutable(),
                MemoryRepresentation::TaggedPointer(),
                WasmTrustedInstanceData::kUntaggedGlobalsBufferOffset as i32,
            ));
            let offset = PrimitiveArrayBase_ByteArray_u8::OffsetOfElementAt(*(*global).index_in_buffer() as i32);
            if mode == wasm_lowering_reducer_3ac1_global_mode::kLoad {
                let mut load_kind = LoadOp_Kind::TaggedBase();
                if !is_mutable {
                    load_kind = load_kind.Immutable();
                }
                AssemblerOpInterface_3260::Load(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    buffer.base,
                    load_kind,
                    Self::RepresentationFor(this, (*global).type_, true),
                    offset,
                )
            } else {
                AssemblerOpInterface_3260::Store(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    buffer.base,
                    value.base,
                    LoadOp_Kind::TaggedBase(),
                    Self::RepresentationFor(this, (*global).type_, true),
                    kNoWriteBarrier,
                    offset,
                    false,
                    kTrustedPointerNullTag,
                );
                OpIndex::Invalid()
            }
        }
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn RejectNonWasmObject(this: *mut Self, map: V_Map, result_label: *mut Label_Word32) {
        Self::turboshaft_EmitWasmObjectCheck_Lambda_V_Map_Lambda_ref_1109_be903(
            this,
            map,
            &mut WasmLoweringReducer_8b4a_RejectNonWasmObject_Lambda { this_: this, result_label },
        );
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn RejectNonWasmObject(this: *mut Self, map: V_Map, result_label: *mut Label_Word32) {
        Self::turboshaft_EmitWasmObjectCheck_Lambda_V_Map_Lambda_ref_1109_de214(
            this,
            map,
            &mut WasmLoweringReducer_3ac1_RejectNonWasmObject_Lambda { this_: this, result_label },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_8b4a_RejectNonWasmObject_Lambda {
    pub this_: *mut WasmLoweringReducer_8b4a,
    pub result_label: *mut Label_Word32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_3ac1_RejectNonWasmObject_Lambda {
    pub this_: *mut WasmLoweringReducer_3ac1,
    pub result_label: *mut Label_Word32,
}

impl WasmLoweringReducer_8b4a_RejectNonWasmObject_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: WasmLoweringReducer_8b4a_EarlyExitConfig,
    ) {
        AssemblerOpInterface_8e3a::ControlFlowHelper_GotoIfNot_Label_Word32(
            &raw mut (*WasmLoweringReducer_8b4a::Asm((*this).this_))
                .base_GraphVisitor_f667
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            condition,
            (*this).result_label,
            &tuple_ConstOrV_Word32_u32::new_i32_0(0),
        );
    }
}

impl WasmLoweringReducer_3ac1_RejectNonWasmObject_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: WasmLoweringReducer_3ac1_EarlyExitConfig,
    ) {
        AssemblerOpInterface_3260::ControlFlowHelper_GotoIfNot_Label_Word32(
            &raw mut (*WasmLoweringReducer_3ac1::Asm((*this).this_))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            condition,
            (*this).result_label,
            &tuple_ConstOrV_Word32_u32::new_i32_0(0),
        );
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn TrapOnNonWasmObject(this: *mut Self, map: V_Map, frame_state: OptionalV_EagerFrameState) {
        Self::turboshaft_EmitWasmObjectCheck_Lambda_V_Map_Lambda_ref_1109_a3f5f(
            this,
            map,
            &mut WasmLoweringReducer_8b4a_TrapOnNonWasmObject_Lambda { this_: this, frame_state },
        );
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn TrapOnNonWasmObject(this: *mut Self, map: V_Map, frame_state: OptionalV_EagerFrameState) {
        Self::turboshaft_EmitWasmObjectCheck_Lambda_V_Map_Lambda_ref_1109_86158(
            this,
            map,
            &mut WasmLoweringReducer_3ac1_TrapOnNonWasmObject_Lambda { this_: this, frame_state },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_8b4a_TrapOnNonWasmObject_Lambda {
    pub this_: *mut WasmLoweringReducer_8b4a,
    pub frame_state: OptionalV_EagerFrameState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_3ac1_TrapOnNonWasmObject_Lambda {
    pub this_: *mut WasmLoweringReducer_3ac1,
    pub frame_state: OptionalV_EagerFrameState,
}

impl WasmLoweringReducer_8b4a_TrapOnNonWasmObject_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: WasmLoweringReducer_8b4a_EarlyExitConfig,
    ) {
        AssemblerOpInterface_8e3a::TrapIfNot_OptionalV_EagerFrameState(
            &raw mut (*WasmLoweringReducer_8b4a::Asm((*this).this_))
                .base_GraphVisitor_f667
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(condition.condition()),
            (*this).frame_state,
            trap_id::kTrapIllegalCast,
        );
    }
}

impl WasmLoweringReducer_3ac1_TrapOnNonWasmObject_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: WasmLoweringReducer_3ac1_EarlyExitConfig,
    ) {
        AssemblerOpInterface_3260::TrapIfNot_OptionalV_EagerFrameState(
            &raw mut (*WasmLoweringReducer_3ac1::Asm((*this).this_))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(condition.condition()),
            (*this).frame_state,
            trap_id::kTrapIllegalCast,
        );
    }
}

impl WasmLoweringReducer_8b4a {
    #[inline]
    pub unsafe fn null_checks_for_struct_op(
        this: *mut Self,
        null_check: CheckForNull,
        field_index: i32,
    ) -> pair_bool_bool {
        let explicit_null_check: bool = null_check == kWithNullCheck
            && ((*this).null_check_strategy_ == null_check_strategy::kExplicit
                || field_index > kMaxStructFieldIndexForImplicitNullCheck);
        let implicit_null_check: bool = null_check == kWithNullCheck && !explicit_null_check;
        pair_bool_bool::new_bool_ref_bool_ref_0(explicit_null_check, implicit_null_check)
    }
}

impl WasmLoweringReducer_3ac1 {
    #[inline]
    pub unsafe fn null_checks_for_struct_op(
        this: *mut Self,
        null_check: CheckForNull,
        field_index: i32,
    ) -> pair_bool_bool {
        let explicit_null_check: bool = null_check == kWithNullCheck
            && ((*this).null_check_strategy_ == null_check_strategy::kExplicit
                || field_index > kMaxStructFieldIndexForImplicitNullCheck);
        let implicit_null_check: bool = null_check == kWithNullCheck && !explicit_null_check;
        pair_bool_bool::new_bool_ref_bool_ref_0(explicit_null_check, implicit_null_check)
    }
}
