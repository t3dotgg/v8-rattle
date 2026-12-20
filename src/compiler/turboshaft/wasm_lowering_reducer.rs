// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-lowering-reducer.h

use crate::instance_types;
use crate::include::v8_internal::kHeapObjectTag;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::comparison::__Cr_op_eq_T_T_206_ee55d;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair};
use crate::lib::initializer_list::initializer_list;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_V_Object_0ee8, tuple_V_Object_7238};
use crate::opaque::{CanThrowTag, SharedFlagTag};
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::atomic_memory_order::{AtomicMemoryOrder, atomic_memory_order};
use crate::src::common::globals::{
    BranchHint, allocation_type, branch_hint, kDoubleAligned, kObjectAlignment, kTaggedAligned, kTaggedSize,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{TrapId, trap_id};
use crate::src::compiler::globals::{MemoryAccessKind, kMinusZeroBits, memory_access_kind};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, AssemblerOpInterface_ControlFlowHelper_IfState, Assembler_GraphVisitor_bef9,
    Assembler_GraphVisitor_c47c, ConditionWithHint, EmitProjectionReducer_3688, GraphEmitter_60e2, GraphEmitter_f57e,
    Label_Object_Word64_Word32, LoopLabel_Object_Word32_Word32, ReducerBase, kUnknown, turboshaft_Label_12b82,
    turboshaft_Label_6dde7, turboshaft_Label_91739,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::builtin_WasmRefFunc_Arguments;
use crate::src::compiler::turboshaft::copying_phase::{GraphVisitor, GraphVisitor_f667};
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, EagerFrameState, None_, OpIndex,
    OptionalOpIndex, OptionalV, V, V_Union_ByteArray_FixedArray, V_Union_WasmArray_WasmNull, Word, WordWithBits,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{
    ArraySetOp_Kind, AtomicRMWOp_BinOp, BranchOp, LoadOp_Kind, Operation, OperationT, StructGetOp, StructSetOp_Kind,
    WasmTypeCheckOp, array_set_op_kind, atomic_rmw_op_bin_op, struct_set_op_kind,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, turboshaft_pipeline_kind};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::runtime_call_descriptors::runtime_WasmExternConvertAny_Arguments;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer_6c3f;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{UniformReducerAdapter, UniformReducerAdapter_7a08};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_0cb1;
use crate::src::compiler::wasm_compiler_definitions::{
    CheckForNull, NullCheckStrategy, WasmTypeCheckConfig, kCharWidthBailoutSentinel, kExactMatchLastSupertype,
    kExactMatchOnly, kWithNullCheck, null_check_strategy,
};
use crate::src::compiler::write_barrier_kind::{WriteBarrierKind, kFullWriteBarrier, kMapWriteBarrier, kNoWriteBarrier};
use crate::src::copies::lib::tuple::{
    get_0_bool_V_Object_b542, get_1_bool_V_Object, get_1_bool_V_Object_37e0, get_1_bool_V_Object_8bbc,
    get_1_bool_V_String_, get_1_bool_V_WasmFuncRef, get_1_bool_V_Word32, get_2_bool_V_Object_1de4,
    get_2_bool_V_Object_757f, get_3_bool_V_Object_053e, get_3_bool_V_Object_143f,
};
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedIntegerArrayBase, PrimitiveArrayBase};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{
    kConsStringTag, kExternalStringTag, kIsIndirectStringMask, kSeqStringTag, kStringEncodingMask,
    kStringRepresentationMask, kThinStringTag, kUncachedExternalStringMask,
};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::union::{MaybeObject, Union_WasmStruct_01ff, internal_Union_e13b5};
use crate::src::roots::roots::{RootIndex, RootsTable, root_index};
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;
use crate::src::trap_handler::trap_handler::IsTrapHandlerEnabled;
use crate::src::wasm::struct_types::{ArrayType, StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    IsNullKind, ModuleTypeIndex, ValueType, generic_kind, kBottom, kF16, kF32, kF64, kI16, kI32, kI64, kI8, kRef,
    kRefNull, kS128, kTop, kVoid, kWasmAnyRef, kWasmExnRef, kWasmExternRef, kWasmI32, kWasmRefI31, kWasmStringRef,
};
use crate::src::wasm::wasm_constants::{
    kInt31MaxValue, kInt31MinValue, kMaxStructFieldIndexForImplicitNullCheck, kMinimumSupertypeArraySize,
};
use crate::src::wasm::wasm_module::{GetSubtypingDepth, TypeDefinition, WasmGlobal, WasmModule};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCustomMap, WasmCustomMapWrapper, WasmFuncRef, WasmNull, WasmStruct, WasmTrustedInstanceData,
    WasmTypeInfo,
};
use crate::src::wasm::wasm_subtyping::{IsHeapSubtypeOf, IsSubtypeOf_ValueType_ValueType_WasmModule_ptr};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer<Next> {
    pub base: Next,
    pub module_: *const WasmModule,
    /// Wasm-in-JS inlining runs in the JS pipeline where we cannot use the
    /// trap handler. For these cases, `is_wasm()` ensures we use explicit checks.
    pub null_check_strategy_: NullCheckStrategy,
}

impl WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer_3688>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_00755(this: *mut Self) {
        MachineOptimizationReducer::<EmitProjectionReducer_3688>::turboshaft_ctor_3c081(
            this as *mut MachineOptimizationReducer<EmitProjectionReducer_3688>,
        );
        (*this).module_ = PipelineData::wasm_module(Assembler_GraphVisitor_c47c::data(Self::Asm::<
            Assembler_GraphVisitor_c47c,
        >(this)));
        (*this).null_check_strategy_ = if IsTrapHandlerEnabled()
            && PipelineData::is_wasm(Assembler_GraphVisitor_c47c::data(Self::Asm::<Assembler_GraphVisitor_c47c>(this)))
        {
            null_check_strategy::kTrapHandler
        } else {
            null_check_strategy::kExplicit
        };
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_a0605(this: *mut Self) {
        MachineOptimizationReducer::<EmitProjectionReducer_3688>::turboshaft_dtor_407ff(
            this as *mut MachineOptimizationReducer<EmitProjectionReducer_3688>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceGlobalGet_V_WasmTrustedInstanceData_WasmGlobal_ptr_4a2da(
        this: *mut Self,
        instance: V<WasmTrustedInstanceData>,
        global: *const WasmGlobal,
    ) -> V<Any> {
        V::<Any>::new_OpIndex(
            Self::turboshaft_LowerGlobalSetOrGet_V_WasmTrustedInstanceData_V_Any_WasmGlobal_ptr__7ee72(
                this,
                instance,
                V::<Any>::new_OpIndex(OpIndex::Invalid()),
                global,
                wasm_lowering_reducer_global_mode::kLoad,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceGlobalSet_V_WasmTrustedInstanceData_V_Any_WasmGlobal_ptr_bde97(
        this: *mut Self,
        instance: V<WasmTrustedInstanceData>,
        value: V<Any>,
        global: *const WasmGlobal,
    ) -> OpIndex {
        Self::turboshaft_LowerGlobalSetOrGet_V_WasmTrustedInstanceData_V_Any_WasmGlobal_ptr__7ee72(
            this,
            instance,
            value,
            global,
            wasm_lowering_reducer_global_mode::kStore,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceRootConstant_RootIndex_5ceea(this: *mut Self, index: RootIndex) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadRootRegister_834f0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base), LoadOp_Kind::RawAligned().Immutable(), MemoryRepresentation::AnyUncompressedTagged(), IsolateData::root_slot_offset(index))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceIsRootConstant_OpIndex_RootIndex_53e3d(
        this: *mut Self,
        object: OpIndex,
        index: RootIndex,
    ) -> V<WordWithBits<32>> {
        if RootsTable::IsReadOnly(index) {
            let root = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_BitcastWordPtrToTagged_Object_ConstOrV_Word64_usize_2126_49185(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_UintPtrConstant_usize_26c5e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, crate::static_roots::AddressOf(index) as usize)));
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_99a99(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_OpIndex(object), V::<MaybeObject>::new_T::<Object>(root));
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_99a99(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                .base_GraphVisitor_f667
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V::<MaybeObject>::new_OpIndex(object),
            V::<MaybeObject>::new_T::<HeapObject>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_RootConstant_RootIndex_8d897(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                        .base_GraphVisitor_f667
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    index,
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceNull_ValueType_611e7(this: *mut Self, type_: ValueType) -> OpIndex {
        let index: RootIndex = if type_.base.use_wasm_null() { root_index::kWasmNull } else { root_index::kNullValue };
        Self::turboshaft_ReduceRootConstant_RootIndex_5ceea(this, index)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceIsNull_OpIndex_ValueType_55f41(
        this: *mut Self,
        object: OpIndex,
        type_: ValueType,
    ) -> V<WordWithBits<32>> {
        let index: RootIndex = if type_.base.use_wasm_null() { root_index::kWasmNull } else { root_index::kNullValue };
        Self::turboshaft_ReduceIsRootConstant_OpIndex_RootIndex_53e3d(this, object, index)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceAssertNotNull_V_Object_OptionalV_EagerFrameState_ValueType_Tr_c917e(
        this: *mut Self,
        object: V<Object>,
        frame_state: OptionalV<EagerFrameState>,
        type_: ValueType,
        trap_id: TrapId,
    ) -> V<Object> {
        if trap_id == trap_id::kTrapNullDereference {
            if (*v8_flags.p()).wasm_skip_null_checks.to_bool() {
                return object;
            }
            // Use an explicit null check if
            // (1) we cannot use trap handler or
            // (2) the object might be a Smi (anyref, externref, exnref) or
            // (3) null checks for the object's type must check for JS null.
            let use_explicit_check = (*this).null_check_strategy_ == null_check_strategy::kExplicit
                || type_.base.can_be_i31()
                || IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    kWasmExnRef.AsNonNull().base.to_ValueType(),
                    type_.AsNonShared(),
                    (*this).module_,
                )
                || !type_.base.use_wasm_null();
            if !use_explicit_check {
                let mut load_kind = LoadOp_Kind::TrapOnNull();
                if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&type_.base.is_shared()) {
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
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object.base, load_kind, MemoryRepresentation::TaggedPointer(), offset_of!(HeapObject, map_) as i32);
                return object;
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_fc6dc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsNull_V_Object_ValueType_b1b08(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object, type_)), frame_state, trap_id);
        object
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_da6c9(
        this: *mut Self,
        rtts: V<FixedArray>,
        type_index: ModuleTypeIndex,
    ) -> V<Map> {
        let map_offset = FixedArray::OffsetOfDataStart_FixedArray()
            .wrapping_add((type_index.base.index as i32).wrapping_mul(kTaggedSize));
        V::<Map>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, rtts.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::AnyTagged(), map_offset))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmTypeCheck_V_Object_OptionalV_Map_WasmTypeCheckConfig_9ce2c(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        config: WasmTypeCheckConfig,
    ) -> V<WordWithBits<32>> {
        if rtt.base.has_value() {
            Self::turboshaft_ReduceWasmTypeCheckRtt_V_Object_OptionalV_Map_WasmTypeCheckConfig_c865c(
                this, object, rtt, config,
            )
        } else {
            Self::turboshaft_ReduceWasmTypeCheckAbstract_V_Object_WasmTypeCheckConfig_4b700(this, object, config)
        }
    }

    /// A type check whose only use is the branch ending its block (br_on_cast,
    /// br_on_cast_fail, or an `if` on a ref.test) is lowered directly into that
    /// branch, rather than into a Phi of the results of the different checks
    /// that the branch then tests: each comparison then ends up in the same block
    /// as the branch that uses it, which the InstructionSelector can combine.
    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphWasmTypeCheck_V_Word32_WasmTypeCheckOp_ref_c4a6a(
        this: *mut Self,
        ig_index: V<WordWithBits<32>>,
        check: *const WasmTypeCheckOp,
    ) -> V<WordWithBits<32>> {
        if Self::turboshaft_ShouldLowerIntoBranch_OpIndex_WasmTypeCheckOp_ref_189ad(this, ig_index.base, check) {
            return V::<WordWithBits<32>>::Invalid();
        }
        V::<WordWithBits<32>>::new_OpIndex(
            UniformReducerAdapter_7a08::turboshaft_ReduceInputGraphWasmTypeCheck_OpIndex_WasmTypeCheckOp_ref_aca12(
                this as *mut UniformReducerAdapter_7a08,
                ig_index.base,
                check,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphBranch_V_None__BranchOp_ref_623f7(
        this: *mut Self,
        ig_index: V<None_>,
        branch: *const BranchOp,
    ) -> V<None_> {
        let check = Operation::turboshaft_TryCast_const_1024_c504d::<
            WasmTypeCheckOp,
            { OperationT::<WasmTypeCheckOp>::turboshaft_opcode_d621c },
        >(Graph::Get_const(
            Assembler_GraphVisitor_c47c::input_graph(Self::Asm::<Assembler_GraphVisitor_c47c>(this)),
            BranchOp::condition(branch).base,
        ));
        if check.is_null()
            || !Self::turboshaft_ShouldLowerIntoBranch_OpIndex_WasmTypeCheckOp_ref_189ad(
                this,
                BranchOp::condition(branch).base,
                check,
            )
        {
            return V::<None_>::new_OpIndex(
                UniformReducerAdapter_7a08::turboshaft_ReduceInputGraphBranch_OpIndex_BranchOp_ref_3d6ec(
                    this as *mut UniformReducerAdapter_7a08,
                    ig_index.base,
                    branch,
                ),
            );
        }
        // The type check was skipped when visiting it.
        Self::turboshaft_BranchOnWasmTypeCheckRtt_V_Object_V_Map_WasmTypeCheckConfig_Block_ptr_Bl_965f7(
            this,
            GraphVisitor_f667::turboshaft_MapToNewGraph_T_i32_263_98fc5::<Object>(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667,
                WasmTypeCheckOp::object(check),
                -1,
            ),
            GraphVisitor_f667::turboshaft_MapToNewGraph_T_i32_263_98fc5::<Map>(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667,
                WasmTypeCheckOp::rtt(check).value(),
                -1,
            ),
            (*check).config,
            GraphVisitor_f667::MapToNewGraph(
                &raw const (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667,
                (*branch).if_true,
            ),
            GraphVisitor_f667::MapToNewGraph(
                &raw const (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667,
                (*branch).if_false,
            ),
            (*branch).hint,
        );
        V::<None_>::Invalid()
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmTypeCast_V_Object_OptionalV_Map_OptionalV_EagerFrameStat_c677d(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        if rtt.base.has_value() {
            Self::turboshaft_ReduceWasmTypeCastRtt_V_Object_OptionalV_Map_OptionalV_EagerFrameStat_6d291(
                this,
                object,
                rtt,
                frame_state,
                config,
            )
        } else {
            Self::turboshaft_ReduceWasmTypeCastAbstract_V_Object_OptionalV_EagerFrameState_WasmTypeChec_663d9(
                this,
                object,
                frame_state,
                config,
            )
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceAnyConvertExtern_V_Object_SharedFlag_bool_147b1(
        this: *mut Self,
        object: V<Object>,
        is_shared: StrongAlias<SharedFlagTag, bool>,
        is_nullable: bool,
    ) -> V<Object> {
        rt::local!(end_label, turboshaft_Label_6dde7<Object>);
        turboshaft_Label_6dde7::<Object>::ctor_Assembler_GraphVisitor_c47c_ptr(
            end_label,
            Self::Asm::<Assembler_GraphVisitor_c47c>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _end_label = rt::guard(end_label);
        rt::local!(null_label, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_dd16(
            null_label,
            Self::Asm::<Assembler_GraphVisitor_c47c>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _null_label = rt::guard(null_label);
        rt::local!(smi_label, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_dd16(
            smi_label,
            Self::Asm::<Assembler_GraphVisitor_c47c>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _smi_label = rt::guard(smi_label);
        rt::local!(int_to_smi_label, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_dd16(
            int_to_smi_label,
            Self::Asm::<Assembler_GraphVisitor_c47c>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _int_to_smi_label = rt::guard(int_to_smi_label);
        rt::local!(heap_number_label, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_dd16(
            heap_number_label,
            Self::Asm::<Assembler_GraphVisitor_c47c>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _heap_number_label = rt::guard(heap_number_label);
        rt::local!(custom_map_wrapper_label, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_dd16(
            custom_map_wrapper_label,
            Self::Asm::<Assembler_GraphVisitor_c47c>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _custom_map_wrapper_label = rt::guard(custom_map_wrapper_label);
        if is_nullable {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_a3005(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsNull_V_Object_ValueType_b1b08(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object, kWasmExternRef.base.to_ValueType()), branch_hint::kNone), null_label, rt::zeroed!(__Cr_tuple_ae173));
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_a3005(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsSmi_V_Object_1618d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object), branch_hint::kNone), smi_label, rt::zeroed!(__Cr_tuple_ae173));
        // We don't need to mark the object as potentially-shared because we put
        // TSan annotations on the any->extern conversion.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_a3005(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_2fc6c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object, instance_types::HEAP_NUMBER_TYPE, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)), branch_hint::kNone), heap_number_label, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_a3005(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_2fc6c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object, instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)), branch_hint::kNone), custom_map_wrapper_label, rt::zeroed!(__Cr_tuple_ae173));
        // For anything else, just pass through the value.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_27c3b::<
            Object,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                .base_GraphVisitor_f667
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end_label,
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(object),
        );
        if is_nullable {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_1876c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, null_label, SourceLocation::CurrentIfDebug());
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_27c3b::<
                Object,
            >(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                    .base_GraphVisitor_f667
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                end_label,
                &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<HeapObject>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter_60e2>,
                >::turboshaft_Null_ValueType_24abc(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                        .base_GraphVisitor_f667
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
        // Canonicalize SMI.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_1876c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, smi_label, SourceLocation::CurrentIfDebug());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_27c3b::<
            Object,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                .base_GraphVisitor_f667
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end_label,
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(object),
        );
        // Convert HeapNumber to SMI if possible.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_1876c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, heap_number_label, SourceLocation::CurrentIfDebug());
        let float_value =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadHeapNumberValue_V_HeapNumber_01606(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                    .base_GraphVisitor_f667
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V::<HeapNumber>::Cast_T::<Object>(object),
            );
        // Check range of float value.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_2749d::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_d558a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(float_value), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Float64Constant_f64_69e55(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, kInt31MinValue as f64))), branch_hint::kNone), end_label, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(object));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_2749d::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_d558a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Float64Constant_f64_69e55(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, kInt31MaxValue as f64)), ConstOrV_Float64_f64::new_Float64(float_value)), branch_hint::kNone), end_label, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(object));
        // Check if value is -0.
        let float_bits = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_BitcastFloat64ToWord64_ConstOrV_Float64_f64_01b73(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(float_value));
        let is_minus_zero = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_341a0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(float_bits), ConstOrV_Word64_usize::new(kMinusZeroBits as usize));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_2749d::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(is_minus_zero, branch_hint::kNone), end_label, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(object));
        // Check if value is integral.
        let int_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TruncateFloat64ToInt32OverflowUndefined_ConstOrV_Float64_f64_cd9ce(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(float_value));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_a3005(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_91bca(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(float_value), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_27b89(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(int_value)))), branch_hint::kNone), int_to_smi_label, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_27c3b::<
            Object,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                .base_GraphVisitor_f667
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end_label,
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(object),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_1876c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, int_to_smi_label, SourceLocation::CurrentIfDebug());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_27c3b::<
            Object,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                .base_GraphVisitor_f667
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end_label,
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<Smi>(AssemblerOpInterface::<
                ReducerBase<GraphEmitter_60e2>,
            >::turboshaft_TagSmi_ConstOrV_Word32_u32_facae(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                    .base_GraphVisitor_f667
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
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_1876c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, custom_map_wrapper_label, SourceLocation::CurrentIfDebug());
        let custom_map = V::<WasmCustomMap>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), offset_of!(WasmCustomMapWrapper, wrapped_) as i32));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_27c3b::<
            Object,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                .base_GraphVisitor_f667
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end_label,
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<WasmCustomMap>(custom_map),
        );
        let mut parts_6 = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Label_Object_ref_SourceLocation_5684_6137e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, end_label, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Object(&raw mut parts_6);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceExternConvertAny_V_Object_bool_5c3be(
        this: *mut Self,
        object: V<Object>,
        is_nullable: bool,
    ) -> V<Object> {
        rt::local!(end, turboshaft_Label_6dde7<Object>);
        turboshaft_Label_6dde7::<Object>::ctor_Assembler_GraphVisitor_c47c_ptr(
            end,
            Self::Asm::<Assembler_GraphVisitor_c47c>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _end = rt::guard(end);
        if is_nullable {
            {
                let mut state =
                    rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_60e2>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_63d98(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_05884(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsNull_V_Object_ValueType_b1b08(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object, kWasmAnyRef.base.to_ValueType()), branch_hint::kNone), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_27c3b::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, end, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<HeapObject>(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Null_ValueType_24abc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, kWasmExternRef.base.to_ValueType())));
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_6cba6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &raw mut state);
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
        }
        // TODO(jkummerow): Would be nice if we had type information to decide
        // which checks are necessary.
        // Perhaps move this lowering to the WasmGCTypedOptimizationReducer?
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_2749d::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsSmi_V_Object_1618d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object), branch_hint::kNone), end, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(object));
        let maybe_shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01((*v8_flags.p()).wasm_shared.to_bool());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Object_ConditionWithHint_Label_Object_ref_tuple_V_Obje_426da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_2fc6c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object, instance_types::WASM_CUSTOM_MAP_TYPE, maybe_shared), branch_hint::kNone), end, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(object));
        // For WasmCustomMaps, fetch or allocate their JS wrapper.
        let maybe_wrapper = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object.base, LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedPointer(), offset_of!(WasmCustomMap, js_wrapper_) as i32));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Object_ConditionWithHint_Label_Object_ref_tuple_V_Obje_426da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsNull_V_Object_ValueType_b1b08(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, maybe_wrapper, kWasmExternRef.base.to_ValueType()), branch_hint::kFalse), end, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(maybe_wrapper));
        let wrapper: V<JSObject> = if PipelineData::pipeline_kind(Assembler_GraphVisitor_c47c::data(Self::Asm::<
            Assembler_GraphVisitor_c47c,
        >(this)))
            == turboshaft_pipeline_kind::kWasm
        {
            V::<JSObject>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_WasmCallRuntime_Zone_ptr_FunctionId_initializer_list_const_OpIn_2d3be(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, Assembler_GraphVisitor_c47c::phase_zone(Self::Asm::<Assembler_GraphVisitor_c47c>(this)), Runtime::kWasmExternConvertAny, initializer_list::<OpIndex> { __begin_: &[object.base] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_NoContextConstant_af0cd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base), StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)))
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_CallRuntime_WasmExternConvertAny_V_Context_Arguments_ref_4065_c65ce(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_NoContextConstant_af0cd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base), &runtime_WasmExternConvertAny_Arguments { object })
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_27c3b::<
            Object,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                .base_GraphVisitor_f667
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end,
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<JSObject>(wrapper),
        );
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Label_Object_ref_SourceLocation_5684_6137e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, end, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Object(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmTypeAnnotation_V_Object_ValueType_10c12(
        this: *mut Self,
        value: V<Object>,
        type_: ValueType,
    ) -> V<Object> {
        // Remove type annotation operations as they are not needed any more.
        value
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStructGet_V_bf85_OptionalV_EagerFrameState_StructType_ptr_84dd6(
        this: *mut Self,
        object: V<Union_WasmStruct_01ff>,
        frame_state: OptionalV<EagerFrameState>,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        is_signed: bool,
        null_check: CheckForNull,
        memory_order: __Cr_optional_15d95<u8>,
    ) -> V<Any> {
        let mut parts = Self::null_checks_for_struct_op(this, null_check, field_index);
        let explicit_null_check = __Cr_get_T_610_8d36b::<bool, bool>(&raw mut parts);
        let implicit_null_check = __Cr_get_T_610_04e97::<bool, bool>(&raw mut parts);
        if *explicit_null_check {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_fc6dc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsNull_V_Object_ValueType_b1b08(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<Object>::new_T::<Union_WasmStruct_01ff>(object), kWasmAnyRef.base.to_ValueType())), frame_state, trap_id::kTrapNullDereference);
        }
        let mut load_kind: LoadOp_Kind =
            if *implicit_null_check { LoadOp_Kind::TrapOnNull() } else { LoadOp_Kind::TaggedBase() };
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&StructTypeBase::is_shared(type_ as *const StructTypeBase))
        {
            load_kind = load_kind.SharedBase();
        }
        if field_index == StructGetOp::kDescFieldIndex {
            // Can't use {LoadMapField} because that doesn't support specifying
            // {LoadOp::Kind::TrapOnNull}.
            let map = V::<Map>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object.base, load_kind.Immutable(), MemoryRepresentation::TaggedPointer(), offset_of!(HeapObject, map_) as i32));
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&StructTypeBase::is_shared(
                type_ as *const StructTypeBase,
            )) {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            if (*v8_flags.p()).wasm_merged_descriptors.to_bool() {
                return V::<Any>::new_T::<Map>(map);
            }
            return V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, map.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), offset_of!(Map, instance_descriptors_) as i32));
        }
        if !StructTypeBase::mutability(type_ as *const StructTypeBase, field_index as u32) {
            load_kind = load_kind.Immutable();
        }
        if memory_order.base.base.base.base.base.__Cr_has_value_const_bef97() {
            // TODO(mliedtke): Support acquire release semantics if specified as the
            // memory order.
            load_kind = load_kind.Atomic();
        }
        let repr = Self::RepresentationFor(this, StructType::field(type_, field_index as u32), is_signed);
        V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object.base, load_kind, repr, WasmStruct::FieldOffset(type_, field_index)))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStructSet_V_bf85_V_Any_OptionalV_EagerFrameState_StructTy_94da5(
        this: *mut Self,
        object: V<Union_WasmStruct_01ff>,
        value: V<Any>,
        frame_state: OptionalV<EagerFrameState>,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        mut memory_order: __Cr_optional_15d95<u8>,
        write_barrier: WriteBarrierKind,
        kind: StructSetOp_Kind,
    ) -> V<None_> {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if __Cr_op_eq_T_T_206_ee55d(&raw const memory_order, &atomic_memory_order::kAcqRel) {
            memory_order = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(atomic_memory_order::kSeqCst);
        }
        let mut parts = Self::null_checks_for_struct_op(this, null_check, field_index);
        let explicit_null_check = __Cr_get_T_610_8d36b::<bool, bool>(&raw mut parts);
        let implicit_null_check = __Cr_get_T_610_04e97::<bool, bool>(&raw mut parts);
        if *explicit_null_check {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_fc6dc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsNull_V_Object_ValueType_b1b08(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<Object>::new_T::<Union_WasmStruct_01ff>(object), kWasmAnyRef.base.to_ValueType())), frame_state, trap_id::kTrapNullDereference);
        }
        let mut store_kind: LoadOp_Kind =
            if *implicit_null_check { LoadOp_Kind::TrapOnNull() } else { LoadOp_Kind::TaggedBase() };
        if memory_order.base.base.base.base.base.__Cr_has_value_const_bef97() {
            store_kind = store_kind.Atomic();
        }
        let repr = Self::RepresentationFor(this, StructType::field(type_, field_index as u32), true);
        // TODO(jkummerow): Be smarter when selecting the WriteBarrierKind:
        //  - if {value} is always an i31: kNoWriteBarrier
        //  - if {value} is never an i31: kPointerWriteBarrier
        // And apply the same logic to ArraySet.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_35ed0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object.base, value.base, store_kind, repr, write_barrier, memory_order, WasmStruct::FieldOffset(type_, field_index), 0, kind == struct_set_op_kind::kInitialize, kTrustedPointerNullTag);
        V::<None_>::new_OpIndex(OpIndex::Invalid())
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStructAtomicRMW_V_bf85_OpIndex_OptionalOpIndex_BinOp_StructType_facec(
        this: *mut Self,
        object: V<Union_WasmStruct_01ff>,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOp_BinOp,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        memory_order: AtomicMemoryOrder,
    ) -> V<Word> {
        let mut parts = Self::null_checks_for_struct_op(this, null_check, field_index);
        let explicit_null_check = __Cr_get_T_610_8d36b::<bool, bool>(&raw mut parts);
        let implicit_null_check = __Cr_get_T_610_04e97::<bool, bool>(&raw mut parts);
        if *explicit_null_check {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TrapIf_ConstOrV_Word32_u32_TrapId_4bca6(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                    .base_GraphVisitor_f667
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsNull_V_Object_ValueType_b1b08(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                            .base_GraphVisitor_f667
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V::<Object>::new_T::<Union_WasmStruct_01ff>(object),
                        kWasmAnyRef.base.to_ValueType(),
                    ),
                ),
                trap_id::kTrapNullDereference,
            );
        }
        let repr = Self::RepresentationFor(this, StructType::field(type_, field_index as u32), false);
        let offset = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_WordPtrConstant_usize_74426(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                .base_GraphVisitor_f667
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
            V::<Word>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_AtomicCompareExchange_V_Any_V_Word64_OpIndex_OpIndex_RegisterRepresen_dc86e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<Any>::new_T::<Union_WasmStruct_01ff>(object), offset, expected.value(), value, repr.ToRegisterRepresentation(), repr, kind, RegisterRepresentation::Tagged()))
        } else {
            V::<Word>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_AtomicRMW_V_Any_V_Word64_OpIndex_BinOp_RegisterRepresenta_fa854(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<Any>::new_T::<Union_WasmStruct_01ff>(object), offset, value, bin_op, repr.ToRegisterRepresentation(), repr, kind, RegisterRepresentation::Tagged()))
        }
    }

    /// Converts the index of an array access for the address computation.
    /// The index is less than the array length, which is less than 2^30 (see
    /// {WasmArray::MaxLength}): the access passed its bounds check, or the
    /// check was removed because it was shown to succeed. So the zero and
    /// sign extensions of the index are equal (except with the test-only
    /// --wasm-skip-bounds-checks). We use the zero extension, as for memory32
    /// accesses: on x64 and arm64, 32-bit operations clear the upper half of
    /// registers, so it is usually free. On riscv64, loong64 and mips64, which
    /// keep 32-bit values sign-extended, it can cost an instruction.
    #[inline]
    pub unsafe fn turboshaft_ArrayIndexToIntPtr_V_Word32_18af2(
        this: *mut Self,
        index: V<WordWithBits<32>>,
    ) -> V<WordWithBits<64>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ChangeUint32ToUintPtr_V_Word32_1ba6f(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                .base_GraphVisitor_f667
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

    #[inline]
    pub unsafe fn turboshaft_ReduceArrayGet_V_Union_WasmArray_WasmNull_V_Word32_ArrayType_p_5b829(
        this: *mut Self,
        array: V_Union_WasmArray_WasmNull,
        index: V<WordWithBits<32>>,
        array_type: *const ArrayType,
        is_signed: bool,
        memory_order: __Cr_optional_15d95<u8>,
        shared_base: StrongAlias<SharedFlagTag, bool>,
    ) -> V<Any> {
        let is_mutable = (*array_type).base.mutability();
        let mut load_kind = LoadOp_Kind::TaggedBase();
        if !is_mutable {
            load_kind = load_kind.Immutable();
        }
        if memory_order.base.base.base.base.base.__Cr_has_value_const_bef97() {
            load_kind = load_kind.Atomic();
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared_base) {
            load_kind = load_kind.SharedBase();
        }
        V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_90297(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, array.base, OptionalOpIndex::new_OpIndex(Self::turboshaft_ArrayIndexToIntPtr_V_Word32_18af2(this, index).base), load_kind, Self::RepresentationFor(this, (*array_type).element_type(), is_signed), WasmArray::HeaderSize((*array_type).base.is_shared()), (*array_type).element_type().base.value_kind_size_log2()))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceArraySet_V_Union_WasmArray_WasmNull_V_Word32_V_Any_Value_76e07(
        this: *mut Self,
        array: V_Union_WasmArray_WasmNull,
        index: V<WordWithBits<32>>,
        value: V<Any>,
        element_type: ValueType,
        is_shared: StrongAlias<SharedFlagTag, bool>,
        mut memory_order: __Cr_optional_15d95<u8>,
        write_barrier: WriteBarrierKind,
        kind: ArraySetOp_Kind,
    ) -> V<None_> {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if __Cr_op_eq_T_T_206_ee55d(&raw const memory_order, &atomic_memory_order::kAcqRel) {
            memory_order = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(atomic_memory_order::kSeqCst);
        }
        let mut store_kind = LoadOp_Kind::TaggedBase();
        if memory_order.base.base.base.base.base.__Cr_has_value_const_bef97() {
            store_kind = store_kind.Atomic();
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_43448(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, array.base, OptionalOpIndex::new_OpIndex(Self::turboshaft_ArrayIndexToIntPtr_V_Word32_18af2(this, index).base), value.base, store_kind, Self::RepresentationFor(this, element_type, true), write_barrier, memory_order, WasmArray::HeaderSize(is_shared), element_type.base.value_kind_size_log2(), kind == array_set_op_kind::kInitialize, kTrustedPointerNullTag);
        V::<None_>::new()
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceArrayAtomicRMW_V_Union_WasmArray_WasmNull_V_Word32_OpIndex_Opt_8cb19(
        this: *mut Self,
        array: V_Union_WasmArray_WasmNull,
        index: V<WordWithBits<32>>,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOp_BinOp,
        element_type: ValueType,
        is_shared: StrongAlias<SharedFlagTag, bool>,
        memory_order: AtomicMemoryOrder,
    ) -> OpIndex {
        let repr = Self::RepresentationFor(this, element_type, false);
        let index_scaled = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_2167a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(Self::turboshaft_ArrayIndexToIntPtr_V_Word32_18af2(this, index)), ConstOrV_Word32_u32::new(element_type.base.value_kind_size_log2() as u32));
        let offset = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_7ce1d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(index_scaled), ConstOrV_Word64_usize::new(WasmArray::HeaderSize(is_shared).wrapping_sub(kHeapObjectTag) as usize));
        if bin_op == atomic_rmw_op_bin_op::kCompareExchange {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_AtomicCompareExchange_V_Any_V_Word64_OpIndex_OpIndex_RegisterRepresen_dc86e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<Any>::new_T::<internal_Union_e13b5<WasmArray, WasmNull>>(array), offset, expected.value(), value, repr.ToRegisterRepresentation(), repr, memory_access_kind::kNormal, RegisterRepresentation::Tagged())
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_AtomicRMW_V_Any_V_Word64_OpIndex_BinOp_RegisterRepresenta_fa854(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<Any>::new_T::<internal_Union_e13b5<WasmArray, WasmNull>>(array), offset, value, bin_op, repr.ToRegisterRepresentation(), repr, memory_access_kind::kNormal, RegisterRepresentation::Tagged())
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceArrayLength_V_Union_WasmArray_WasmNull_OptionalV_EagerFrame_938f5(
        this: *mut Self,
        array: V_Union_WasmArray_WasmNull,
        frame_state: OptionalV<EagerFrameState>,
        null_check: CheckForNull,
        shared_base: StrongAlias<SharedFlagTag, bool>,
    ) -> V<WordWithBits<32>> {
        let explicit_null_check =
            null_check == kWithNullCheck && (*this).null_check_strategy_ == null_check_strategy::kExplicit;
        let implicit_null_check =
            null_check == kWithNullCheck && (*this).null_check_strategy_ == null_check_strategy::kTrapHandler;
        if explicit_null_check {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_fc6dc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsNull_V_Object_ValueType_b1b08(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<Object>::new_T::<internal_Union_e13b5<WasmArray, WasmNull>>(array), kWasmAnyRef.base.to_ValueType())), frame_state, trap_id::kTrapNullDereference);
        }
        let mut load_kind: LoadOp_Kind = if implicit_null_check {
            LoadOp_Kind::TrapOnNull().Immutable()
        } else {
            LoadOp_Kind::TaggedBase().Immutable()
        };
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared_base) {
            load_kind = load_kind.SharedBase();
        }
        V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, array.base, load_kind, Self::RepresentationFor(this, kWasmI32.to_ValueType(), true), offset_of!(WasmArray, length_) as i32))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmAllocateArray_V_Map_V_Word32_ArrayType_ptr_be7ea(
        this: *mut Self,
        rtt: V<Map>,
        length: V<WordWithBits<32>>,
        array_type: *const ArrayType,
    ) -> V<WasmArray> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_TrapId_875c6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_d5cbe(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(length), ConstOrV_Word32_u32::new(WasmArray::MaxLength_ArrayType_ptr(array_type) as u32))), trap_id::kTrapArrayTooLarge);
        let element_type = (*array_type).element_type();
        let is_shared = (*array_type).base.is_shared();
        // RoundUp(length * value_size, kObjectAlignment) =
        //   RoundDown(length * value_size + kObjectAlignment - 1,
        //             kObjectAlignment);
        let padded_length = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8e25(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_f6455(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Mul_ConstOrV_Word32_u32_ConstOrV_Word32_u32_40535(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(length), ConstOrV_Word32_u32::new(element_type.base.value_kind_size() as u32))), ConstOrV_Word32_u32::new((kObjectAlignment - 1) as u32))), ConstOrV_Word32_u32::new(-kObjectAlignment as u32));
        let mut a = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Allocate_ConstOrV_Word64_usize_AllocationType_Allocation_ce835::<WasmArray>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ChangeUint32ToUintPtr_V_Word32_1ba6f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_f6455(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(padded_length), ConstOrV_Word32_u32::new(WasmArray::HeaderSize(is_shared) as u32)))), if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared) { allocation_type::kSharedOld } else { allocation_type::kYoung }, if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared) { kDoubleAligned } else { kTaggedAligned });
        // TODO(14108): The map and empty fixed array initialization should be an
        // immutable store.
        // not used for stores
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_1aef9::<WasmArray>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &raw mut a, &AccessBuilder::ForMap(if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared) { kMapWriteBarrier } else { kNoWriteBarrier }, is_shared), V::<Any>::new_T::<Map>(rtt));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_1aef9::<WasmArray>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &raw mut a, &AccessBuilder::ForJSObjectPropertiesOrHash(), V::<Any>::new_T::<HeapObject>(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_RootConstant_RootIndex_8d897(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, root_index::kEmptyFixedArray)));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_1aef9::<WasmArray>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &raw mut a, &AccessBuilder::ForWasmArrayLength(), V::<Any>::new_T::<WordWithBits<32>>(length));
        // Note: Only the array header initialization is finished here, the elements
        // still need to be initialized by other code.
        let array = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::FinishInitialization::<WasmArray>(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                .base_GraphVisitor_f667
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

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmAllocateStruct_V_Map_StructType_ptr_ModuleTypeIndex_3961d(
        this: *mut Self,
        rtt: V<Map>,
        struct_type: *const StructType,
        type_index: ModuleTypeIndex,
    ) -> V<WasmStruct> {
        // Only the WasmAllocateDescriptorStruct builtin can allocate descriptors.
        let size = WasmStruct::Size(struct_type);
        let mut s = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Allocate_ConstOrV_Word64_usize_AllocationType_Allocation_ce835::<WasmStruct>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new(size as usize), if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&StructTypeBase::is_shared(struct_type as *const StructTypeBase)) { allocation_type::kSharedOld } else { allocation_type::kYoung }, if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&StructTypeBase::is_shared(struct_type as *const StructTypeBase)) { kDoubleAligned } else { kTaggedAligned });
        // Objects allocated into old-space need a write barrier for initialization.
        // not used for stores
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_1aef9::<WasmStruct>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &raw mut s, &AccessBuilder::ForMap(if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&StructTypeBase::is_shared(struct_type as *const StructTypeBase)) { kMapWriteBarrier } else { kNoWriteBarrier }, StructTypeBase::is_shared(struct_type as *const StructTypeBase)), V::<Any>::new_T::<Map>(rtt));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_1aef9::<WasmStruct>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &raw mut s, &AccessBuilder::ForJSObjectPropertiesOrHash(), V::<Any>::new_T::<HeapObject>(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_RootConstant_RootIndex_8d897(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, root_index::kEmptyFixedArray)));
        // Note: Struct initialization isn't finished here, the user defined fields
        // still need to be initialized by other operations.
        let struct_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::FinishInitialization::<WasmStruct>(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                .base_GraphVisitor_f667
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

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmRefFunc_V_WasmTrustedInstanceData_u32_935bd(
        this: *mut Self,
        wasm_instance: V<WasmTrustedInstanceData>,
        function_index: u32,
    ) -> V<WasmFuncRef> {
        let func_refs = V::<FixedArray>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, wasm_instance.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), WasmTrustedInstanceData::kFuncRefsOffset as i32));
        let maybe_func_ref = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadFixedArrayElement_V_FixedArray_i32_51fda(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, func_refs, function_index as i32);
        rt::local!(done, turboshaft_Label_6dde7<WasmFuncRef>);
        turboshaft_Label_6dde7::<WasmFuncRef>::ctor_Assembler_GraphVisitor_c47c_ptr(
            done,
            Self::Asm::<Assembler_GraphVisitor_c47c>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_60e2>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_63d98(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_05884(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsSmi_V_Object_1618d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, maybe_func_ref), branch_hint::kFalse), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let from_builtin = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_CallWasmBuiltin_WasmRefFunc_Arguments_ref_3859_295b3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &builtin_WasmRefFunc_Arguments { wasm_instance, function_index: AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Constant_u32_00bfd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, function_index) });
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_27c3b::<WasmFuncRef>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<WasmFuncRef>>::__Cr_new_T_617_7c417(from_builtin));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_0be24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_27c3b::<WasmFuncRef>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<WasmFuncRef>>::__Cr_new_T_617_7c417(V::<WasmFuncRef>::Cast_T::<Object>(maybe_func_ref)));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_6cba6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Bind_Label_WasmFuncRef_Label_WasmFuncRef_ref_SourceLocation_5684_3e360(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result_value = get_1_bool_V_WasmFuncRef(&raw mut parts);
        *result_value
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringAsWtf16_V_String__0df66(this: *mut Self, string: V<String_>) -> V<String_> {
        rt::local!(done, turboshaft_Label_6dde7<String_>);
        turboshaft_Label_6dde7::<String_>::ctor_Assembler_GraphVisitor_c47c_ptr(
            done,
            Self::Asm::<Assembler_GraphVisitor_c47c>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadInstanceTypeField_V_Map_ab708(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadMapField_V_Object_SharedFlag_0b6ea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<Object>::new_T::<String_>(string), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)));
        let string_representation = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8e25(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(kStringRepresentationMask));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_2749d::<String_>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1a34f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(string_representation), ConstOrV_Word32_u32::new(kSeqStringTag)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<String_>>::__Cr_new_T_617_7c417(string));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_27c3b::<String_>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<String_>>::__Cr_new_T_617_7c417(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_WasmCallBuiltinThroughJumptable_WasmStringAsWtf16_tuple_V_String__ref_3798_8c77e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &__Cr_tuple_39ed7::<V<String_>>::__Cr_new_T_617_7c417(string))));
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Bind_Label_String__Label_String__ref_SourceLocation_5684_9c3c3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_String_(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringPrepareForGetCodeUnit_V_Object_3e040(
        this: *mut Self,
        original_string: V<Object>,
    ) -> OpIndex {
        // string
        // instance type
        // offset
        rt::local!(dispatch, LoopLabel_Object_Word32_Word32);
        LoopLabel_Object_Word32_Word32::ctor_9a8c(
            dispatch,
            Self::Asm::<Assembler_GraphVisitor_c47c>(this),
            SourceLocation::CurrentIfDebug(),
        );
        let _dispatch = rt::guard(dispatch);
        // string
        // instance type
        // offset
        rt::local!(direct_string, turboshaft_Label_91739<WordWithBits<32>>);
        <turboshaft_Label_91739<WordWithBits<32>>>::ctor_c468(
            direct_string,
            Self::Asm::<Assembler_GraphVisitor_c47c>(this),
            kUnknown,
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
        // string
        // offset
        // character width
        rt::local!(done, Label_Object_Word64_Word32);
        Label_Object_Word64_Word32::ctor_1138(
            done,
            Self::Asm::<Assembler_GraphVisitor_c47c>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        let original_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadInstanceTypeField_V_Map_ab708(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadMapField_V_Object_SharedFlag_0b6ea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, original_string, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_LoopLabel_Object_Word32_Word32_LoopLabel_Object_Word32_Word32_ref_tuple_V_Obje_c3ef4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, dispatch, &tuple_V_Object_0ee8::new_V_Object_ref_V_Word32_ref_i32_0(original_string, original_type, 0));
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_BindLoop_LoopLabel_Object_Word32_Word32_LoopLabel_Object_Word32_Word32_ref_SourceLocati_30715(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, dispatch, SourceLocation::CurrentIfDebug());
        let run_loop_672 = get_0_bool_V_Object_b542(&raw mut parts);
        let string = get_1_bool_V_Object_8bbc(&raw mut parts);
        let instance_type = get_2_bool_V_Object_1de4(&raw mut parts);
        let offset = get_3_bool_V_Object_053e(&raw mut parts);
        while *run_loop_672 {
            {
                rt::local!(thin_string, turboshaft_Label_12b82);
                turboshaft_Label_12b82::ctor_dd16(
                    thin_string,
                    Self::Asm::<Assembler_GraphVisitor_c47c>(this),
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _thin_string = rt::guard(thin_string);
                rt::local!(cons_string, turboshaft_Label_12b82);
                turboshaft_Label_12b82::ctor_dd16(
                    cons_string,
                    Self::Asm::<Assembler_GraphVisitor_c47c>(this),
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _cons_string = rt::guard(cons_string);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_Label_Object_Word32_Word32_ConditionWithHint_Label_Object_Word32_Word32_re_1deda(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1a34f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8e25(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*instance_type), ConstOrV_Word32_u32::new(kIsIndirectStringMask))), ConstOrV_Word32_u32::new(WasmLoweringReducer_ReduceStringPrepareForGetCodeUnit_kIsDirectStringTag as u32)), branch_hint::kNone), direct_string, &tuple_V_Object_0ee8::new_V_Object_ref_9998(*string, *instance_type, *offset));
                // Handle indirect strings.
                let string_representation = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8e25(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*instance_type), ConstOrV_Word32_u32::new(kStringRepresentationMask));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_a3005(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1a34f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(string_representation), ConstOrV_Word32_u32::new(kThinStringTag)), branch_hint::kNone), thin_string, rt::zeroed!(__Cr_tuple_ae173));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_a3005(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1a34f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(string_representation), ConstOrV_Word32_u32::new(kConsStringTag)), branch_hint::kNone), cons_string, rt::zeroed!(__Cr_tuple_ae173));
                // Sliced string.
                let new_offset = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_f6455(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*offset), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_UntagSmi_V_Smi_c32d6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_70d21::<Smi>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, *string, &AccessBuilder::ForSlicedStringOffset()))));
                let parent = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_70d21::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, *string, &AccessBuilder::ForSlicedStringParent());
                let parent_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadInstanceTypeField_V_Map_ab708(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadMapField_V_Object_SharedFlag_0b6ea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, parent, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_LoopLabel_Object_Word32_Word32_LoopLabel_Object_Word32_Word32_ref_tuple_V_Obje_c3ef4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, dispatch, &tuple_V_Object_0ee8::new_V_Object_ref_9998(parent, parent_type, new_offset));
                // Thin string.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_1876c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, thin_string, SourceLocation::CurrentIfDebug());
                let actual = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_70d21::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, *string, &AccessBuilder::ForThinStringActual());
                let actual_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadInstanceTypeField_V_Map_ab708(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadMapField_V_Object_SharedFlag_0b6ea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, actual, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)));
                // ThinStrings always reference (internalized) direct strings.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_Label_Object_Word32_Word32_Label_Object_Word32_Word32_ref_tuple_V_Object_0_041c4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, direct_string, &tuple_V_Object_0ee8::new_V_Object_ref_9998(actual, actual_type, *offset));
                // Flat cons string. (Non-flat cons strings are ruled out by
                // string.as_wtf16.)
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_1876c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, cons_string, SourceLocation::CurrentIfDebug());
                let first = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_70d21::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, *string, &AccessBuilder::ForConsStringFirst());
                let first_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadInstanceTypeField_V_Map_ab708(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadMapField_V_Object_SharedFlag_0b6ea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, first, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_LoopLabel_Object_Word32_Word32_LoopLabel_Object_Word32_Word32_ref_tuple_V_Obje_c3ef4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, dispatch, &tuple_V_Object_0ee8::new_V_Object_ref_9998(first, first_type, *offset));
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_EndLoop_LoopLabel_Object_Word32_Word32_LoopLabel_Object_Word32_Word32_ref_5702_e8a71(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, dispatch);
            *run_loop_672 = false;
        }
        {
            let mut parts_4 = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Word32_Word32_Label_Object_Word32_Word32_ref_SourceLocation_5_81718(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, direct_string, SourceLocation::CurrentIfDebug());
            let string = get_1_bool_V_Object_8bbc(&raw mut parts_4);
            let instance_type = get_2_bool_V_Object_1de4(&raw mut parts_4);
            let offset = get_3_bool_V_Object_053e(&raw mut parts_4);
            let is_onebyte = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8e25(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*instance_type), ConstOrV_Word32_u32::new(kStringEncodingMask));
            // Char width shift is 1 - (is_onebyte).
            let charwidth_shift = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b0f47(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(1), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32ShiftRightLogical_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ce0cd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(is_onebyte), ConstOrV_Word32_u32::new(3))));
            rt::local!(external, turboshaft_Label_12b82);
            turboshaft_Label_12b82::ctor_dd16(
                external,
                Self::Asm::<Assembler_GraphVisitor_c47c>(this),
                kUnknown,
                SourceLocation::CurrentIfDebug(),
            );
            let _external = rt::guard(external);
            let string_representation = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8e25(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*instance_type), ConstOrV_Word32_u32::new(kStringRepresentationMask));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_a3005(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1a34f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(string_representation), ConstOrV_Word32_u32::new(kExternalStringTag)), branch_hint::kNone), external, rt::zeroed!(__Cr_tuple_ae173));
            // Sequential string.
            let chars_start_offset = AccessBuilder::ForSeqOneByteStringCharacter().header_size;
            let final_offset = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_f6455(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(chars_start_offset.wrapping_sub(kHeapObjectTag) as u32), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32ShiftLeft_ConstOrV_Word32_u32_ConstOrV_Word32_u32_f96b1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*offset), ConstOrV_Word32_u32::new_Word32(charwidth_shift))));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_Label_Object_Word64_Word32_Label_Object_Word64_Word32_ref_tuple_V_Object_7_0cd29(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, done, &{
                let a_5 = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_c7b63(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(final_offset));
                tuple_V_Object_7238::new_V_Object_ref_68e5(*string, a_5, charwidth_shift)
            });
            // External string.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_1876c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, external, SourceLocation::CurrentIfDebug());
            // offset
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_Label_Object_Word64_Word32_ConditionWithHint_Label_Object_Word64_Word32_re_aada3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8e25(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*instance_type), ConstOrV_Word32_u32::new(kUncachedExternalStringMask)), branch_hint::kNone), done, &tuple_V_Object_7238::new_V_Object_ref_i32_i32_ref_0(*string, 0, kCharWidthBailoutSentinel));
            let field_access = AccessBuilder::ForExternalStringResourceData();
            let resource = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadExternalPointerFromObject_V_Object_i32_ExternalPointerTag_40976(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, *string, field_access.offset, field_access.external_pointer_tag);
            let shifted_offset = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32ShiftLeft_ConstOrV_Word32_u32_ConstOrV_Word32_u32_f96b1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*offset), ConstOrV_Word32_u32::new_Word32(charwidth_shift));
            let final_offset_external = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_7ce1d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(resource), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_c7b63(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(shifted_offset))));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_Label_Object_Word64_Word32_Label_Object_Word64_Word32_ref_tuple_V_Object_7_0cd29(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, done, &tuple_V_Object_7238::new_V_Smi_2d0a(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_SmiConstant_Tagged_Smi_ac452(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, Smi::FromInt(0)), final_offset_external, charwidth_shift));
        }
        let mut parts_6 = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Word64_Word32_Label_Object_Word64_Word32_ref_SourceLocation_5_26ea3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let base = get_1_bool_V_Object_37e0(&raw mut parts_6);
        let final_offset = get_2_bool_V_Object_757f(&raw mut parts_6);
        let charwidth_shift = get_3_bool_V_Object_143f(&raw mut parts_6);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_MakeTuple_initializer_list_V_Any_82422(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                .base_GraphVisitor_f667
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            initializer_list::<V<Any>> {
                __begin_: &[
                    V::<Any>::new_T::<Object>(*base),
                    V::<Any>::new_T::<WordWithBits<64>>(*final_offset),
                    V::<Any>::new_T::<WordWithBits<32>>(*charwidth_shift),
                ] as *const [V<Any>; 3] as *const V<Any>,
                __size_: 3,
            },
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_ObjectIsUnshared_V_HeapObject_56bc9(
        this: *mut Self,
        object: V<HeapObject>,
    ) -> V<WordWithBits<32>> {
        let flags = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadPageFlags_V_HeapObject_b4975(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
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
        );
        let is_shared = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_WordPtrBitwiseAnd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_8880d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(flags), ConstOrV_Word64_usize::new(MemoryChunk::IN_WRITABLE_SHARED_SPACE));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_WordPtrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_0b255(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(is_shared), ConstOrV_Word64_usize::new(0))
    }

    #[inline]
    pub unsafe fn turboshaft_RejectSharedWasmObjectsIfUnshared_V_HeapObject_WasmTypeCheckConfig_Label_Word32_r_7eeab(
        this: *mut Self,
        object: V<HeapObject>,
        config: WasmTypeCheckConfig,
        result_label: *mut turboshaft_Label_6dde7<WordWithBits<32>>,
    ) {
        if !(*v8_flags.p()).wasm_shared.to_bool()
            || *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&config.to.base.is_shared())
            || *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&config.from.base.is_shared())
            || !config.from.base.is_reference_to(generic_kind::kAny)
        {
            return;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_0473e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(Self::turboshaft_ObjectIsUnshared_V_HeapObject_56bc9(this, object), branch_hint::kTrue), result_label, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Constant_i32_30900(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, 0)));
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmTypeCheckAbstract_V_Object_WasmTypeCheckConfig_4b700(
        this: *mut Self,
        object: V<Object>,
        config: WasmTypeCheckConfig,
    ) -> V<WordWithBits<32>> {
        let object_can_be_i31 =
            config.from.base.can_be_i31() || config.from.base.is_reference_to(generic_kind::kExtern);
        // anyref may contain shared objects. However, since we reject shared
        // objects before accessing object fields in that case, we can just pass
        // `config.from.is_shared()` as `shared_base`.
        let shared_base = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(
            (*v8_flags.p()).wasm_shared.to_bool()
                && *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&config.from.base.is_shared()),
        );
        let mut result = V::<WordWithBits<32>>::new();
        rt::local!(end_label, turboshaft_Label_6dde7<WordWithBits<32>>);
        turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_Assembler_GraphVisitor_c47c_ptr(
            end_label,
            Self::Asm::<Assembler_GraphVisitor_c47c>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _end_label = rt::guard(end_label);
        let to_kind = config.to.base.generic_kind();
        'once: {
            // The none-types only perform a null check. They need no control flow.
            if IsNullKind(to_kind) {
                result =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsNull_V_Object_ValueType_b1b08(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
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
                        config.from,
                    );
                break 'once;
            }
            let only_needs_not_smi_check = !config.to.base.can_be_i31()
                && IsHeapSubtypeOf(config.from.AsNonI31().heap_type(), config.to.heap_type(), (*this).module_);
            // Null checks performed by any other type check need control flow. We can
            // skip the null check if success is determined by a Smi check.
            if config.from.base.is_nullable()
                && !kWasmRefI31.base.op_eq(config.to)
                && !(only_needs_not_smi_check && config.to.base.is_nullable())
            {
                let kResult: i32 = if config.to.base.is_nullable() { 1 } else { 0 };
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_35a30(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsNull_V_Object_ValueType_b1b08(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object, config.from), branch_hint::kFalse), end_label, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Constant_i32_30900(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, kResult)));
            }
            // i31 is special in that the Smi check is the last thing to do.
            if to_kind == generic_kind::kI31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                result = if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsSmi_V_Object_1618d(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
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
                    )
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Constant_i32_30900(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                            .base_GraphVisitor_f667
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
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1a34f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsSmi_V_Object_1618d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object)), ConstOrV_Word32_u32::new(0))
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Constant_i32_30900(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                            .base_GraphVisitor_f667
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
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_35a30(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsSmi_V_Object_1618d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object), branch_hint::kFalse), end_label, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(if config.to.base.can_be_i31() { 1 } else { 0 }));
            }
            if to_kind == generic_kind::kEq {
                Self::turboshaft_RejectSharedWasmObjectsIfUnshared_V_HeapObject_WasmTypeCheckConfig_Label_Word32_r_7eeab(this, V::<HeapObject>::Cast_T::<Object>(object), config, end_label);
                // TODO(jkummerow): Here and elsewhere in this file, use
                // {LoadImmutableMapField} whenever the input is guaranteed to be a
                // Wasm object (i.e. not a string).
                Self::turboshaft_RejectNonWasmObject_V_Map_Label_Word32_ref_67f80(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadMapField_V_Object_SharedFlag_0b6ea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(V::<HeapObject>::Cast_T::<Object>(object)), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)), end_label);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__48cc1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, end_label, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                break 'once;
            }
            if to_kind == generic_kind::kArray {
                Self::turboshaft_RejectSharedWasmObjectsIfUnshared_V_HeapObject_WasmTypeCheckConfig_Label_Word32_r_7eeab(this, V::<HeapObject>::Cast_T::<Object>(object), config, end_label);
                result = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_2fc6c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object, instance_types::WASM_ARRAY_TYPE, shared_base);
                break 'once;
            }
            if to_kind == generic_kind::kStruct {
                Self::turboshaft_RejectSharedWasmObjectsIfUnshared_V_HeapObject_WasmTypeCheckConfig_Label_Word32_r_7eeab(this, V::<HeapObject>::Cast_T::<Object>(object), config, end_label);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_35a30(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_2fc6c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object, instance_types::WASM_STRUCT_TYPE, shared_base), branch_hint::kTrue), end_label, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                // Only the first access to an object needs to set the right
                // right {shared_base} as long as that's only used for TSan, but let's
                // be consistent and future-proof.
                result = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_2fc6c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object, instance_types::WASM_CUSTOM_MAP_TYPE, shared_base);
                break 'once;
            }
            if to_kind == generic_kind::kString || to_kind == generic_kind::kExternString {
                // TODO(manoskouk): Refine `shared_base` if needed.
                let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadInstanceTypeField_V_Map_ab708(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadMapField_V_Object_SharedFlag_0b6ea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object, shared_base));
                result = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_acf9b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::FIRST_NONSTRING_TYPE as u32));
                break 'once;
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__48cc1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, end_label, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(result));
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_2f42e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, end_label, SourceLocation::CurrentIfDebug());
        let final_result = get_1_bool_V_Word32(&raw mut parts);
        *final_result
    }

    #[inline]
    pub unsafe fn turboshaft_TrapOnSharedWasmObjectsIfUnshared_V_HeapObject_WasmTypeCheckConfig_OptionalV_Eage_0709e(
        this: *mut Self,
        object: V<HeapObject>,
        config: WasmTypeCheckConfig,
        frame_state: OptionalV<EagerFrameState>,
    ) {
        if !(*v8_flags.p()).wasm_shared.to_bool()
            || *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&config.to.base.is_shared())
            || *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&config.from.base.is_shared())
            || !config.from.base.is_reference_to(generic_kind::kAny)
        {
            return;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_1a44f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(Self::turboshaft_ObjectIsUnshared_V_HeapObject_56bc9(this, object)), frame_state, trap_id::kTrapIllegalCast);
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmTypeCastAbstract_V_Object_OptionalV_EagerFrameState_WasmTypeChec_663d9(
        this: *mut Self,
        object: V<Object>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        let object_can_be_i31 =
            config.from.base.can_be_i31() || config.from.base.is_reference_to(generic_kind::kExtern);
        // anyref may contain shared objects. However, since we reject shared
        // objects before accessing object fields in that case, we can just pass
        // `config.from.is_shared()` as `shared_base`.
        let shared_base = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(
            (*v8_flags.p()).wasm_shared.to_bool()
                && *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&config.from.base.is_shared()),
        );
        rt::local!(end_label, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_dd16(
            end_label,
            Self::Asm::<Assembler_GraphVisitor_c47c>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _end_label = rt::guard(end_label);
        let to_kind = config.to.base.generic_kind();
        'once: {
            // The none-types only perform a null check.
            if IsNullKind(to_kind) {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_1a44f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsNull_V_Object_ValueType_b1b08(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object, config.from)), frame_state, trap_id::kTrapIllegalCast);
                break 'once;
            }
            let only_needs_not_smi_check = !config.to.base.can_be_i31()
                && IsHeapSubtypeOf(config.from.AsNonI31().heap_type(), config.to.heap_type(), (*this).module_);
            // Null checks performed by any other type cast can only be skipped if
            // a Smi check is the only operation we'll need.
            if config.from.base.is_nullable()
                && !kWasmRefI31.base.op_eq(config.to)
                && !(only_needs_not_smi_check && config.to.base.is_nullable())
            {
                let is_null =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsNull_V_Object_ValueType_b1b08(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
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
                        config.from,
                    );
                if config.to.base.is_nullable() {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_a3005(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(is_null, branch_hint::kFalse), end_label, rt::zeroed!(__Cr_tuple_ae173));
                } else if !(*v8_flags.p()).wasm_skip_null_checks.to_bool() {
                    // TODO(jkummerow): Consider using a trapping map load instead, and
                    // adjusting its message to be "illegal cast" instead of "null deref".
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_fc6dc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(is_null), frame_state, trap_id::kTrapIllegalCast);
                }
            }
            if to_kind == generic_kind::kI31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                let success: V<WordWithBits<32>> = if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsSmi_V_Object_1618d(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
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
                    )
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Constant_i32_30900(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                            .base_GraphVisitor_f667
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
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_1a44f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(success), frame_state, trap_id::kTrapIllegalCast);
                break 'once;
            }
            if only_needs_not_smi_check {
                if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_fc6dc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsSmi_V_Object_1618d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object)), frame_state, trap_id::kTrapIllegalCast);
                }
                break 'once;
            }
            if object_can_be_i31 {
                if config.to.base.can_be_i31() {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_a3005(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsSmi_V_Object_1618d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object), branch_hint::kFalse), end_label, rt::zeroed!(__Cr_tuple_ae173));
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_fc6dc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsSmi_V_Object_1618d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object)), frame_state, trap_id::kTrapIllegalCast);
                }
            }
            if to_kind == generic_kind::kEq {
                Self::turboshaft_TrapOnSharedWasmObjectsIfUnshared_V_HeapObject_WasmTypeCheckConfig_OptionalV_Eage_0709e(this, V::<HeapObject>::Cast_T::<Object>(object), config, frame_state);
                Self::turboshaft_TrapOnNonWasmObject_V_Map_OptionalV_EagerFrameState_7cdb8(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadMapField_V_Object_SharedFlag_0b6ea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(V::<HeapObject>::Cast_T::<Object>(object)), shared_base), frame_state);
                break 'once;
            }
            if to_kind == generic_kind::kArray {
                Self::turboshaft_TrapOnSharedWasmObjectsIfUnshared_V_HeapObject_WasmTypeCheckConfig_OptionalV_Eage_0709e(this, V::<HeapObject>::Cast_T::<Object>(object), config, frame_state);
                // Same as above.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_1a44f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_2fc6c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object, instance_types::WASM_ARRAY_TYPE, shared_base)), frame_state, trap_id::kTrapIllegalCast);
                break 'once;
            }
            if to_kind == generic_kind::kStruct {
                Self::turboshaft_TrapOnSharedWasmObjectsIfUnshared_V_HeapObject_WasmTypeCheckConfig_OptionalV_Eage_0709e(this, V::<HeapObject>::Cast_T::<Object>(object), config, frame_state);
                rt::local!(fallthrough, turboshaft_Label_12b82);
                turboshaft_Label_12b82::ctor_dd16(
                    fallthrough,
                    Self::Asm::<Assembler_GraphVisitor_c47c>(this),
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _fallthrough = rt::guard(fallthrough);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_a3005(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_2fc6c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object, instance_types::WASM_STRUCT_TYPE, shared_base), branch_hint::kTrue), fallthrough, rt::zeroed!(__Cr_tuple_ae173));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_1a44f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_2fc6c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object, instance_types::WASM_CUSTOM_MAP_TYPE, shared_base)), frame_state, trap_id::kTrapIllegalCast);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_6ba9a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, fallthrough, rt::zeroed!(__Cr_tuple_ae173));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_1876c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, fallthrough, SourceLocation::CurrentIfDebug());
                break 'once;
            }
            if to_kind == generic_kind::kString || to_kind == generic_kind::kExternString {
                // TODO(manoskouk): Refine `shared_base` if needed.
                let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadInstanceTypeField_V_Map_ab708(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadMapField_V_Object_SharedFlag_0b6ea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object, shared_base));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_1a44f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_acf9b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::FIRST_NONSTRING_TYPE as u32))), frame_state, trap_id::kTrapIllegalCast);
                break 'once;
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_6ba9a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, end_label, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_1876c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, end_label, SourceLocation::CurrentIfDebug());
        object
    }

    #[inline]
    pub unsafe fn turboshaft_LoadImmediateSuperRTT_V_Map_78cdd(this: *mut Self, map: V<Map>) -> V<Object> {
        V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, map.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), offset_of!(Map, dependent_code_) as i32))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmTypeCastRtt_V_Object_OptionalV_Map_OptionalV_EagerFrameStat_6d291(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        rt::local!(end_label, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_dd16(
            end_label,
            Self::Asm::<Assembler_GraphVisitor_c47c>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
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
            WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1053::<
                MachineOptimizationReducer<EmitProjectionReducer_3688>,
            > {
                this_: this,
                frame_state,
                end_label,
            },
            WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1069::<
                MachineOptimizationReducer<EmitProjectionReducer_3688>,
            > {
                this_: this,
                frame_state,
                end_label,
            },
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_1876c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, end_label, SourceLocation::CurrentIfDebug());
        object
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmTypeCheckRtt_V_Object_OptionalV_Map_WasmTypeCheckConfig_c865c(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        config: WasmTypeCheckConfig,
    ) -> V<WordWithBits<32>> {
        rt::local!(end_label, turboshaft_Label_6dde7<WordWithBits<32>>);
        turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_Assembler_GraphVisitor_c47c_ptr(
            end_label,
            Self::Asm::<Assembler_GraphVisitor_c47c>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _end_label = rt::guard(end_label);
        Self::turboshaft_EmitWasmTypeCheckRtt_Lambda_Lambda_V_Object_V_Map_WasmTypeCheckConfig_bool_Lambda__0a135(
            this,
            object,
            rtt.value(),
            config,
            false,
            WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1083::<
                MachineOptimizationReducer<EmitProjectionReducer_3688>,
            > {
                this_: this,
                end_label,
            },
            WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1091::<
                MachineOptimizationReducer<EmitProjectionReducer_3688>,
            > {
                this_: this,
                end_label,
            },
        );
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_2f42e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, end_label, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Word32(&raw mut parts);
        *result
    }

    /// Checks that {map} is the map of a Wasm object (one of the Wasm object
    /// instance types, or a WasmCustomMap); otherwise, the type check fails: this
    /// early exit is passed to {early_exit_handler} (see EmitWasmTypeCheckRtt).
    #[inline]
    pub unsafe fn turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_6ceb6(
        this: *mut Self,
        map: V<Map>,
        early_exit_handler: *mut WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1053<
            MachineOptimizationReducer<EmitProjectionReducer_3688>,
        >,
    ) {
        let instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadInstanceTypeField_V_Map_ab708(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                    .base_GraphVisitor_f667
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
        let comparison_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b0f47(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32));
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_60e2>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_63d98(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_05884(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_acf9b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new((instance_types::LAST_WASM_OBJECT_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32) as u32), ConstOrV_Word32_u32::new_Word32(comparison_value)), branch_hint::kFalse), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1053::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_115d9(early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1a34f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(comparison_value), ConstOrV_Word32_u32::new((instance_types::WASM_CUSTOM_MAP_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32) as u32)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducer_3688>> { negated: true, result_value: false, _of: std::marker::PhantomData });
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_6cba6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_4907f(
        this: *mut Self,
        map: V<Map>,
        early_exit_handler: *mut WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1083<
            MachineOptimizationReducer<EmitProjectionReducer_3688>,
        >,
    ) {
        let instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadInstanceTypeField_V_Map_ab708(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                    .base_GraphVisitor_f667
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
        let comparison_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b0f47(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32));
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_60e2>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_63d98(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_05884(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_acf9b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new((instance_types::LAST_WASM_OBJECT_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32) as u32), ConstOrV_Word32_u32::new_Word32(comparison_value)), branch_hint::kFalse), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1083::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_4714b(early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1a34f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(comparison_value), ConstOrV_Word32_u32::new((instance_types::WASM_CUSTOM_MAP_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32) as u32)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducer_3688>> { negated: true, result_value: false, _of: std::marker::PhantomData });
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_6cba6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_6954c(
        this: *mut Self,
        map: V<Map>,
        early_exit_handler: *mut WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1253<
            MachineOptimizationReducer<EmitProjectionReducer_3688>,
        >,
    ) {
        let instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadInstanceTypeField_V_Map_ab708(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                    .base_GraphVisitor_f667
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
        let comparison_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b0f47(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32));
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_60e2>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_63d98(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_05884(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_acf9b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new((instance_types::LAST_WASM_OBJECT_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32) as u32), ConstOrV_Word32_u32::new_Word32(comparison_value)), branch_hint::kFalse), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1253::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_7ffbd(early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1a34f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(comparison_value), ConstOrV_Word32_u32::new((instance_types::WASM_CUSTOM_MAP_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32) as u32)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducer_3688>> { negated: true, result_value: false, _of: std::marker::PhantomData });
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_6cba6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmObjectCheck_Lambda_V_Map_Lambda_ref_1109_be903(
        this: *mut Self,
        map: V<Map>,
        early_exit_handler: *mut WasmLoweringReducer_RejectNonWasmObject_Lambda<
            MachineOptimizationReducer<EmitProjectionReducer_3688>,
        >,
    ) {
        let instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadInstanceTypeField_V_Map_ab708(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                    .base_GraphVisitor_f667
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
        let comparison_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b0f47(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32));
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_60e2>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_63d98(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_05884(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_acf9b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new((instance_types::LAST_WASM_OBJECT_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32) as u32), ConstOrV_Word32_u32::new_Word32(comparison_value)), branch_hint::kFalse), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    WasmLoweringReducer_RejectNonWasmObject_Lambda::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_ac708(early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1a34f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(comparison_value), ConstOrV_Word32_u32::new((instance_types::WASM_CUSTOM_MAP_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32) as u32)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducer_3688>> { negated: true, result_value: false, _of: std::marker::PhantomData });
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_6cba6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmObjectCheck_Lambda_V_Map_Lambda_ref_1109_a3f5f(
        this: *mut Self,
        map: V<Map>,
        early_exit_handler: *mut WasmLoweringReducer_TrapOnNonWasmObject_Lambda<
            MachineOptimizationReducer<EmitProjectionReducer_3688>,
        >,
    ) {
        let instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadInstanceTypeField_V_Map_ab708(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                    .base_GraphVisitor_f667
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
        let comparison_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b0f47(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32));
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_60e2>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_63d98(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_05884(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_acf9b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new((instance_types::LAST_WASM_OBJECT_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32) as u32), ConstOrV_Word32_u32::new_Word32(comparison_value)), branch_hint::kFalse), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    WasmLoweringReducer_TrapOnNonWasmObject_Lambda::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_ca408(early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1a34f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(comparison_value), ConstOrV_Word32_u32::new((instance_types::WASM_CUSTOM_MAP_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32) as u32)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducer_3688>> { negated: true, result_value: false, _of: std::marker::PhantomData });
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_6cba6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    /// Emits the checks of a type check or cast against {rtt}. Each check that
    /// can determine the result early is passed to {early_exit_handler}, with its
    /// condition and an EarlyExitConfig. The last comparison, which determines
    /// the result otherwise, is passed to {result_handler}.
    /// With {skip_failing_null_check}, there is no check for null when null
    /// fails the type check (for casts with --wasm-skip-null-checks).
    #[inline]
    pub unsafe fn turboshaft_EmitWasmTypeCheckRtt_Lambda_Lambda_V_Object_V_Map_WasmTypeCheckConfig_bool_Lambda__c9517(
        this: *mut Self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        mut early_exit_handler: WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1053<
            MachineOptimizationReducer<EmitProjectionReducer_3688>,
        >,
        result_handler: WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1069<
            MachineOptimizationReducer<EmitProjectionReducer_3688>,
        >,
    ) {
        let rtt_depth = GetSubtypingDepth((*this).module_, config.to.ref_index());
        let object_can_be_i31 = config.from.base.can_be_i31();
        let is_cast_from_any = config.from.base.is_reference_to(generic_kind::kAny);
        // Non-shared anyref may contain shared objects.
        let shared_base = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(
            (*v8_flags.p()).wasm_shared.to_bool()
                && (*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&config.from.base.is_shared())
                    || config.from.base.is_reference_to(generic_kind::kAny)),
        );
        let only_needs_not_smi_check = !config.to.base.can_be_i31()
            && IsHeapSubtypeOf(config.from.AsNonI31().heap_type(), config.to.heap_type(), (*this).module_)
            && !(TypeDefinition::has_descriptor(WasmModule::type_((*this).module_, config.to.ref_index()))
                && config.exactness == kExactMatchOnly);
        if config.from.base.is_nullable()
            && if config.to.base.is_nullable() { !only_needs_not_smi_check } else { !skip_failing_null_check }
        {
            WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1053::<
                MachineOptimizationReducer<EmitProjectionReducer_3688>,
            >::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_115d9(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsNull_V_Object_ValueType_b1b08(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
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
                    branch_hint::kFalse,
                ),
                WasmLoweringReducer_EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducer_3688>> {
                    negated: false,
                    result_value: config.to.base.is_nullable(),
                    _of: std::marker::PhantomData,
                },
            );
        }
        if only_needs_not_smi_check {
            WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1069::<
                MachineOptimizationReducer<EmitProjectionReducer_3688>,
            >::turboshaft_call_V_Word32_const_1d953(
                &raw const result_handler,
                if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1a34f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsSmi_V_Object_1618d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object)), ConstOrV_Word32_u32::new(0))
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Constant_i32_30900(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                            .base_GraphVisitor_f667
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
            WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1053::<
                MachineOptimizationReducer<EmitProjectionReducer_3688>,
            >::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_115d9(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsSmi_V_Object_1618d(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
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
                    branch_hint::kNone,
                ),
                WasmLoweringReducer_EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducer_3688>> {
                    negated: false,
                    result_value: config.to.base.can_be_i31(),
                    _of: std::marker::PhantomData,
                },
            );
        }
        let map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadMapField_V_Object_SharedFlag_0b6ea(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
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
                shared_base,
            );
        if config.exactness == kExactMatchOnly {
            WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1069::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_call_V_Word32_const_1d953(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_99a99(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(rtt)));
        } else if config.exactness == kExactMatchLastSupertype {
            // This only used for custom descriptors, and only structs can have them.
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_6ceb6(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let maybe_match = Self::turboshaft_LoadImmediateSuperRTT_V_Map_78cdd(this, map);
            WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1069::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_call_V_Word32_const_1d953(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_99a99(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(maybe_match), V::<MaybeObject>::new_T::<Map>(rtt)));
        } else {
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1053::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_115d9(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_99a99(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(rtt)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducer_3688>> { negated: false, result_value: true, _of: std::marker::PhantomData });
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_6ceb6(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let type_info =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadWasmTypeInfo_V_Map_d505f(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                        .base_GraphVisitor_f667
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
                let supertypes_length = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_UntagSmi_V_Smi_c32d6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<Smi>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, type_info.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedSigned(), offset_of!(WasmTypeInfo, supertypes_length_) as i32)));
                WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1053::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_115d9(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_acf9b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(rtt_depth as u32), ConstOrV_Word32_u32::new_Word32(supertypes_length)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducer_3688>> { negated: true, result_value: false, _of: std::marker::PhantomData });
            }
            let maybe_match = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, type_info.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), WasmTypeInfo::kSupertypesOffset.wrapping_add(kTaggedSize.wrapping_mul(rtt_depth))));
            WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1069::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_call_V_Word32_const_1d953(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_99a99(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(maybe_match), V::<MaybeObject>::new_T::<Map>(rtt)));
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmTypeCheckRtt_Lambda_Lambda_V_Object_V_Map_WasmTypeCheckConfig_bool_Lambda__0a135(
        this: *mut Self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        mut early_exit_handler: WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1083<
            MachineOptimizationReducer<EmitProjectionReducer_3688>,
        >,
        result_handler: WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1091<
            MachineOptimizationReducer<EmitProjectionReducer_3688>,
        >,
    ) {
        let rtt_depth = GetSubtypingDepth((*this).module_, config.to.ref_index());
        let object_can_be_i31 = config.from.base.can_be_i31();
        let is_cast_from_any = config.from.base.is_reference_to(generic_kind::kAny);
        // Non-shared anyref may contain shared objects.
        let shared_base = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(
            (*v8_flags.p()).wasm_shared.to_bool()
                && (*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&config.from.base.is_shared())
                    || config.from.base.is_reference_to(generic_kind::kAny)),
        );
        let only_needs_not_smi_check = !config.to.base.can_be_i31()
            && IsHeapSubtypeOf(config.from.AsNonI31().heap_type(), config.to.heap_type(), (*this).module_)
            && !(TypeDefinition::has_descriptor(WasmModule::type_((*this).module_, config.to.ref_index()))
                && config.exactness == kExactMatchOnly);
        if config.from.base.is_nullable()
            && if config.to.base.is_nullable() { !only_needs_not_smi_check } else { !skip_failing_null_check }
        {
            WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1083::<
                MachineOptimizationReducer<EmitProjectionReducer_3688>,
            >::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_4714b(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsNull_V_Object_ValueType_b1b08(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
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
                    branch_hint::kFalse,
                ),
                WasmLoweringReducer_EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducer_3688>> {
                    negated: false,
                    result_value: config.to.base.is_nullable(),
                    _of: std::marker::PhantomData,
                },
            );
        }
        if only_needs_not_smi_check {
            WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1091::<
                MachineOptimizationReducer<EmitProjectionReducer_3688>,
            >::turboshaft_call_V_Word32_const_64b64(
                &raw const result_handler,
                if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1a34f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsSmi_V_Object_1618d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object)), ConstOrV_Word32_u32::new(0))
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Constant_i32_30900(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                            .base_GraphVisitor_f667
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
            WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1083::<
                MachineOptimizationReducer<EmitProjectionReducer_3688>,
            >::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_4714b(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsSmi_V_Object_1618d(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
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
                    branch_hint::kNone,
                ),
                WasmLoweringReducer_EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducer_3688>> {
                    negated: false,
                    result_value: config.to.base.can_be_i31(),
                    _of: std::marker::PhantomData,
                },
            );
        }
        let map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadMapField_V_Object_SharedFlag_0b6ea(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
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
                shared_base,
            );
        if config.exactness == kExactMatchOnly {
            WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1091::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_call_V_Word32_const_64b64(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_99a99(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(rtt)));
        } else if config.exactness == kExactMatchLastSupertype {
            // This only used for custom descriptors, and only structs can have them.
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_4907f(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let maybe_match = Self::turboshaft_LoadImmediateSuperRTT_V_Map_78cdd(this, map);
            WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1091::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_call_V_Word32_const_64b64(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_99a99(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(maybe_match), V::<MaybeObject>::new_T::<Map>(rtt)));
        } else {
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1083::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_4714b(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_99a99(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(rtt)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducer_3688>> { negated: false, result_value: true, _of: std::marker::PhantomData });
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_4907f(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let type_info =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadWasmTypeInfo_V_Map_d505f(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                        .base_GraphVisitor_f667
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
                let supertypes_length = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_UntagSmi_V_Smi_c32d6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<Smi>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, type_info.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedSigned(), offset_of!(WasmTypeInfo, supertypes_length_) as i32)));
                WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1083::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_4714b(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_acf9b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(rtt_depth as u32), ConstOrV_Word32_u32::new_Word32(supertypes_length)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducer_3688>> { negated: true, result_value: false, _of: std::marker::PhantomData });
            }
            let maybe_match = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, type_info.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), WasmTypeInfo::kSupertypesOffset.wrapping_add(kTaggedSize.wrapping_mul(rtt_depth))));
            WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1091::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_call_V_Word32_const_64b64(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_99a99(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(maybe_match), V::<MaybeObject>::new_T::<Map>(rtt)));
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmTypeCheckRtt_Lambda_Lambda_V_Object_V_Map_WasmTypeCheckConfig_bool_Lambda__4b0c1(
        this: *mut Self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        mut early_exit_handler: WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1253<
            MachineOptimizationReducer<EmitProjectionReducer_3688>,
        >,
        result_handler: WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1262<
            MachineOptimizationReducer<EmitProjectionReducer_3688>,
        >,
    ) {
        let rtt_depth = GetSubtypingDepth((*this).module_, config.to.ref_index());
        let object_can_be_i31 = config.from.base.can_be_i31();
        let is_cast_from_any = config.from.base.is_reference_to(generic_kind::kAny);
        // Non-shared anyref may contain shared objects.
        let shared_base = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(
            (*v8_flags.p()).wasm_shared.to_bool()
                && (*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&config.from.base.is_shared())
                    || config.from.base.is_reference_to(generic_kind::kAny)),
        );
        let only_needs_not_smi_check = !config.to.base.can_be_i31()
            && IsHeapSubtypeOf(config.from.AsNonI31().heap_type(), config.to.heap_type(), (*this).module_)
            && !(TypeDefinition::has_descriptor(WasmModule::type_((*this).module_, config.to.ref_index()))
                && config.exactness == kExactMatchOnly);
        if config.from.base.is_nullable()
            && if config.to.base.is_nullable() { !only_needs_not_smi_check } else { !skip_failing_null_check }
        {
            WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1253::<
                MachineOptimizationReducer<EmitProjectionReducer_3688>,
            >::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_7ffbd(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsNull_V_Object_ValueType_b1b08(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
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
                    branch_hint::kFalse,
                ),
                WasmLoweringReducer_EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducer_3688>> {
                    negated: false,
                    result_value: config.to.base.is_nullable(),
                    _of: std::marker::PhantomData,
                },
            );
        }
        if only_needs_not_smi_check {
            WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1262::<
                MachineOptimizationReducer<EmitProjectionReducer_3688>,
            >::turboshaft_call_V_Word32_const_4192a(
                &raw const result_handler,
                if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1a34f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsSmi_V_Object_1618d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, object)), ConstOrV_Word32_u32::new(0))
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Word32Constant_i32_30900(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                            .base_GraphVisitor_f667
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
            WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1253::<
                MachineOptimizationReducer<EmitProjectionReducer_3688>,
            >::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_7ffbd(
                &raw const early_exit_handler,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_IsSmi_V_Object_1618d(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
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
                    branch_hint::kNone,
                ),
                WasmLoweringReducer_EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducer_3688>> {
                    negated: false,
                    result_value: config.to.base.can_be_i31(),
                    _of: std::marker::PhantomData,
                },
            );
        }
        let map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadMapField_V_Object_SharedFlag_0b6ea(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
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
                shared_base,
            );
        if config.exactness == kExactMatchOnly {
            WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1262::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_call_V_Word32_const_4192a(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_99a99(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(rtt)));
        } else if config.exactness == kExactMatchLastSupertype {
            // This only used for custom descriptors, and only structs can have them.
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_6954c(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let maybe_match = Self::turboshaft_LoadImmediateSuperRTT_V_Map_78cdd(this, map);
            WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1262::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_call_V_Word32_const_4192a(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_99a99(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(maybe_match), V::<MaybeObject>::new_T::<Map>(rtt)));
        } else {
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1253::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_7ffbd(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_99a99(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(rtt)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducer_3688>> { negated: false, result_value: true, _of: std::marker::PhantomData });
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_6954c(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let type_info =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_LoadWasmTypeInfo_V_Map_d505f(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                        .base_GraphVisitor_f667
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
                let supertypes_length = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_UntagSmi_V_Smi_c32d6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<Smi>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, type_info.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedSigned(), offset_of!(WasmTypeInfo, supertypes_length_) as i32)));
                WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1253::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_7ffbd(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_acf9b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(rtt_depth as u32), ConstOrV_Word32_u32::new_Word32(supertypes_length)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducer_3688>> { negated: true, result_value: false, _of: std::marker::PhantomData });
            }
            let maybe_match = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, type_info.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), WasmTypeInfo::kSupertypesOffset.wrapping_add(kTaggedSize.wrapping_mul(rtt_depth))));
            WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1262::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_call_V_Word32_const_4192a(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_99a99(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(maybe_match), V::<MaybeObject>::new_T::<Map>(rtt)));
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ShouldLowerIntoBranch_OpIndex_WasmTypeCheckOp_ref_189ad(
        this: *mut Self,
        ig_index: OpIndex,
        check: *const WasmTypeCheckOp,
    ) -> bool {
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
        let block = GraphVisitor_f667::current_input_block(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667,
        );
        if !Block::Contains(block, ig_index) {
            return false;
        }
        let branch = Operation::turboshaft_TryCast_const_1024_c504d::<
            BranchOp,
            { OperationT::<BranchOp>::turboshaft_opcode_5cf51 },
        >(Block::turboshaft_LastOperation_Graph_ref_const_7c866(
            block,
            Assembler_GraphVisitor_c47c::input_graph(Self::Asm::<Assembler_GraphVisitor_c47c>(this)),
        ));
        !branch.is_null() && BranchOp::condition(branch).base.op_eq(ig_index)
    }

    /// Same checks as ReduceWasmTypeCheckRtt, jumping to {if_true} or {if_false}
    /// instead of producing a value.
    #[inline]
    pub unsafe fn turboshaft_BranchOnWasmTypeCheckRtt_V_Object_V_Map_WasmTypeCheckConfig_Block_ptr_Bl_965f7(
        this: *mut Self,
        object: V<Object>,
        rtt: V<Map>,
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
            WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1253::<
                MachineOptimizationReducer<EmitProjectionReducer_3688>,
            > {
                this_: this,
                if_true,
                if_false,
            },
            WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1262::<
                MachineOptimizationReducer<EmitProjectionReducer_3688>,
            > {
                this_: this,
                if_true,
                if_false,
                hint,
            },
        );
    }

    #[inline]
    pub unsafe fn turboshaft_LowerGlobalSetOrGet_V_WasmTrustedInstanceData_V_Any_WasmGlobal_ptr__7ee72(
        this: *mut Self,
        instance: V<WasmTrustedInstanceData>,
        value: V<Any>,
        global: *const WasmGlobal,
        mode: WasmLoweringReducer_GlobalMode,
    ) -> OpIndex {
        let is_mutable = (*global).mutability;
        if is_mutable && (*global).imported {
            let buffers = V::<FixedArray>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, instance.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), WasmTrustedInstanceData::kImportedMutableGlobalsBuffersOffset as i32));
            let offsets = V::<FixedArray>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, instance.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), WasmTrustedInstanceData::kImportedMutableGlobalsOffsetsOffset as i32));
            let buffer = V_Union_ByteArray_FixedArray::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, buffers.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::AnyTagged(), <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049((*global).mutable_imported_global_index as i32)));
            let offset_from_tagged_buffer = AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ChangeUint32ToUintPtr_V_Word32_1ba6f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_90297(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, offsets.base, OptionalOpIndex::new_OpIndex(OpIndex::Invalid()), LoadOp_Kind::TaggedBase(), MemoryRepresentation::Uint32(), FixedIntegerArrayBase::<u32, ByteArray>::internal_OffsetOfElementAt_i32_4446f((*global).mutable_imported_global_index as i32), 0)));
            // Note: We need to use `{Load,Store}Op::Kind::TaggedBase()` below for
            // correct typing, but that automatically subtracts `kHeapObjectTag` so we
            // explicitly add it back as immediate offset.
            // This results in a more compact memory operand (no immediate).
            if mode == wasm_lowering_reducer_global_mode::kLoad {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_90297(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, buffer.base, OptionalOpIndex::new_OpIndex(offset_from_tagged_buffer.base), LoadOp_Kind::TaggedBase(), Self::RepresentationFor(this, (*global).type_, true), kHeapObjectTag, 0);
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_d2c59(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, buffer.base, OptionalOpIndex::new_OpIndex(offset_from_tagged_buffer.base), value.base, LoadOp_Kind::TaggedBase(), Self::RepresentationFor(this, (*global).type_, true), if (*global).type_.base.is_ref() { kFullWriteBarrier } else { kNoWriteBarrier }, kHeapObjectTag, 0, false, kTrustedPointerNullTag);
            }
            OpIndex::Invalid()
        } else if (*global).type_.base.is_ref() {
            let buffer = V::<FixedArray>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, instance.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), WasmTrustedInstanceData::kTaggedGlobalsBufferOffset as i32));
            let offset = <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(
                *(*global).index_in_buffer() as i32,
            );
            if mode == wasm_lowering_reducer_global_mode::kLoad {
                let mut load_kind = LoadOp_Kind::TaggedBase();
                if !is_mutable {
                    load_kind = load_kind.Immutable();
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, buffer.base, load_kind, MemoryRepresentation::AnyTagged(), offset)
            } else {
                // TODO(jkummerow): Set {WriteBarrierKind::kPointerWriteBarrier} when
                // we know that {value} cannot be a Smi.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_d6b12(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, buffer.base, value.base, LoadOp_Kind::TaggedBase(), MemoryRepresentation::AnyTagged(), kFullWriteBarrier, offset, false, kTrustedPointerNullTag);
                OpIndex::Invalid()
            }
        } else {
            let buffer = V::<ByteArray>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, instance.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), WasmTrustedInstanceData::kUntaggedGlobalsBufferOffset as i32));
            let offset = <PrimitiveArrayBase<ByteArray, u8>>::internal_OffsetOfElementAt_i32_f163e(
                *(*global).index_in_buffer() as i32,
            );
            if mode == wasm_lowering_reducer_global_mode::kLoad {
                let mut load_kind = LoadOp_Kind::TaggedBase();
                if !is_mutable {
                    load_kind = load_kind.Immutable();
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_0aad5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, buffer.base, load_kind, Self::RepresentationFor(this, (*global).type_, true), offset)
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_d6b12(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, buffer.base, value.base, LoadOp_Kind::TaggedBase(), Self::RepresentationFor(this, (*global).type_, true), kNoWriteBarrier, offset, false, kTrustedPointerNullTag);
                OpIndex::Invalid()
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_RejectNonWasmObject_V_Map_Label_Word32_ref_67f80(
        this: *mut Self,
        map: V<Map>,
        result_label: *mut turboshaft_Label_6dde7<WordWithBits<32>>,
    ) {
        Self::turboshaft_EmitWasmObjectCheck_Lambda_V_Map_Lambda_ref_1109_be903(
            this,
            map,
            &mut WasmLoweringReducer_RejectNonWasmObject_Lambda::<
                MachineOptimizationReducer<EmitProjectionReducer_3688>,
            > {
                this_: this,
                result_label,
            },
        );
    }

    #[inline]
    pub unsafe fn turboshaft_TrapOnNonWasmObject_V_Map_OptionalV_EagerFrameState_7cdb8(
        this: *mut Self,
        map: V<Map>,
        frame_state: OptionalV<EagerFrameState>,
    ) {
        Self::turboshaft_EmitWasmObjectCheck_Lambda_V_Map_Lambda_ref_1109_a3f5f(
            this,
            map,
            &mut WasmLoweringReducer_TrapOnNonWasmObject_Lambda::<
                MachineOptimizationReducer<EmitProjectionReducer_3688>,
            > {
                this_: this,
                frame_state,
            },
        );
    }
}

impl WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f> {
    #[inline]
    pub unsafe fn turboshaft_ctor_67627(this: *mut Self) {
        StringEscapeAnalysisReducer_6c3f::ctor(this as *mut StringEscapeAnalysisReducer_6c3f);
        (*this).module_ = PipelineData::wasm_module(Assembler_GraphVisitor_bef9::data(Self::Asm::<
            Assembler_GraphVisitor_bef9,
        >(this)));
        (*this).null_check_strategy_ = if IsTrapHandlerEnabled()
            && PipelineData::is_wasm(Assembler_GraphVisitor_bef9::data(Self::Asm::<Assembler_GraphVisitor_bef9>(this)))
        {
            null_check_strategy::kTrapHandler
        } else {
            null_check_strategy::kExplicit
        };
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_dc55f(this: *mut Self) {
        StringEscapeAnalysisReducer_6c3f::dtor(this as *mut StringEscapeAnalysisReducer_6c3f);
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceGlobalGet_V_WasmTrustedInstanceData_WasmGlobal_ptr_b57e7(
        this: *mut Self,
        instance: V<WasmTrustedInstanceData>,
        global: *const WasmGlobal,
    ) -> V<Any> {
        V::<Any>::new_OpIndex(
            Self::turboshaft_LowerGlobalSetOrGet_V_WasmTrustedInstanceData_V_Any_WasmGlobal_ptr__a670c(
                this,
                instance,
                V::<Any>::new_OpIndex(OpIndex::Invalid()),
                global,
                wasm_lowering_reducer_global_mode::kLoad,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceGlobalSet_V_WasmTrustedInstanceData_V_Any_WasmGlobal_ptr_964cb(
        this: *mut Self,
        instance: V<WasmTrustedInstanceData>,
        value: V<Any>,
        global: *const WasmGlobal,
    ) -> OpIndex {
        Self::turboshaft_LowerGlobalSetOrGet_V_WasmTrustedInstanceData_V_Any_WasmGlobal_ptr__a670c(
            this,
            instance,
            value,
            global,
            wasm_lowering_reducer_global_mode::kStore,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceRootConstant_RootIndex_2629c(this: *mut Self, index: RootIndex) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadRootRegister_8f325(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base), LoadOp_Kind::RawAligned().Immutable(), MemoryRepresentation::AnyUncompressedTagged(), IsolateData::root_slot_offset(index))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceIsRootConstant_OpIndex_RootIndex_dc81e(
        this: *mut Self,
        object: OpIndex,
        index: RootIndex,
    ) -> V<WordWithBits<32>> {
        if RootsTable::IsReadOnly(index) {
            let root = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_BitcastWordPtrToTagged_Object_ConstOrV_Word64_usize_2126_de3b4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_UintPtrConstant_usize_3049f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, crate::static_roots::AddressOf(index) as usize)));
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9b00f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_OpIndex(object), V::<MaybeObject>::new_T::<Object>(root));
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9b00f(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V::<MaybeObject>::new_OpIndex(object),
            V::<MaybeObject>::new_T::<HeapObject>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_RootConstant_RootIndex_5558e(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceNull_ValueType_5045e(this: *mut Self, type_: ValueType) -> OpIndex {
        let index: RootIndex = if type_.base.use_wasm_null() { root_index::kWasmNull } else { root_index::kNullValue };
        Self::turboshaft_ReduceRootConstant_RootIndex_2629c(this, index)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceIsNull_OpIndex_ValueType_24dfc(
        this: *mut Self,
        object: OpIndex,
        type_: ValueType,
    ) -> V<WordWithBits<32>> {
        let index: RootIndex = if type_.base.use_wasm_null() { root_index::kWasmNull } else { root_index::kNullValue };
        Self::turboshaft_ReduceIsRootConstant_OpIndex_RootIndex_dc81e(this, object, index)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceAssertNotNull_V_Object_OptionalV_EagerFrameState_ValueType_Tr_8a0dc(
        this: *mut Self,
        object: V<Object>,
        frame_state: OptionalV<EagerFrameState>,
        type_: ValueType,
        trap_id: TrapId,
    ) -> V<Object> {
        if trap_id == trap_id::kTrapNullDereference {
            if (*v8_flags.p()).wasm_skip_null_checks.to_bool() {
                return object;
            }
            // Use an explicit null check if
            // (1) we cannot use trap handler or
            // (2) the object might be a Smi (anyref, externref, exnref) or
            // (3) null checks for the object's type must check for JS null.
            let use_explicit_check = (*this).null_check_strategy_ == null_check_strategy::kExplicit
                || type_.base.can_be_i31()
                || IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    kWasmExnRef.AsNonNull().base.to_ValueType(),
                    type_.AsNonShared(),
                    (*this).module_,
                )
                || !type_.base.use_wasm_null();
            if !use_explicit_check {
                let mut load_kind = LoadOp_Kind::TrapOnNull();
                if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&type_.base.is_shared()) {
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
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object.base, load_kind, MemoryRepresentation::TaggedPointer(), offset_of!(HeapObject, map_) as i32);
                return object;
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_df6a7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsNull_V_Object_ValueType_10847(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object, type_)), frame_state, trap_id);
        object
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_84565(
        this: *mut Self,
        rtts: V<FixedArray>,
        type_index: ModuleTypeIndex,
    ) -> V<Map> {
        let map_offset = FixedArray::OffsetOfDataStart_FixedArray()
            .wrapping_add((type_index.base.index as i32).wrapping_mul(kTaggedSize));
        V::<Map>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, rtts.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::AnyTagged(), map_offset))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmTypeCheck_V_Object_OptionalV_Map_WasmTypeCheckConfig_869f7(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        config: WasmTypeCheckConfig,
    ) -> V<WordWithBits<32>> {
        if rtt.base.has_value() {
            Self::turboshaft_ReduceWasmTypeCheckRtt_V_Object_OptionalV_Map_WasmTypeCheckConfig_2e28c(
                this, object, rtt, config,
            )
        } else {
            Self::turboshaft_ReduceWasmTypeCheckAbstract_V_Object_WasmTypeCheckConfig_abdc3(this, object, config)
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphWasmTypeCheck_V_Word32_WasmTypeCheckOp_ref_04cbd(
        this: *mut Self,
        ig_index: V<WordWithBits<32>>,
        check: *const WasmTypeCheckOp,
    ) -> V<WordWithBits<32>> {
        if Self::turboshaft_ShouldLowerIntoBranch_OpIndex_WasmTypeCheckOp_ref_c0732(this, ig_index.base, check) {
            return V::<WordWithBits<32>>::Invalid();
        }
        V::<WordWithBits<32>>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_0cb1>::turboshaft_ReduceInputGraphWasmTypeCheck_OpIndex_WasmTypeCheckOp_ref_d5be3(this as *mut UniformReducerAdapter<ValueNumberingReducer_0cb1>, ig_index.base, check))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphBranch_V_None__BranchOp_ref_c21ba(
        this: *mut Self,
        ig_index: V<None_>,
        branch: *const BranchOp,
    ) -> V<None_> {
        let check = Operation::turboshaft_TryCast_const_1024_c504d::<
            WasmTypeCheckOp,
            { OperationT::<WasmTypeCheckOp>::turboshaft_opcode_d621c },
        >(Graph::Get_const(
            Assembler_GraphVisitor_bef9::input_graph(Self::Asm::<Assembler_GraphVisitor_bef9>(this)),
            BranchOp::condition(branch).base,
        ));
        if check.is_null()
            || !Self::turboshaft_ShouldLowerIntoBranch_OpIndex_WasmTypeCheckOp_ref_c0732(
                this,
                BranchOp::condition(branch).base,
                check,
            )
        {
            return V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_0cb1>::turboshaft_ReduceInputGraphBranch_OpIndex_BranchOp_ref_8992e(this as *mut UniformReducerAdapter<ValueNumberingReducer_0cb1>, ig_index.base, branch));
        }
        // The type check was skipped when visiting it.
        Self::turboshaft_BranchOnWasmTypeCheckRtt_V_Object_V_Map_WasmTypeCheckConfig_Block_ptr_Bl_49cce(this, GraphVisitor::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::turboshaft_MapToNewGraph_T_i32_263_436ed::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f, WasmTypeCheckOp::object(check), -1), GraphVisitor::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::turboshaft_MapToNewGraph_T_i32_263_436ed::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f, WasmTypeCheckOp::rtt(check).value(), -1), (*check).config, GraphVisitor::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::MapToNewGraph(&raw const (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f, (*branch).if_true), GraphVisitor::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::MapToNewGraph(&raw const (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f, (*branch).if_false), (*branch).hint);
        V::<None_>::Invalid()
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmTypeCast_V_Object_OptionalV_Map_OptionalV_EagerFrameStat_ba875(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        if rtt.base.has_value() {
            Self::turboshaft_ReduceWasmTypeCastRtt_V_Object_OptionalV_Map_OptionalV_EagerFrameStat_cc4c1(
                this,
                object,
                rtt,
                frame_state,
                config,
            )
        } else {
            Self::turboshaft_ReduceWasmTypeCastAbstract_V_Object_OptionalV_EagerFrameState_WasmTypeChec_6ecdb(
                this,
                object,
                frame_state,
                config,
            )
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceAnyConvertExtern_V_Object_SharedFlag_bool_9d706(
        this: *mut Self,
        object: V<Object>,
        is_shared: StrongAlias<SharedFlagTag, bool>,
        is_nullable: bool,
    ) -> V<Object> {
        rt::local!(end_label, turboshaft_Label_6dde7<Object>);
        turboshaft_Label_6dde7::<Object>::ctor_Assembler_GraphVisitor_bef9_ptr(
            end_label,
            Self::Asm::<Assembler_GraphVisitor_bef9>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _end_label = rt::guard(end_label);
        rt::local!(null_label, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_5bb9(
            null_label,
            Self::Asm::<Assembler_GraphVisitor_bef9>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _null_label = rt::guard(null_label);
        rt::local!(smi_label, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_5bb9(
            smi_label,
            Self::Asm::<Assembler_GraphVisitor_bef9>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _smi_label = rt::guard(smi_label);
        rt::local!(int_to_smi_label, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_5bb9(
            int_to_smi_label,
            Self::Asm::<Assembler_GraphVisitor_bef9>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _int_to_smi_label = rt::guard(int_to_smi_label);
        rt::local!(heap_number_label, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_5bb9(
            heap_number_label,
            Self::Asm::<Assembler_GraphVisitor_bef9>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _heap_number_label = rt::guard(heap_number_label);
        rt::local!(custom_map_wrapper_label, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_5bb9(
            custom_map_wrapper_label,
            Self::Asm::<Assembler_GraphVisitor_bef9>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _custom_map_wrapper_label = rt::guard(custom_map_wrapper_label);
        if is_nullable {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_599fd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsNull_V_Object_ValueType_10847(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object, kWasmExternRef.base.to_ValueType()), branch_hint::kNone), null_label, rt::zeroed!(__Cr_tuple_ae173));
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_599fd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsSmi_V_Object_75a6e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object), branch_hint::kNone), smi_label, rt::zeroed!(__Cr_tuple_ae173));
        // We don't need to mark the object as potentially-shared because we put
        // TSan annotations on the any->extern conversion.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_599fd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_bd6c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object, instance_types::HEAP_NUMBER_TYPE, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)), branch_hint::kNone), heap_number_label, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_599fd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_bd6c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object, instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)), branch_hint::kNone), custom_map_wrapper_label, rt::zeroed!(__Cr_tuple_ae173));
        // For anything else, just pass through the value.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_aec23::<
            Object,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(object),
        );
        if is_nullable {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_602e1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, null_label, SourceLocation::CurrentIfDebug());
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_aec23::<
                Object,
            >(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
                &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<HeapObject>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter_f57e>,
                >::turboshaft_Null_ValueType_68ad6(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
        // Canonicalize SMI.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_602e1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, smi_label, SourceLocation::CurrentIfDebug());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_aec23::<
            Object,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(object),
        );
        // Convert HeapNumber to SMI if possible.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_602e1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, heap_number_label, SourceLocation::CurrentIfDebug());
        let float_value =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadHeapNumberValue_V_HeapNumber_77344(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V::<HeapNumber>::Cast_T::<Object>(object),
            );
        // Check range of float value.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_e1747::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_7a57d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(float_value), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Float64Constant_f64_bd575(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, kInt31MinValue as f64))), branch_hint::kNone), end_label, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(object));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_e1747::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_7a57d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Float64Constant_f64_bd575(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, kInt31MaxValue as f64)), ConstOrV_Float64_f64::new_Float64(float_value)), branch_hint::kNone), end_label, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(object));
        // Check if value is -0.
        let float_bits = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_BitcastFloat64ToWord64_ConstOrV_Float64_f64_54c3a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(float_value));
        let is_minus_zero = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_ac44d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(float_bits), ConstOrV_Word64_usize::new(kMinusZeroBits as usize));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_e1747::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(is_minus_zero, branch_hint::kNone), end_label, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(object));
        // Check if value is integral.
        let int_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TruncateFloat64ToInt32OverflowUndefined_ConstOrV_Float64_f64_f4b97(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(float_value));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_599fd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_7a295(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(float_value), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_97ea1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(int_value)))), branch_hint::kNone), int_to_smi_label, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_aec23::<
            Object,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(object),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_602e1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, int_to_smi_label, SourceLocation::CurrentIfDebug());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_aec23::<
            Object,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<Smi>(AssemblerOpInterface::<
                ReducerBase<GraphEmitter_f57e>,
            >::turboshaft_TagSmi_ConstOrV_Word32_u32_1e3de(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_602e1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, custom_map_wrapper_label, SourceLocation::CurrentIfDebug());
        let custom_map = V::<WasmCustomMap>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), offset_of!(WasmCustomMapWrapper, wrapped_) as i32));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_aec23::<
            Object,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<WasmCustomMap>(custom_map),
        );
        let mut parts_6 = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Label_Object_ref_SourceLocation_5684_14410(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, end_label, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Object(&raw mut parts_6);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceExternConvertAny_V_Object_bool_3ac60(
        this: *mut Self,
        object: V<Object>,
        is_nullable: bool,
    ) -> V<Object> {
        rt::local!(end, turboshaft_Label_6dde7<Object>);
        turboshaft_Label_6dde7::<Object>::ctor_Assembler_GraphVisitor_bef9_ptr(
            end,
            Self::Asm::<Assembler_GraphVisitor_bef9>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _end = rt::guard(end);
        if is_nullable {
            {
                let mut state =
                    rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_f57e>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_8ab5f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_32d56(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsNull_V_Object_ValueType_10847(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object, kWasmAnyRef.base.to_ValueType()), branch_hint::kNone), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_aec23::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, end, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<HeapObject>(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Null_ValueType_68ad6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, kWasmExternRef.base.to_ValueType())));
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_9cf1d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
        }
        // TODO(jkummerow): Would be nice if we had type information to decide
        // which checks are necessary.
        // Perhaps move this lowering to the WasmGCTypedOptimizationReducer?
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_e1747::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsSmi_V_Object_75a6e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object), branch_hint::kNone), end, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(object));
        let maybe_shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01((*v8_flags.p()).wasm_shared.to_bool());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Object_ConditionWithHint_Label_Object_ref_tuple_V_Obje_f50a2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_bd6c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object, instance_types::WASM_CUSTOM_MAP_TYPE, maybe_shared), branch_hint::kNone), end, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(object));
        // For WasmCustomMaps, fetch or allocate their JS wrapper.
        let maybe_wrapper = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object.base, LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedPointer(), offset_of!(WasmCustomMap, js_wrapper_) as i32));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Object_ConditionWithHint_Label_Object_ref_tuple_V_Obje_f50a2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsNull_V_Object_ValueType_10847(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, maybe_wrapper, kWasmExternRef.base.to_ValueType()), branch_hint::kFalse), end, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(maybe_wrapper));
        let wrapper: V<JSObject> = if PipelineData::pipeline_kind(Assembler_GraphVisitor_bef9::data(Self::Asm::<
            Assembler_GraphVisitor_bef9,
        >(this)))
            == turboshaft_pipeline_kind::kWasm
        {
            V::<JSObject>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_WasmCallRuntime_Zone_ptr_FunctionId_initializer_list_const_OpIn_0c802(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, Assembler_GraphVisitor_bef9::phase_zone(Self::Asm::<Assembler_GraphVisitor_bef9>(this)), Runtime::kWasmExternConvertAny, initializer_list::<OpIndex> { __begin_: &[object.base] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_NoContextConstant_bc0f4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base), StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)))
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_CallRuntime_WasmExternConvertAny_V_Context_Arguments_ref_4065_d08a1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_NoContextConstant_bc0f4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base), &runtime_WasmExternConvertAny_Arguments { object })
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_aec23::<
            Object,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<JSObject>(wrapper),
        );
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Label_Object_ref_SourceLocation_5684_14410(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, end, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Object(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmTypeAnnotation_V_Object_ValueType_1d7cf(
        this: *mut Self,
        value: V<Object>,
        type_: ValueType,
    ) -> V<Object> {
        // Remove type annotation operations as they are not needed any more.
        value
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStructGet_V_bf85_OptionalV_EagerFrameState_StructType_ptr_f082b(
        this: *mut Self,
        object: V<Union_WasmStruct_01ff>,
        frame_state: OptionalV<EagerFrameState>,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        is_signed: bool,
        null_check: CheckForNull,
        memory_order: __Cr_optional_15d95<u8>,
    ) -> V<Any> {
        let mut parts = Self::null_checks_for_struct_op(this, null_check, field_index);
        let explicit_null_check = __Cr_get_T_610_8d36b::<bool, bool>(&raw mut parts);
        let implicit_null_check = __Cr_get_T_610_04e97::<bool, bool>(&raw mut parts);
        if *explicit_null_check {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_df6a7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsNull_V_Object_ValueType_10847(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<Union_WasmStruct_01ff>(object), kWasmAnyRef.base.to_ValueType())), frame_state, trap_id::kTrapNullDereference);
        }
        let mut load_kind: LoadOp_Kind =
            if *implicit_null_check { LoadOp_Kind::TrapOnNull() } else { LoadOp_Kind::TaggedBase() };
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&StructTypeBase::is_shared(type_ as *const StructTypeBase))
        {
            load_kind = load_kind.SharedBase();
        }
        if field_index == StructGetOp::kDescFieldIndex {
            // Can't use {LoadMapField} because that doesn't support specifying
            // {LoadOp::Kind::TrapOnNull}.
            let map = V::<Map>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object.base, load_kind.Immutable(), MemoryRepresentation::TaggedPointer(), offset_of!(HeapObject, map_) as i32));
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&StructTypeBase::is_shared(
                type_ as *const StructTypeBase,
            )) {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            if (*v8_flags.p()).wasm_merged_descriptors.to_bool() {
                return V::<Any>::new_T::<Map>(map);
            }
            return V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, map.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), offset_of!(Map, instance_descriptors_) as i32));
        }
        if !StructTypeBase::mutability(type_ as *const StructTypeBase, field_index as u32) {
            load_kind = load_kind.Immutable();
        }
        if memory_order.base.base.base.base.base.__Cr_has_value_const_bef97() {
            // TODO(mliedtke): Support acquire release semantics if specified as the
            // memory order.
            load_kind = load_kind.Atomic();
        }
        let repr = Self::RepresentationFor(this, StructType::field(type_, field_index as u32), is_signed);
        V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object.base, load_kind, repr, WasmStruct::FieldOffset(type_, field_index)))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStructSet_V_bf85_V_Any_OptionalV_EagerFrameState_StructTy_982ee(
        this: *mut Self,
        object: V<Union_WasmStruct_01ff>,
        value: V<Any>,
        frame_state: OptionalV<EagerFrameState>,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        mut memory_order: __Cr_optional_15d95<u8>,
        write_barrier: WriteBarrierKind,
        kind: StructSetOp_Kind,
    ) -> V<None_> {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if __Cr_op_eq_T_T_206_ee55d(&raw const memory_order, &atomic_memory_order::kAcqRel) {
            memory_order = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(atomic_memory_order::kSeqCst);
        }
        let mut parts = Self::null_checks_for_struct_op(this, null_check, field_index);
        let explicit_null_check = __Cr_get_T_610_8d36b::<bool, bool>(&raw mut parts);
        let implicit_null_check = __Cr_get_T_610_04e97::<bool, bool>(&raw mut parts);
        if *explicit_null_check {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_df6a7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsNull_V_Object_ValueType_10847(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<Union_WasmStruct_01ff>(object), kWasmAnyRef.base.to_ValueType())), frame_state, trap_id::kTrapNullDereference);
        }
        let mut store_kind: LoadOp_Kind =
            if *implicit_null_check { LoadOp_Kind::TrapOnNull() } else { LoadOp_Kind::TaggedBase() };
        if memory_order.base.base.base.base.base.__Cr_has_value_const_bef97() {
            store_kind = store_kind.Atomic();
        }
        let repr = Self::RepresentationFor(this, StructType::field(type_, field_index as u32), true);
        // TODO(jkummerow): Be smarter when selecting the WriteBarrierKind:
        //  - if {value} is always an i31: kNoWriteBarrier
        //  - if {value} is never an i31: kPointerWriteBarrier
        // And apply the same logic to ArraySet.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_7fb7a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object.base, value.base, store_kind, repr, write_barrier, memory_order, WasmStruct::FieldOffset(type_, field_index), 0, kind == struct_set_op_kind::kInitialize, kTrustedPointerNullTag);
        V::<None_>::new_OpIndex(OpIndex::Invalid())
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStructAtomicRMW_V_bf85_OpIndex_OptionalOpIndex_BinOp_StructType_5bedb(
        this: *mut Self,
        object: V<Union_WasmStruct_01ff>,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOp_BinOp,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        memory_order: AtomicMemoryOrder,
    ) -> V<Word> {
        let mut parts = Self::null_checks_for_struct_op(this, null_check, field_index);
        let explicit_null_check = __Cr_get_T_610_8d36b::<bool, bool>(&raw mut parts);
        let implicit_null_check = __Cr_get_T_610_04e97::<bool, bool>(&raw mut parts);
        if *explicit_null_check {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TrapIf_ConstOrV_Word32_u32_TrapId_83817(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsNull_V_Object_ValueType_10847(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V::<Object>::new_T::<Union_WasmStruct_01ff>(object),
                        kWasmAnyRef.base.to_ValueType(),
                    ),
                ),
                trap_id::kTrapNullDereference,
            );
        }
        let repr = Self::RepresentationFor(this, StructType::field(type_, field_index as u32), false);
        let offset = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_WordPtrConstant_usize_3031b(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            V::<Word>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_AtomicCompareExchange_V_Any_V_Word64_OpIndex_OpIndex_RegisterRepresen_8de8f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<Any>::new_T::<Union_WasmStruct_01ff>(object), offset, expected.value(), value, repr.ToRegisterRepresentation(), repr, kind, RegisterRepresentation::Tagged()))
        } else {
            V::<Word>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_AtomicRMW_V_Any_V_Word64_OpIndex_BinOp_RegisterRepresenta_7e7d1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<Any>::new_T::<Union_WasmStruct_01ff>(object), offset, value, bin_op, repr.ToRegisterRepresentation(), repr, kind, RegisterRepresentation::Tagged()))
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ArrayIndexToIntPtr_V_Word32_a3ffc(
        this: *mut Self,
        index: V<WordWithBits<32>>,
    ) -> V<WordWithBits<64>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ChangeUint32ToUintPtr_V_Word32_d3098(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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

    #[inline]
    pub unsafe fn turboshaft_ReduceArrayGet_V_Union_WasmArray_WasmNull_V_Word32_ArrayType_p_389ef(
        this: *mut Self,
        array: V_Union_WasmArray_WasmNull,
        index: V<WordWithBits<32>>,
        array_type: *const ArrayType,
        is_signed: bool,
        memory_order: __Cr_optional_15d95<u8>,
        shared_base: StrongAlias<SharedFlagTag, bool>,
    ) -> V<Any> {
        let is_mutable = (*array_type).base.mutability();
        let mut load_kind = LoadOp_Kind::TaggedBase();
        if !is_mutable {
            load_kind = load_kind.Immutable();
        }
        if memory_order.base.base.base.base.base.__Cr_has_value_const_bef97() {
            load_kind = load_kind.Atomic();
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared_base) {
            load_kind = load_kind.SharedBase();
        }
        V::<Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_b2e17(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, array.base, OptionalOpIndex::new_OpIndex(Self::turboshaft_ArrayIndexToIntPtr_V_Word32_a3ffc(this, index).base), load_kind, Self::RepresentationFor(this, (*array_type).element_type(), is_signed), WasmArray::HeaderSize((*array_type).base.is_shared()), (*array_type).element_type().base.value_kind_size_log2()))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceArraySet_V_Union_WasmArray_WasmNull_V_Word32_V_Any_Value_8e9b7(
        this: *mut Self,
        array: V_Union_WasmArray_WasmNull,
        index: V<WordWithBits<32>>,
        value: V<Any>,
        element_type: ValueType,
        is_shared: StrongAlias<SharedFlagTag, bool>,
        mut memory_order: __Cr_optional_15d95<u8>,
        write_barrier: WriteBarrierKind,
        kind: ArraySetOp_Kind,
    ) -> V<None_> {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if __Cr_op_eq_T_T_206_ee55d(&raw const memory_order, &atomic_memory_order::kAcqRel) {
            memory_order = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(atomic_memory_order::kSeqCst);
        }
        let mut store_kind = LoadOp_Kind::TaggedBase();
        if memory_order.base.base.base.base.base.__Cr_has_value_const_bef97() {
            store_kind = store_kind.Atomic();
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_327c4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, array.base, OptionalOpIndex::new_OpIndex(Self::turboshaft_ArrayIndexToIntPtr_V_Word32_a3ffc(this, index).base), value.base, store_kind, Self::RepresentationFor(this, element_type, true), write_barrier, memory_order, WasmArray::HeaderSize(is_shared), element_type.base.value_kind_size_log2(), kind == array_set_op_kind::kInitialize, kTrustedPointerNullTag);
        V::<None_>::new()
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceArrayAtomicRMW_V_Union_WasmArray_WasmNull_V_Word32_OpIndex_Opt_e14b6(
        this: *mut Self,
        array: V_Union_WasmArray_WasmNull,
        index: V<WordWithBits<32>>,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOp_BinOp,
        element_type: ValueType,
        is_shared: StrongAlias<SharedFlagTag, bool>,
        memory_order: AtomicMemoryOrder,
    ) -> OpIndex {
        let repr = Self::RepresentationFor(this, element_type, false);
        let index_scaled = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_4d263(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(Self::turboshaft_ArrayIndexToIntPtr_V_Word32_a3ffc(this, index)), ConstOrV_Word32_u32::new(element_type.base.value_kind_size_log2() as u32));
        let offset = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f7d42(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(index_scaled), ConstOrV_Word64_usize::new(WasmArray::HeaderSize(is_shared).wrapping_sub(kHeapObjectTag) as usize));
        if bin_op == atomic_rmw_op_bin_op::kCompareExchange {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_AtomicCompareExchange_V_Any_V_Word64_OpIndex_OpIndex_RegisterRepresen_8de8f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<Any>::new_T::<internal_Union_e13b5<WasmArray, WasmNull>>(array), offset, expected.value(), value, repr.ToRegisterRepresentation(), repr, memory_access_kind::kNormal, RegisterRepresentation::Tagged())
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_AtomicRMW_V_Any_V_Word64_OpIndex_BinOp_RegisterRepresenta_7e7d1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<Any>::new_T::<internal_Union_e13b5<WasmArray, WasmNull>>(array), offset, value, bin_op, repr.ToRegisterRepresentation(), repr, memory_access_kind::kNormal, RegisterRepresentation::Tagged())
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceArrayLength_V_Union_WasmArray_WasmNull_OptionalV_EagerFrame_98d0b(
        this: *mut Self,
        array: V_Union_WasmArray_WasmNull,
        frame_state: OptionalV<EagerFrameState>,
        null_check: CheckForNull,
        shared_base: StrongAlias<SharedFlagTag, bool>,
    ) -> V<WordWithBits<32>> {
        let explicit_null_check =
            null_check == kWithNullCheck && (*this).null_check_strategy_ == null_check_strategy::kExplicit;
        let implicit_null_check =
            null_check == kWithNullCheck && (*this).null_check_strategy_ == null_check_strategy::kTrapHandler;
        if explicit_null_check {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_df6a7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsNull_V_Object_ValueType_10847(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<internal_Union_e13b5<WasmArray, WasmNull>>(array), kWasmAnyRef.base.to_ValueType())), frame_state, trap_id::kTrapNullDereference);
        }
        let mut load_kind: LoadOp_Kind = if implicit_null_check {
            LoadOp_Kind::TrapOnNull().Immutable()
        } else {
            LoadOp_Kind::TaggedBase().Immutable()
        };
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared_base) {
            load_kind = load_kind.SharedBase();
        }
        V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, array.base, load_kind, Self::RepresentationFor(this, kWasmI32.to_ValueType(), true), offset_of!(WasmArray, length_) as i32))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmAllocateArray_V_Map_V_Word32_ArrayType_ptr_7f1c3(
        this: *mut Self,
        rtt: V<Map>,
        length: V<WordWithBits<32>>,
        array_type: *const ArrayType,
    ) -> V<WasmArray> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_TrapId_3bd7f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_6301b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(length), ConstOrV_Word32_u32::new(WasmArray::MaxLength_ArrayType_ptr(array_type) as u32))), trap_id::kTrapArrayTooLarge);
        let element_type = (*array_type).element_type();
        let is_shared = (*array_type).base.is_shared();
        // RoundUp(length * value_size, kObjectAlignment) =
        //   RoundDown(length * value_size + kObjectAlignment - 1,
        //             kObjectAlignment);
        let padded_length = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c080d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3aadc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Mul_ConstOrV_Word32_u32_ConstOrV_Word32_u32_bfee6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(length), ConstOrV_Word32_u32::new(element_type.base.value_kind_size() as u32))), ConstOrV_Word32_u32::new((kObjectAlignment - 1) as u32))), ConstOrV_Word32_u32::new(-kObjectAlignment as u32));
        let mut a = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Allocate_ConstOrV_Word64_usize_AllocationType_Allocation_92551::<WasmArray>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ChangeUint32ToUintPtr_V_Word32_d3098(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3aadc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(padded_length), ConstOrV_Word32_u32::new(WasmArray::HeaderSize(is_shared) as u32)))), if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared) { allocation_type::kSharedOld } else { allocation_type::kYoung }, if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared) { kDoubleAligned } else { kTaggedAligned });
        // TODO(14108): The map and empty fixed array initialization should be an
        // immutable store.
        // not used for stores
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_b681f::<WasmArray>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut a, &AccessBuilder::ForMap(if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared) { kMapWriteBarrier } else { kNoWriteBarrier }, is_shared), V::<Any>::new_T::<Map>(rtt));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_b681f::<WasmArray>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut a, &AccessBuilder::ForJSObjectPropertiesOrHash(), V::<Any>::new_T::<HeapObject>(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_RootConstant_RootIndex_5558e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, root_index::kEmptyFixedArray)));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_b681f::<WasmArray>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut a, &AccessBuilder::ForWasmArrayLength(), V::<Any>::new_T::<WordWithBits<32>>(length));
        // Note: Only the array header initialization is finished here, the elements
        // still need to be initialized by other code.
        let array = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::FinishInitialization::<WasmArray>(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmAllocateStruct_V_Map_StructType_ptr_ModuleTypeIndex_41d5d(
        this: *mut Self,
        rtt: V<Map>,
        struct_type: *const StructType,
        type_index: ModuleTypeIndex,
    ) -> V<WasmStruct> {
        // Only the WasmAllocateDescriptorStruct builtin can allocate descriptors.
        let size = WasmStruct::Size(struct_type);
        let mut s = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Allocate_ConstOrV_Word64_usize_AllocationType_Allocation_92551::<WasmStruct>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new(size as usize), if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&StructTypeBase::is_shared(struct_type as *const StructTypeBase)) { allocation_type::kSharedOld } else { allocation_type::kYoung }, if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&StructTypeBase::is_shared(struct_type as *const StructTypeBase)) { kDoubleAligned } else { kTaggedAligned });
        // Objects allocated into old-space need a write barrier for initialization.
        // not used for stores
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_b681f::<WasmStruct>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut s, &AccessBuilder::ForMap(if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&StructTypeBase::is_shared(struct_type as *const StructTypeBase)) { kMapWriteBarrier } else { kNoWriteBarrier }, StructTypeBase::is_shared(struct_type as *const StructTypeBase)), V::<Any>::new_T::<Map>(rtt));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_b681f::<WasmStruct>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut s, &AccessBuilder::ForJSObjectPropertiesOrHash(), V::<Any>::new_T::<HeapObject>(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_RootConstant_RootIndex_5558e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, root_index::kEmptyFixedArray)));
        // Note: Struct initialization isn't finished here, the user defined fields
        // still need to be initialized by other operations.
        let struct_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::FinishInitialization::<WasmStruct>(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmRefFunc_V_WasmTrustedInstanceData_u32_cc16d(
        this: *mut Self,
        wasm_instance: V<WasmTrustedInstanceData>,
        function_index: u32,
    ) -> V<WasmFuncRef> {
        let func_refs = V::<FixedArray>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, wasm_instance.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), WasmTrustedInstanceData::kFuncRefsOffset as i32));
        let maybe_func_ref = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadFixedArrayElement_V_FixedArray_i32_a8808(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, func_refs, function_index as i32);
        rt::local!(done, turboshaft_Label_6dde7<WasmFuncRef>);
        turboshaft_Label_6dde7::<WasmFuncRef>::ctor_Assembler_GraphVisitor_bef9_ptr(
            done,
            Self::Asm::<Assembler_GraphVisitor_bef9>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_f57e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_8ab5f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_32d56(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsSmi_V_Object_75a6e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, maybe_func_ref), branch_hint::kFalse), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let from_builtin = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_CallWasmBuiltin_WasmRefFunc_Arguments_ref_3859_5e8cb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &builtin_WasmRefFunc_Arguments { wasm_instance, function_index: AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Constant_u32_ef8b9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, function_index) });
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_aec23::<WasmFuncRef>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<WasmFuncRef>>::__Cr_new_T_617_7c417(from_builtin));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_87cb2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_aec23::<WasmFuncRef>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<WasmFuncRef>>::__Cr_new_T_617_7c417(V::<WasmFuncRef>::Cast_T::<Object>(maybe_func_ref)));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_9cf1d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_WasmFuncRef_Label_WasmFuncRef_ref_SourceLocation_5684_028a8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result_value = get_1_bool_V_WasmFuncRef(&raw mut parts);
        *result_value
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringAsWtf16_V_String__ce22a(this: *mut Self, string: V<String_>) -> V<String_> {
        rt::local!(done, turboshaft_Label_6dde7<String_>);
        turboshaft_Label_6dde7::<String_>::ctor_Assembler_GraphVisitor_bef9_ptr(
            done,
            Self::Asm::<Assembler_GraphVisitor_bef9>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadInstanceTypeField_V_Map_3e710(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadMapField_V_Object_SharedFlag_d802d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<String_>(string), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)));
        let string_representation = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c080d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(kStringRepresentationMask));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_e1747::<String_>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_920c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(string_representation), ConstOrV_Word32_u32::new(kSeqStringTag)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<String_>>::__Cr_new_T_617_7c417(string));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_aec23::<String_>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<String_>>::__Cr_new_T_617_7c417(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_WasmCallBuiltinThroughJumptable_WasmStringAsWtf16_tuple_V_String__ref_3798_c60fe(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &__Cr_tuple_39ed7::<V<String_>>::__Cr_new_T_617_7c417(string))));
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_String__Label_String__ref_SourceLocation_5684_759d8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_String_(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringPrepareForGetCodeUnit_V_Object_348d8(
        this: *mut Self,
        original_string: V<Object>,
    ) -> OpIndex {
        // string
        // instance type
        // offset
        rt::local!(dispatch, LoopLabel_Object_Word32_Word32);
        LoopLabel_Object_Word32_Word32::ctor_b009(
            dispatch,
            Self::Asm::<Assembler_GraphVisitor_bef9>(this),
            SourceLocation::CurrentIfDebug(),
        );
        let _dispatch = rt::guard(dispatch);
        // string
        // instance type
        // offset
        rt::local!(direct_string, turboshaft_Label_91739<WordWithBits<32>>);
        <turboshaft_Label_91739<WordWithBits<32>>>::ctor_859f(
            direct_string,
            Self::Asm::<Assembler_GraphVisitor_bef9>(this),
            kUnknown,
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
        // string
        // offset
        // character width
        rt::local!(done, Label_Object_Word64_Word32);
        Label_Object_Word64_Word32::ctor_84b4(
            done,
            Self::Asm::<Assembler_GraphVisitor_bef9>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        let original_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadInstanceTypeField_V_Map_3e710(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadMapField_V_Object_SharedFlag_d802d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, original_string, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_LoopLabel_Object_Word32_Word32_LoopLabel_Object_Word32_Word32_ref_tuple_V_Obje_05512(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, dispatch, &tuple_V_Object_0ee8::new_V_Object_ref_V_Word32_ref_i32_0(original_string, original_type, 0));
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_BindLoop_LoopLabel_Object_Word32_Word32_LoopLabel_Object_Word32_Word32_ref_SourceLocati_f96e0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, dispatch, SourceLocation::CurrentIfDebug());
        let run_loop_672 = get_0_bool_V_Object_b542(&raw mut parts);
        let string = get_1_bool_V_Object_8bbc(&raw mut parts);
        let instance_type = get_2_bool_V_Object_1de4(&raw mut parts);
        let offset = get_3_bool_V_Object_053e(&raw mut parts);
        while *run_loop_672 {
            {
                rt::local!(thin_string, turboshaft_Label_12b82);
                turboshaft_Label_12b82::ctor_5bb9(
                    thin_string,
                    Self::Asm::<Assembler_GraphVisitor_bef9>(this),
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _thin_string = rt::guard(thin_string);
                rt::local!(cons_string, turboshaft_Label_12b82);
                turboshaft_Label_12b82::ctor_5bb9(
                    cons_string,
                    Self::Asm::<Assembler_GraphVisitor_bef9>(this),
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _cons_string = rt::guard(cons_string);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Object_Word32_Word32_ConditionWithHint_Label_Object_Word32_Word32_re_93230(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_920c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c080d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*instance_type), ConstOrV_Word32_u32::new(kIsIndirectStringMask))), ConstOrV_Word32_u32::new(WasmLoweringReducer_ReduceStringPrepareForGetCodeUnit_kIsDirectStringTag as u32)), branch_hint::kNone), direct_string, &tuple_V_Object_0ee8::new_V_Object_ref_9998(*string, *instance_type, *offset));
                // Handle indirect strings.
                let string_representation = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c080d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*instance_type), ConstOrV_Word32_u32::new(kStringRepresentationMask));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_599fd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_920c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(string_representation), ConstOrV_Word32_u32::new(kThinStringTag)), branch_hint::kNone), thin_string, rt::zeroed!(__Cr_tuple_ae173));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_599fd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_920c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(string_representation), ConstOrV_Word32_u32::new(kConsStringTag)), branch_hint::kNone), cons_string, rt::zeroed!(__Cr_tuple_ae173));
                // Sliced string.
                let new_offset = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3aadc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*offset), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_UntagSmi_V_Smi_d50ec(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_072f3::<Smi>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, *string, &AccessBuilder::ForSlicedStringOffset()))));
                let parent = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_072f3::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, *string, &AccessBuilder::ForSlicedStringParent());
                let parent_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadInstanceTypeField_V_Map_3e710(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadMapField_V_Object_SharedFlag_d802d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, parent, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_LoopLabel_Object_Word32_Word32_LoopLabel_Object_Word32_Word32_ref_tuple_V_Obje_05512(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, dispatch, &tuple_V_Object_0ee8::new_V_Object_ref_9998(parent, parent_type, new_offset));
                // Thin string.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_602e1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, thin_string, SourceLocation::CurrentIfDebug());
                let actual = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_072f3::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, *string, &AccessBuilder::ForThinStringActual());
                let actual_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadInstanceTypeField_V_Map_3e710(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadMapField_V_Object_SharedFlag_d802d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, actual, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)));
                // ThinStrings always reference (internalized) direct strings.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_Label_Object_Word32_Word32_Label_Object_Word32_Word32_ref_tuple_V_Object_0_c8a79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, direct_string, &tuple_V_Object_0ee8::new_V_Object_ref_9998(actual, actual_type, *offset));
                // Flat cons string. (Non-flat cons strings are ruled out by
                // string.as_wtf16.)
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_602e1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, cons_string, SourceLocation::CurrentIfDebug());
                let first = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_072f3::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, *string, &AccessBuilder::ForConsStringFirst());
                let first_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadInstanceTypeField_V_Map_3e710(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadMapField_V_Object_SharedFlag_d802d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, first, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_LoopLabel_Object_Word32_Word32_LoopLabel_Object_Word32_Word32_ref_tuple_V_Obje_05512(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, dispatch, &tuple_V_Object_0ee8::new_V_Object_ref_9998(first, first_type, *offset));
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_EndLoop_LoopLabel_Object_Word32_Word32_LoopLabel_Object_Word32_Word32_ref_5702_084be(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, dispatch);
            *run_loop_672 = false;
        }
        {
            let mut parts_4 = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Word32_Word32_Label_Object_Word32_Word32_ref_SourceLocation_5_e4b8b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, direct_string, SourceLocation::CurrentIfDebug());
            let string = get_1_bool_V_Object_8bbc(&raw mut parts_4);
            let instance_type = get_2_bool_V_Object_1de4(&raw mut parts_4);
            let offset = get_3_bool_V_Object_053e(&raw mut parts_4);
            let is_onebyte = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c080d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*instance_type), ConstOrV_Word32_u32::new(kStringEncodingMask));
            // Char width shift is 1 - (is_onebyte).
            let charwidth_shift = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_76731(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(1), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32ShiftRightLogical_ConstOrV_Word32_u32_ConstOrV_Word32_u32_5acbf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(is_onebyte), ConstOrV_Word32_u32::new(3))));
            rt::local!(external, turboshaft_Label_12b82);
            turboshaft_Label_12b82::ctor_5bb9(
                external,
                Self::Asm::<Assembler_GraphVisitor_bef9>(this),
                kUnknown,
                SourceLocation::CurrentIfDebug(),
            );
            let _external = rt::guard(external);
            let string_representation = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c080d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*instance_type), ConstOrV_Word32_u32::new(kStringRepresentationMask));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_599fd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_920c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(string_representation), ConstOrV_Word32_u32::new(kExternalStringTag)), branch_hint::kNone), external, rt::zeroed!(__Cr_tuple_ae173));
            // Sequential string.
            let chars_start_offset = AccessBuilder::ForSeqOneByteStringCharacter().header_size;
            let final_offset = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3aadc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(chars_start_offset.wrapping_sub(kHeapObjectTag) as u32), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32ShiftLeft_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c6ed7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*offset), ConstOrV_Word32_u32::new_Word32(charwidth_shift))));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_Label_Object_Word64_Word32_Label_Object_Word64_Word32_ref_tuple_V_Object_7_3ca9b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, done, &{
                let a_5 = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_855c2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(final_offset));
                tuple_V_Object_7238::new_V_Object_ref_68e5(*string, a_5, charwidth_shift)
            });
            // External string.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_602e1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, external, SourceLocation::CurrentIfDebug());
            // offset
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Object_Word64_Word32_ConditionWithHint_Label_Object_Word64_Word32_re_f6d6d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c080d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*instance_type), ConstOrV_Word32_u32::new(kUncachedExternalStringMask)), branch_hint::kNone), done, &tuple_V_Object_7238::new_V_Object_ref_i32_i32_ref_0(*string, 0, kCharWidthBailoutSentinel));
            let field_access = AccessBuilder::ForExternalStringResourceData();
            let resource = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadExternalPointerFromObject_V_Object_i32_ExternalPointerTag_13e87(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, *string, field_access.offset, field_access.external_pointer_tag);
            let shifted_offset = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32ShiftLeft_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c6ed7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*offset), ConstOrV_Word32_u32::new_Word32(charwidth_shift));
            let final_offset_external = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f7d42(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(resource), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_855c2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(shifted_offset))));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_Label_Object_Word64_Word32_Label_Object_Word64_Word32_ref_tuple_V_Object_7_3ca9b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, done, &tuple_V_Object_7238::new_V_Smi_2d0a(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_SmiConstant_Tagged_Smi_22a3b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, Smi::FromInt(0)), final_offset_external, charwidth_shift));
        }
        let mut parts_6 = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Word64_Word32_Label_Object_Word64_Word32_ref_SourceLocation_5_512e7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let base = get_1_bool_V_Object_37e0(&raw mut parts_6);
        let final_offset = get_2_bool_V_Object_757f(&raw mut parts_6);
        let charwidth_shift = get_3_bool_V_Object_143f(&raw mut parts_6);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_MakeTuple_initializer_list_V_Any_f6f90(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            initializer_list::<V<Any>> {
                __begin_: &[
                    V::<Any>::new_T::<Object>(*base),
                    V::<Any>::new_T::<WordWithBits<64>>(*final_offset),
                    V::<Any>::new_T::<WordWithBits<32>>(*charwidth_shift),
                ] as *const [V<Any>; 3] as *const V<Any>,
                __size_: 3,
            },
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_ObjectIsUnshared_V_HeapObject_d25df(
        this: *mut Self,
        object: V<HeapObject>,
    ) -> V<WordWithBits<32>> {
        let flags = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadPageFlags_V_HeapObject_071b5(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
        let is_shared = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_WordPtrBitwiseAnd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_595e5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(flags), ConstOrV_Word64_usize::new(MemoryChunk::IN_WRITABLE_SHARED_SPACE));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_WordPtrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_c5580(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(is_shared), ConstOrV_Word64_usize::new(0))
    }

    #[inline]
    pub unsafe fn turboshaft_RejectSharedWasmObjectsIfUnshared_V_HeapObject_WasmTypeCheckConfig_Label_Word32_r_de364(
        this: *mut Self,
        object: V<HeapObject>,
        config: WasmTypeCheckConfig,
        result_label: *mut turboshaft_Label_6dde7<WordWithBits<32>>,
    ) {
        if !(*v8_flags.p()).wasm_shared.to_bool()
            || *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&config.to.base.is_shared())
            || *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&config.from.base.is_shared())
            || !config.from.base.is_reference_to(generic_kind::kAny)
        {
            return;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_0870e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(Self::turboshaft_ObjectIsUnshared_V_HeapObject_d25df(this, object), branch_hint::kTrue), result_label, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Constant_i32_5e9c8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, 0)));
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmTypeCheckAbstract_V_Object_WasmTypeCheckConfig_abdc3(
        this: *mut Self,
        object: V<Object>,
        config: WasmTypeCheckConfig,
    ) -> V<WordWithBits<32>> {
        let object_can_be_i31 =
            config.from.base.can_be_i31() || config.from.base.is_reference_to(generic_kind::kExtern);
        // anyref may contain shared objects. However, since we reject shared
        // objects before accessing object fields in that case, we can just pass
        // `config.from.is_shared()` as `shared_base`.
        let shared_base = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(
            (*v8_flags.p()).wasm_shared.to_bool()
                && *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&config.from.base.is_shared()),
        );
        let mut result = V::<WordWithBits<32>>::new();
        rt::local!(end_label, turboshaft_Label_6dde7<WordWithBits<32>>);
        turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_Assembler_GraphVisitor_bef9_ptr(
            end_label,
            Self::Asm::<Assembler_GraphVisitor_bef9>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _end_label = rt::guard(end_label);
        let to_kind = config.to.base.generic_kind();
        'once: {
            // The none-types only perform a null check. They need no control flow.
            if IsNullKind(to_kind) {
                result =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsNull_V_Object_ValueType_10847(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
            let only_needs_not_smi_check = !config.to.base.can_be_i31()
                && IsHeapSubtypeOf(config.from.AsNonI31().heap_type(), config.to.heap_type(), (*this).module_);
            // Null checks performed by any other type check need control flow. We can
            // skip the null check if success is determined by a Smi check.
            if config.from.base.is_nullable()
                && !kWasmRefI31.base.op_eq(config.to)
                && !(only_needs_not_smi_check && config.to.base.is_nullable())
            {
                let kResult: i32 = if config.to.base.is_nullable() { 1 } else { 0 };
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_b3a39(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsNull_V_Object_ValueType_10847(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object, config.from), branch_hint::kFalse), end_label, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Constant_i32_5e9c8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, kResult)));
            }
            // i31 is special in that the Smi check is the last thing to do.
            if to_kind == generic_kind::kI31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                result = if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsSmi_V_Object_75a6e(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Constant_i32_5e9c8(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_920c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsSmi_V_Object_75a6e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object)), ConstOrV_Word32_u32::new(0))
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Constant_i32_5e9c8(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_b3a39(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsSmi_V_Object_75a6e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object), branch_hint::kFalse), end_label, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(if config.to.base.can_be_i31() { 1 } else { 0 }));
            }
            if to_kind == generic_kind::kEq {
                Self::turboshaft_RejectSharedWasmObjectsIfUnshared_V_HeapObject_WasmTypeCheckConfig_Label_Word32_r_de364(this, V::<HeapObject>::Cast_T::<Object>(object), config, end_label);
                // TODO(jkummerow): Here and elsewhere in this file, use
                // {LoadImmutableMapField} whenever the input is guaranteed to be a
                // Wasm object (i.e. not a string).
                Self::turboshaft_RejectNonWasmObject_V_Map_Label_Word32_ref_a6251(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadMapField_V_Object_SharedFlag_d802d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(V::<HeapObject>::Cast_T::<Object>(object)), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)), end_label);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__b524d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, end_label, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                break 'once;
            }
            if to_kind == generic_kind::kArray {
                Self::turboshaft_RejectSharedWasmObjectsIfUnshared_V_HeapObject_WasmTypeCheckConfig_Label_Word32_r_de364(this, V::<HeapObject>::Cast_T::<Object>(object), config, end_label);
                result = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_bd6c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object, instance_types::WASM_ARRAY_TYPE, shared_base);
                break 'once;
            }
            if to_kind == generic_kind::kStruct {
                Self::turboshaft_RejectSharedWasmObjectsIfUnshared_V_HeapObject_WasmTypeCheckConfig_Label_Word32_r_de364(this, V::<HeapObject>::Cast_T::<Object>(object), config, end_label);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_b3a39(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_bd6c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object, instance_types::WASM_STRUCT_TYPE, shared_base), branch_hint::kTrue), end_label, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                // Only the first access to an object needs to set the right
                // right {shared_base} as long as that's only used for TSan, but let's
                // be consistent and future-proof.
                result = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_bd6c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object, instance_types::WASM_CUSTOM_MAP_TYPE, shared_base);
                break 'once;
            }
            if to_kind == generic_kind::kString || to_kind == generic_kind::kExternString {
                // TODO(manoskouk): Refine `shared_base` if needed.
                let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadInstanceTypeField_V_Map_3e710(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadMapField_V_Object_SharedFlag_d802d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object, shared_base));
                result = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_4debf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::FIRST_NONSTRING_TYPE as u32));
                break 'once;
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__b524d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, end_label, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(result));
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_28cfe(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, end_label, SourceLocation::CurrentIfDebug());
        let final_result = get_1_bool_V_Word32(&raw mut parts);
        *final_result
    }

    #[inline]
    pub unsafe fn turboshaft_TrapOnSharedWasmObjectsIfUnshared_V_HeapObject_WasmTypeCheckConfig_OptionalV_Eage_529c4(
        this: *mut Self,
        object: V<HeapObject>,
        config: WasmTypeCheckConfig,
        frame_state: OptionalV<EagerFrameState>,
    ) {
        if !(*v8_flags.p()).wasm_shared.to_bool()
            || *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&config.to.base.is_shared())
            || *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&config.from.base.is_shared())
            || !config.from.base.is_reference_to(generic_kind::kAny)
        {
            return;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_f0c00(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(Self::turboshaft_ObjectIsUnshared_V_HeapObject_d25df(this, object)), frame_state, trap_id::kTrapIllegalCast);
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmTypeCastAbstract_V_Object_OptionalV_EagerFrameState_WasmTypeChec_6ecdb(
        this: *mut Self,
        object: V<Object>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        let object_can_be_i31 =
            config.from.base.can_be_i31() || config.from.base.is_reference_to(generic_kind::kExtern);
        // anyref may contain shared objects. However, since we reject shared
        // objects before accessing object fields in that case, we can just pass
        // `config.from.is_shared()` as `shared_base`.
        let shared_base = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(
            (*v8_flags.p()).wasm_shared.to_bool()
                && *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&config.from.base.is_shared()),
        );
        rt::local!(end_label, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_5bb9(
            end_label,
            Self::Asm::<Assembler_GraphVisitor_bef9>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _end_label = rt::guard(end_label);
        let to_kind = config.to.base.generic_kind();
        'once: {
            // The none-types only perform a null check.
            if IsNullKind(to_kind) {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_f0c00(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsNull_V_Object_ValueType_10847(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object, config.from)), frame_state, trap_id::kTrapIllegalCast);
                break 'once;
            }
            let only_needs_not_smi_check = !config.to.base.can_be_i31()
                && IsHeapSubtypeOf(config.from.AsNonI31().heap_type(), config.to.heap_type(), (*this).module_);
            // Null checks performed by any other type cast can only be skipped if
            // a Smi check is the only operation we'll need.
            if config.from.base.is_nullable()
                && !kWasmRefI31.base.op_eq(config.to)
                && !(only_needs_not_smi_check && config.to.base.is_nullable())
            {
                let is_null =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsNull_V_Object_ValueType_10847(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_599fd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(is_null, branch_hint::kFalse), end_label, rt::zeroed!(__Cr_tuple_ae173));
                } else if !(*v8_flags.p()).wasm_skip_null_checks.to_bool() {
                    // TODO(jkummerow): Consider using a trapping map load instead, and
                    // adjusting its message to be "illegal cast" instead of "null deref".
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_df6a7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(is_null), frame_state, trap_id::kTrapIllegalCast);
                }
            }
            if to_kind == generic_kind::kI31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                let success: V<WordWithBits<32>> = if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsSmi_V_Object_75a6e(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Constant_i32_5e9c8(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_f0c00(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(success), frame_state, trap_id::kTrapIllegalCast);
                break 'once;
            }
            if only_needs_not_smi_check {
                if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_df6a7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsSmi_V_Object_75a6e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object)), frame_state, trap_id::kTrapIllegalCast);
                }
                break 'once;
            }
            if object_can_be_i31 {
                if config.to.base.can_be_i31() {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_599fd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsSmi_V_Object_75a6e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object), branch_hint::kFalse), end_label, rt::zeroed!(__Cr_tuple_ae173));
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_df6a7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsSmi_V_Object_75a6e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object)), frame_state, trap_id::kTrapIllegalCast);
                }
            }
            if to_kind == generic_kind::kEq {
                Self::turboshaft_TrapOnSharedWasmObjectsIfUnshared_V_HeapObject_WasmTypeCheckConfig_OptionalV_Eage_529c4(this, V::<HeapObject>::Cast_T::<Object>(object), config, frame_state);
                Self::turboshaft_TrapOnNonWasmObject_V_Map_OptionalV_EagerFrameState_6b2b8(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadMapField_V_Object_SharedFlag_d802d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(V::<HeapObject>::Cast_T::<Object>(object)), shared_base), frame_state);
                break 'once;
            }
            if to_kind == generic_kind::kArray {
                Self::turboshaft_TrapOnSharedWasmObjectsIfUnshared_V_HeapObject_WasmTypeCheckConfig_OptionalV_Eage_529c4(this, V::<HeapObject>::Cast_T::<Object>(object), config, frame_state);
                // Same as above.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_f0c00(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_bd6c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object, instance_types::WASM_ARRAY_TYPE, shared_base)), frame_state, trap_id::kTrapIllegalCast);
                break 'once;
            }
            if to_kind == generic_kind::kStruct {
                Self::turboshaft_TrapOnSharedWasmObjectsIfUnshared_V_HeapObject_WasmTypeCheckConfig_OptionalV_Eage_529c4(this, V::<HeapObject>::Cast_T::<Object>(object), config, frame_state);
                rt::local!(fallthrough, turboshaft_Label_12b82);
                turboshaft_Label_12b82::ctor_5bb9(
                    fallthrough,
                    Self::Asm::<Assembler_GraphVisitor_bef9>(this),
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _fallthrough = rt::guard(fallthrough);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_599fd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_bd6c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object, instance_types::WASM_STRUCT_TYPE, shared_base), branch_hint::kTrue), fallthrough, rt::zeroed!(__Cr_tuple_ae173));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_f0c00(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_bd6c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object, instance_types::WASM_CUSTOM_MAP_TYPE, shared_base)), frame_state, trap_id::kTrapIllegalCast);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_9812b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, fallthrough, rt::zeroed!(__Cr_tuple_ae173));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_602e1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, fallthrough, SourceLocation::CurrentIfDebug());
                break 'once;
            }
            if to_kind == generic_kind::kString || to_kind == generic_kind::kExternString {
                // TODO(manoskouk): Refine `shared_base` if needed.
                let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadInstanceTypeField_V_Map_3e710(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadMapField_V_Object_SharedFlag_d802d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object, shared_base));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_f0c00(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_4debf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::FIRST_NONSTRING_TYPE as u32))), frame_state, trap_id::kTrapIllegalCast);
                break 'once;
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_9812b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, end_label, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_602e1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, end_label, SourceLocation::CurrentIfDebug());
        object
    }

    #[inline]
    pub unsafe fn turboshaft_LoadImmediateSuperRTT_V_Map_d6932(this: *mut Self, map: V<Map>) -> V<Object> {
        V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, map.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), offset_of!(Map, dependent_code_) as i32))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmTypeCastRtt_V_Object_OptionalV_Map_OptionalV_EagerFrameStat_cc4c1(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        rt::local!(end_label, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_5bb9(
            end_label,
            Self::Asm::<Assembler_GraphVisitor_bef9>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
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
            WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1053::<StringEscapeAnalysisReducer_6c3f> {
                this_: this,
                frame_state,
                end_label,
            },
            WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1069::<StringEscapeAnalysisReducer_6c3f> {
                this_: this,
                frame_state,
                end_label,
            },
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_602e1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, end_label, SourceLocation::CurrentIfDebug());
        object
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmTypeCheckRtt_V_Object_OptionalV_Map_WasmTypeCheckConfig_2e28c(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        config: WasmTypeCheckConfig,
    ) -> V<WordWithBits<32>> {
        rt::local!(end_label, turboshaft_Label_6dde7<WordWithBits<32>>);
        turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_Assembler_GraphVisitor_bef9_ptr(
            end_label,
            Self::Asm::<Assembler_GraphVisitor_bef9>(this),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _end_label = rt::guard(end_label);
        Self::turboshaft_EmitWasmTypeCheckRtt_Lambda_Lambda_V_Object_V_Map_WasmTypeCheckConfig_bool_Lambda__87081(
            this,
            object,
            rtt.value(),
            config,
            false,
            WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1083::<StringEscapeAnalysisReducer_6c3f> {
                this_: this,
                end_label,
            },
            WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1091::<StringEscapeAnalysisReducer_6c3f> {
                this_: this,
                end_label,
            },
        );
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_28cfe(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, end_label, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Word32(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_ec4df(
        this: *mut Self,
        map: V<Map>,
        early_exit_handler: *mut WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1053<
            StringEscapeAnalysisReducer_6c3f,
        >,
    ) {
        let instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadInstanceTypeField_V_Map_3e710(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
        let comparison_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_76731(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32));
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_f57e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_8ab5f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_32d56(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_4debf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new((instance_types::LAST_WASM_OBJECT_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32) as u32), ConstOrV_Word32_u32::new_Word32(comparison_value)), branch_hint::kFalse), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1053::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_a7eb0(early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_920c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(comparison_value), ConstOrV_Word32_u32::new((instance_types::WASM_CUSTOM_MAP_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32) as u32)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<StringEscapeAnalysisReducer_6c3f> { negated: true, result_value: false, _of: std::marker::PhantomData });
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_9cf1d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_fbaa5(
        this: *mut Self,
        map: V<Map>,
        early_exit_handler: *mut WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1083<
            StringEscapeAnalysisReducer_6c3f,
        >,
    ) {
        let instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadInstanceTypeField_V_Map_3e710(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
        let comparison_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_76731(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32));
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_f57e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_8ab5f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_32d56(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_4debf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new((instance_types::LAST_WASM_OBJECT_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32) as u32), ConstOrV_Word32_u32::new_Word32(comparison_value)), branch_hint::kFalse), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1083::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_10d2a(early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_920c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(comparison_value), ConstOrV_Word32_u32::new((instance_types::WASM_CUSTOM_MAP_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32) as u32)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<StringEscapeAnalysisReducer_6c3f> { negated: true, result_value: false, _of: std::marker::PhantomData });
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_9cf1d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_d980d(
        this: *mut Self,
        map: V<Map>,
        early_exit_handler: *mut WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1253<
            StringEscapeAnalysisReducer_6c3f,
        >,
    ) {
        let instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadInstanceTypeField_V_Map_3e710(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
        let comparison_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_76731(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32));
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_f57e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_8ab5f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_32d56(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_4debf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new((instance_types::LAST_WASM_OBJECT_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32) as u32), ConstOrV_Word32_u32::new_Word32(comparison_value)), branch_hint::kFalse), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1253::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_246d5(early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_920c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(comparison_value), ConstOrV_Word32_u32::new((instance_types::WASM_CUSTOM_MAP_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32) as u32)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<StringEscapeAnalysisReducer_6c3f> { negated: true, result_value: false, _of: std::marker::PhantomData });
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_9cf1d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmObjectCheck_Lambda_V_Map_Lambda_ref_1109_de214(
        this: *mut Self,
        map: V<Map>,
        early_exit_handler: *mut WasmLoweringReducer_RejectNonWasmObject_Lambda<StringEscapeAnalysisReducer_6c3f>,
    ) {
        let instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadInstanceTypeField_V_Map_3e710(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
        let comparison_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_76731(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32));
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_f57e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_8ab5f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_32d56(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_4debf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new((instance_types::LAST_WASM_OBJECT_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32) as u32), ConstOrV_Word32_u32::new_Word32(comparison_value)), branch_hint::kFalse), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    WasmLoweringReducer_RejectNonWasmObject_Lambda::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_4c4f9(early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_920c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(comparison_value), ConstOrV_Word32_u32::new((instance_types::WASM_CUSTOM_MAP_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32) as u32)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<StringEscapeAnalysisReducer_6c3f> { negated: true, result_value: false, _of: std::marker::PhantomData });
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_9cf1d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmObjectCheck_Lambda_V_Map_Lambda_ref_1109_86158(
        this: *mut Self,
        map: V<Map>,
        early_exit_handler: *mut WasmLoweringReducer_TrapOnNonWasmObject_Lambda<StringEscapeAnalysisReducer_6c3f>,
    ) {
        let instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadInstanceTypeField_V_Map_3e710(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
        let comparison_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_76731(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32));
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_f57e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_8ab5f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_32d56(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_4debf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new((instance_types::LAST_WASM_OBJECT_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32) as u32), ConstOrV_Word32_u32::new_Word32(comparison_value)), branch_hint::kFalse), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    WasmLoweringReducer_TrapOnNonWasmObject_Lambda::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_65e67(early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_920c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(comparison_value), ConstOrV_Word32_u32::new((instance_types::WASM_CUSTOM_MAP_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32) as u32)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<StringEscapeAnalysisReducer_6c3f> { negated: true, result_value: false, _of: std::marker::PhantomData });
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_9cf1d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmTypeCheckRtt_Lambda_Lambda_V_Object_V_Map_WasmTypeCheckConfig_bool_Lambda__99af8(
        this: *mut Self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        mut early_exit_handler: WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1053<StringEscapeAnalysisReducer_6c3f>,
        result_handler: WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1069<StringEscapeAnalysisReducer_6c3f>,
    ) {
        let rtt_depth = GetSubtypingDepth((*this).module_, config.to.ref_index());
        let object_can_be_i31 = config.from.base.can_be_i31();
        let is_cast_from_any = config.from.base.is_reference_to(generic_kind::kAny);
        // Non-shared anyref may contain shared objects.
        let shared_base = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(
            (*v8_flags.p()).wasm_shared.to_bool()
                && (*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&config.from.base.is_shared())
                    || config.from.base.is_reference_to(generic_kind::kAny)),
        );
        let only_needs_not_smi_check = !config.to.base.can_be_i31()
            && IsHeapSubtypeOf(config.from.AsNonI31().heap_type(), config.to.heap_type(), (*this).module_)
            && !(TypeDefinition::has_descriptor(WasmModule::type_((*this).module_, config.to.ref_index()))
                && config.exactness == kExactMatchOnly);
        if config.from.base.is_nullable()
            && if config.to.base.is_nullable() { !only_needs_not_smi_check } else { !skip_failing_null_check }
        {
            WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1053::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_a7eb0(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsNull_V_Object_ValueType_10847(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object, kWasmAnyRef.base.to_ValueType()), branch_hint::kFalse), WasmLoweringReducer_EarlyExitConfig::<StringEscapeAnalysisReducer_6c3f> { negated: false, result_value: config.to.base.is_nullable(), _of: std::marker::PhantomData });
        }
        if only_needs_not_smi_check {
            WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1069::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_V_Word32_const_f9820(&raw const result_handler, if object_can_be_i31 { AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_920c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsSmi_V_Object_75a6e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object)), ConstOrV_Word32_u32::new(0)) } else { AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Constant_i32_5e9c8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, 1) });
            return;
        }
        if object_can_be_i31 {
            WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1053::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_a7eb0(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsSmi_V_Object_75a6e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object), branch_hint::kNone), WasmLoweringReducer_EarlyExitConfig::<StringEscapeAnalysisReducer_6c3f> { negated: false, result_value: config.to.base.can_be_i31(), _of: std::marker::PhantomData });
        }
        let map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadMapField_V_Object_SharedFlag_d802d(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
            WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1069::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_V_Word32_const_f9820(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9b00f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(rtt)));
        } else if config.exactness == kExactMatchLastSupertype {
            // This only used for custom descriptors, and only structs can have them.
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_ec4df(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let maybe_match = Self::turboshaft_LoadImmediateSuperRTT_V_Map_d6932(this, map);
            WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1069::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_V_Word32_const_f9820(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9b00f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(maybe_match), V::<MaybeObject>::new_T::<Map>(rtt)));
        } else {
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1053::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_a7eb0(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9b00f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(rtt)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<StringEscapeAnalysisReducer_6c3f> { negated: false, result_value: true, _of: std::marker::PhantomData });
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_ec4df(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let type_info =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadWasmTypeInfo_V_Map_94ca0(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                let supertypes_length = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_UntagSmi_V_Smi_d50ec(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<Smi>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, type_info.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedSigned(), offset_of!(WasmTypeInfo, supertypes_length_) as i32)));
                WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1053::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_a7eb0(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_4debf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(rtt_depth as u32), ConstOrV_Word32_u32::new_Word32(supertypes_length)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<StringEscapeAnalysisReducer_6c3f> { negated: true, result_value: false, _of: std::marker::PhantomData });
            }
            let maybe_match = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, type_info.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), WasmTypeInfo::kSupertypesOffset.wrapping_add(kTaggedSize.wrapping_mul(rtt_depth))));
            WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1069::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_V_Word32_const_f9820(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9b00f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(maybe_match), V::<MaybeObject>::new_T::<Map>(rtt)));
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmTypeCheckRtt_Lambda_Lambda_V_Object_V_Map_WasmTypeCheckConfig_bool_Lambda__87081(
        this: *mut Self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        mut early_exit_handler: WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1083<
            StringEscapeAnalysisReducer_6c3f,
        >,
        result_handler: WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1091<StringEscapeAnalysisReducer_6c3f>,
    ) {
        let rtt_depth = GetSubtypingDepth((*this).module_, config.to.ref_index());
        let object_can_be_i31 = config.from.base.can_be_i31();
        let is_cast_from_any = config.from.base.is_reference_to(generic_kind::kAny);
        // Non-shared anyref may contain shared objects.
        let shared_base = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(
            (*v8_flags.p()).wasm_shared.to_bool()
                && (*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&config.from.base.is_shared())
                    || config.from.base.is_reference_to(generic_kind::kAny)),
        );
        let only_needs_not_smi_check = !config.to.base.can_be_i31()
            && IsHeapSubtypeOf(config.from.AsNonI31().heap_type(), config.to.heap_type(), (*this).module_)
            && !(TypeDefinition::has_descriptor(WasmModule::type_((*this).module_, config.to.ref_index()))
                && config.exactness == kExactMatchOnly);
        if config.from.base.is_nullable()
            && if config.to.base.is_nullable() { !only_needs_not_smi_check } else { !skip_failing_null_check }
        {
            WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1083::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_10d2a(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsNull_V_Object_ValueType_10847(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object, kWasmAnyRef.base.to_ValueType()), branch_hint::kFalse), WasmLoweringReducer_EarlyExitConfig::<StringEscapeAnalysisReducer_6c3f> { negated: false, result_value: config.to.base.is_nullable(), _of: std::marker::PhantomData });
        }
        if only_needs_not_smi_check {
            WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1091::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_V_Word32_const_60165(&raw const result_handler, if object_can_be_i31 { AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_920c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsSmi_V_Object_75a6e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object)), ConstOrV_Word32_u32::new(0)) } else { AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Constant_i32_5e9c8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, 1) });
            return;
        }
        if object_can_be_i31 {
            WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1083::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_10d2a(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsSmi_V_Object_75a6e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object), branch_hint::kNone), WasmLoweringReducer_EarlyExitConfig::<StringEscapeAnalysisReducer_6c3f> { negated: false, result_value: config.to.base.can_be_i31(), _of: std::marker::PhantomData });
        }
        let map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadMapField_V_Object_SharedFlag_d802d(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
            WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1091::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_V_Word32_const_60165(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9b00f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(rtt)));
        } else if config.exactness == kExactMatchLastSupertype {
            // This only used for custom descriptors, and only structs can have them.
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_fbaa5(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let maybe_match = Self::turboshaft_LoadImmediateSuperRTT_V_Map_d6932(this, map);
            WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1091::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_V_Word32_const_60165(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9b00f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(maybe_match), V::<MaybeObject>::new_T::<Map>(rtt)));
        } else {
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1083::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_10d2a(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9b00f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(rtt)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<StringEscapeAnalysisReducer_6c3f> { negated: false, result_value: true, _of: std::marker::PhantomData });
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_fbaa5(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let type_info =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadWasmTypeInfo_V_Map_94ca0(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                let supertypes_length = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_UntagSmi_V_Smi_d50ec(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<Smi>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, type_info.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedSigned(), offset_of!(WasmTypeInfo, supertypes_length_) as i32)));
                WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1083::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_10d2a(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_4debf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(rtt_depth as u32), ConstOrV_Word32_u32::new_Word32(supertypes_length)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<StringEscapeAnalysisReducer_6c3f> { negated: true, result_value: false, _of: std::marker::PhantomData });
            }
            let maybe_match = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, type_info.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), WasmTypeInfo::kSupertypesOffset.wrapping_add(kTaggedSize.wrapping_mul(rtt_depth))));
            WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1091::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_V_Word32_const_60165(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9b00f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(maybe_match), V::<MaybeObject>::new_T::<Map>(rtt)));
        }
    }

    #[inline]
    pub unsafe fn turboshaft_EmitWasmTypeCheckRtt_Lambda_Lambda_V_Object_V_Map_WasmTypeCheckConfig_bool_Lambda__533f8(
        this: *mut Self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        mut early_exit_handler: WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1253<
            StringEscapeAnalysisReducer_6c3f,
        >,
        result_handler: WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1262<StringEscapeAnalysisReducer_6c3f>,
    ) {
        let rtt_depth = GetSubtypingDepth((*this).module_, config.to.ref_index());
        let object_can_be_i31 = config.from.base.can_be_i31();
        let is_cast_from_any = config.from.base.is_reference_to(generic_kind::kAny);
        // Non-shared anyref may contain shared objects.
        let shared_base = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(
            (*v8_flags.p()).wasm_shared.to_bool()
                && (*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&config.from.base.is_shared())
                    || config.from.base.is_reference_to(generic_kind::kAny)),
        );
        let only_needs_not_smi_check = !config.to.base.can_be_i31()
            && IsHeapSubtypeOf(config.from.AsNonI31().heap_type(), config.to.heap_type(), (*this).module_)
            && !(TypeDefinition::has_descriptor(WasmModule::type_((*this).module_, config.to.ref_index()))
                && config.exactness == kExactMatchOnly);
        if config.from.base.is_nullable()
            && if config.to.base.is_nullable() { !only_needs_not_smi_check } else { !skip_failing_null_check }
        {
            WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1253::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_246d5(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsNull_V_Object_ValueType_10847(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object, kWasmAnyRef.base.to_ValueType()), branch_hint::kFalse), WasmLoweringReducer_EarlyExitConfig::<StringEscapeAnalysisReducer_6c3f> { negated: false, result_value: config.to.base.is_nullable(), _of: std::marker::PhantomData });
        }
        if only_needs_not_smi_check {
            WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1262::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_V_Word32_const_a9b31(&raw const result_handler, if object_can_be_i31 { AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_920c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsSmi_V_Object_75a6e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object)), ConstOrV_Word32_u32::new(0)) } else { AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Constant_i32_5e9c8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, 1) });
            return;
        }
        if object_can_be_i31 {
            WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1253::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_246d5(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsSmi_V_Object_75a6e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, object), branch_hint::kNone), WasmLoweringReducer_EarlyExitConfig::<StringEscapeAnalysisReducer_6c3f> { negated: false, result_value: config.to.base.can_be_i31(), _of: std::marker::PhantomData });
        }
        let map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadMapField_V_Object_SharedFlag_d802d(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
            WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1262::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_V_Word32_const_a9b31(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9b00f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(rtt)));
        } else if config.exactness == kExactMatchLastSupertype {
            // This only used for custom descriptors, and only structs can have them.
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_d980d(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let maybe_match = Self::turboshaft_LoadImmediateSuperRTT_V_Map_d6932(this, map);
            WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1262::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_V_Word32_const_a9b31(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9b00f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(maybe_match), V::<MaybeObject>::new_T::<Map>(rtt)));
        } else {
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1253::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_246d5(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9b00f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(rtt)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<StringEscapeAnalysisReducer_6c3f> { negated: false, result_value: true, _of: std::marker::PhantomData });
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::turboshaft_EmitWasmObjectCheck_Lambda_ref_V_Map_Lambda_ref_1109_d980d(
                    this,
                    map,
                    &raw mut early_exit_handler,
                );
            }
            let type_info =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadWasmTypeInfo_V_Map_94ca0(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                let supertypes_length = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_UntagSmi_V_Smi_d50ec(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<Smi>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, type_info.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedSigned(), offset_of!(WasmTypeInfo, supertypes_length_) as i32)));
                WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1253::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_ConditionWithHint_EarlyExitConfig_const_246d5(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_4debf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(rtt_depth as u32), ConstOrV_Word32_u32::new_Word32(supertypes_length)), branch_hint::kTrue), WasmLoweringReducer_EarlyExitConfig::<StringEscapeAnalysisReducer_6c3f> { negated: true, result_value: false, _of: std::marker::PhantomData });
            }
            let maybe_match = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, type_info.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), WasmTypeInfo::kSupertypesOffset.wrapping_add(kTaggedSize.wrapping_mul(rtt_depth))));
            WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1262::<StringEscapeAnalysisReducer_6c3f>::turboshaft_call_V_Word32_const_a9b31(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9b00f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(maybe_match), V::<MaybeObject>::new_T::<Map>(rtt)));
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ShouldLowerIntoBranch_OpIndex_WasmTypeCheckOp_ref_c0732(
        this: *mut Self,
        ig_index: OpIndex,
        check: *const WasmTypeCheckOp,
    ) -> bool {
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
        let block = GraphVisitor::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::current_input_block(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f,
        );
        if !Block::Contains(block, ig_index) {
            return false;
        }
        let branch = Operation::turboshaft_TryCast_const_1024_c504d::<
            BranchOp,
            { OperationT::<BranchOp>::turboshaft_opcode_5cf51 },
        >(Block::turboshaft_LastOperation_Graph_ref_const_7c866(
            block,
            Assembler_GraphVisitor_bef9::input_graph(Self::Asm::<Assembler_GraphVisitor_bef9>(this)),
        ));
        !branch.is_null() && BranchOp::condition(branch).base.op_eq(ig_index)
    }

    #[inline]
    pub unsafe fn turboshaft_BranchOnWasmTypeCheckRtt_V_Object_V_Map_WasmTypeCheckConfig_Block_ptr_Bl_49cce(
        this: *mut Self,
        object: V<Object>,
        rtt: V<Map>,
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
            WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1253::<StringEscapeAnalysisReducer_6c3f> {
                this_: this,
                if_true,
                if_false,
            },
            WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1262::<StringEscapeAnalysisReducer_6c3f> {
                this_: this,
                if_true,
                if_false,
                hint,
            },
        );
    }

    #[inline]
    pub unsafe fn turboshaft_LowerGlobalSetOrGet_V_WasmTrustedInstanceData_V_Any_WasmGlobal_ptr__a670c(
        this: *mut Self,
        instance: V<WasmTrustedInstanceData>,
        value: V<Any>,
        global: *const WasmGlobal,
        mode: WasmLoweringReducer_GlobalMode,
    ) -> OpIndex {
        let is_mutable = (*global).mutability;
        if is_mutable && (*global).imported {
            let buffers = V::<FixedArray>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, instance.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), WasmTrustedInstanceData::kImportedMutableGlobalsBuffersOffset as i32));
            let offsets = V::<FixedArray>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, instance.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), WasmTrustedInstanceData::kImportedMutableGlobalsOffsetsOffset as i32));
            let buffer = V_Union_ByteArray_FixedArray::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, buffers.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::AnyTagged(), <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049((*global).mutable_imported_global_index as i32)));
            let offset_from_tagged_buffer = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ChangeUint32ToUintPtr_V_Word32_d3098(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_b2e17(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, offsets.base, OptionalOpIndex::new_OpIndex(OpIndex::Invalid()), LoadOp_Kind::TaggedBase(), MemoryRepresentation::Uint32(), FixedIntegerArrayBase::<u32, ByteArray>::internal_OffsetOfElementAt_i32_4446f((*global).mutable_imported_global_index as i32), 0)));
            // Note: We need to use `{Load,Store}Op::Kind::TaggedBase()` below for
            // correct typing, but that automatically subtracts `kHeapObjectTag` so we
            // explicitly add it back as immediate offset.
            // This results in a more compact memory operand (no immediate).
            if mode == wasm_lowering_reducer_global_mode::kLoad {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_b2e17(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, buffer.base, OptionalOpIndex::new_OpIndex(offset_from_tagged_buffer.base), LoadOp_Kind::TaggedBase(), Self::RepresentationFor(this, (*global).type_, true), kHeapObjectTag, 0);
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_a8e5c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, buffer.base, OptionalOpIndex::new_OpIndex(offset_from_tagged_buffer.base), value.base, LoadOp_Kind::TaggedBase(), Self::RepresentationFor(this, (*global).type_, true), if (*global).type_.base.is_ref() { kFullWriteBarrier } else { kNoWriteBarrier }, kHeapObjectTag, 0, false, kTrustedPointerNullTag);
            }
            OpIndex::Invalid()
        } else if (*global).type_.base.is_ref() {
            let buffer = V::<FixedArray>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, instance.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), WasmTrustedInstanceData::kTaggedGlobalsBufferOffset as i32));
            let offset = <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(
                *(*global).index_in_buffer() as i32,
            );
            if mode == wasm_lowering_reducer_global_mode::kLoad {
                let mut load_kind = LoadOp_Kind::TaggedBase();
                if !is_mutable {
                    load_kind = load_kind.Immutable();
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, buffer.base, load_kind, MemoryRepresentation::AnyTagged(), offset)
            } else {
                // TODO(jkummerow): Set {WriteBarrierKind::kPointerWriteBarrier} when
                // we know that {value} cannot be a Smi.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_ceb70(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, buffer.base, value.base, LoadOp_Kind::TaggedBase(), MemoryRepresentation::AnyTagged(), kFullWriteBarrier, offset, false, kTrustedPointerNullTag);
                OpIndex::Invalid()
            }
        } else {
            let buffer = V::<ByteArray>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, instance.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), WasmTrustedInstanceData::kUntaggedGlobalsBufferOffset as i32));
            let offset = <PrimitiveArrayBase<ByteArray, u8>>::internal_OffsetOfElementAt_i32_f163e(
                *(*global).index_in_buffer() as i32,
            );
            if mode == wasm_lowering_reducer_global_mode::kLoad {
                let mut load_kind = LoadOp_Kind::TaggedBase();
                if !is_mutable {
                    load_kind = load_kind.Immutable();
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, buffer.base, load_kind, Self::RepresentationFor(this, (*global).type_, true), offset)
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_ceb70(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, buffer.base, value.base, LoadOp_Kind::TaggedBase(), Self::RepresentationFor(this, (*global).type_, true), kNoWriteBarrier, offset, false, kTrustedPointerNullTag);
                OpIndex::Invalid()
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_RejectNonWasmObject_V_Map_Label_Word32_ref_a6251(
        this: *mut Self,
        map: V<Map>,
        result_label: *mut turboshaft_Label_6dde7<WordWithBits<32>>,
    ) {
        Self::turboshaft_EmitWasmObjectCheck_Lambda_V_Map_Lambda_ref_1109_de214(
            this,
            map,
            &mut WasmLoweringReducer_RejectNonWasmObject_Lambda::<StringEscapeAnalysisReducer_6c3f> {
                this_: this,
                result_label,
            },
        );
    }

    #[inline]
    pub unsafe fn turboshaft_TrapOnNonWasmObject_V_Map_OptionalV_EagerFrameState_6b2b8(
        this: *mut Self,
        map: V<Map>,
        frame_state: OptionalV<EagerFrameState>,
    ) {
        Self::turboshaft_EmitWasmObjectCheck_Lambda_V_Map_Lambda_ref_1109_86158(
            this,
            map,
            &mut WasmLoweringReducer_TrapOnNonWasmObject_Lambda::<StringEscapeAnalysisReducer_6c3f> {
                this_: this,
                frame_state,
            },
        );
    }
}

impl<Next: Copy> WasmLoweringReducer<Next> {
    #[inline]
    pub unsafe fn Asm<T: Copy>(this: *mut Self) -> *mut T { (this as *mut u8).sub(32) as *mut T }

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

    #[inline]
    pub unsafe fn null_checks_for_struct_op(
        this: *mut Self,
        null_check: CheckForNull,
        field_index: i32,
    ) -> pair<bool, bool> {
        let explicit_null_check = null_check == kWithNullCheck
            && ((*this).null_check_strategy_ == null_check_strategy::kExplicit
                || field_index > kMaxStructFieldIndexForImplicitNullCheck);
        let implicit_null_check = null_check == kWithNullCheck && !explicit_null_check;
        pair::<bool, bool>::__Cr_new_T_T_155_a811d(explicit_null_check, implicit_null_check)
    }
}

pub const WasmLoweringReducer_ReduceStringPrepareForGetCodeUnit_kIsDirectStringTag: i32 = 0;

pub type WasmLoweringReducer_GlobalMode = i32;
pub mod wasm_lowering_reducer_global_mode {
    pub const kLoad: i32 = 0;
    pub const kStore: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1053<Next> {
    pub this_: *mut WasmLoweringReducer<Next>,
    pub frame_state: OptionalV<EagerFrameState>,
    pub end_label: *mut turboshaft_Label_12b82,
}

impl WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1053<MachineOptimizationReducer<EmitProjectionReducer_3688>> {
    #[inline]
    pub unsafe fn turboshaft_call_ConditionWithHint_EarlyExitConfig_const_115d9(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: WasmLoweringReducer_EarlyExitConfig<MachineOptimizationReducer<EmitProjectionReducer_3688>>,
    ) {
        if early_exit.result_value {
            if early_exit.negated {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_c8ed3(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::Asm::<Assembler_GraphVisitor_c47c>((*this).this_)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, condition, (*this).end_label, rt::zeroed!(__Cr_tuple_ae173));
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_a3005(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::Asm::<Assembler_GraphVisitor_c47c>((*this).this_)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, condition, (*this).end_label, rt::zeroed!(__Cr_tuple_ae173));
            }
        } else if early_exit.negated {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_1a44f(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::Asm::<Assembler_GraphVisitor_c47c>((*this).this_)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(condition.condition()), (*this).frame_state, trap_id::kTrapIllegalCast);
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_fc6dc(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::Asm::<Assembler_GraphVisitor_c47c>((*this).this_)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(condition.condition()), (*this).frame_state, trap_id::kTrapIllegalCast);
        }
    }
}

impl WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1053<StringEscapeAnalysisReducer_6c3f> {
    #[inline]
    pub unsafe fn turboshaft_call_ConditionWithHint_EarlyExitConfig_const_a7eb0(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: WasmLoweringReducer_EarlyExitConfig<StringEscapeAnalysisReducer_6c3f>,
    ) {
        if early_exit.result_value {
            if early_exit.negated {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_f3e3f(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer_6c3f>::Asm::<Assembler_GraphVisitor_bef9>((*this).this_)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, condition, (*this).end_label, rt::zeroed!(__Cr_tuple_ae173));
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_599fd(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer_6c3f>::Asm::<Assembler_GraphVisitor_bef9>((*this).this_)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, condition, (*this).end_label, rt::zeroed!(__Cr_tuple_ae173));
            }
        } else if early_exit.negated {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_f0c00(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer_6c3f>::Asm::<Assembler_GraphVisitor_bef9>((*this).this_)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(condition.condition()), (*this).frame_state, trap_id::kTrapIllegalCast);
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_df6a7(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer_6c3f>::Asm::<Assembler_GraphVisitor_bef9>((*this).this_)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(condition.condition()), (*this).frame_state, trap_id::kTrapIllegalCast);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1069<Next> {
    pub this_: *mut WasmLoweringReducer<Next>,
    pub frame_state: OptionalV<EagerFrameState>,
    pub end_label: *mut turboshaft_Label_12b82,
}

impl WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1069<MachineOptimizationReducer<EmitProjectionReducer_3688>> {
    #[inline]
    pub unsafe fn turboshaft_call_V_Word32_const_1d953(this: *const Self, condition: V<WordWithBits<32>>) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_1a44f(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::Asm::<Assembler_GraphVisitor_c47c>((*this).this_)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(condition), (*this).frame_state, trap_id::kTrapIllegalCast);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_6ba9a(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::Asm::<Assembler_GraphVisitor_c47c>((*this).this_)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, (*this).end_label, rt::zeroed!(__Cr_tuple_ae173));
    }
}

impl WasmLoweringReducer_ReduceWasmTypeCastRtt_Lambda_1069<StringEscapeAnalysisReducer_6c3f> {
    #[inline]
    pub unsafe fn turboshaft_call_V_Word32_const_f9820(this: *const Self, condition: V<WordWithBits<32>>) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_f0c00(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer_6c3f>::Asm::<Assembler_GraphVisitor_bef9>((*this).this_)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(condition), (*this).frame_state, trap_id::kTrapIllegalCast);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_9812b(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer_6c3f>::Asm::<Assembler_GraphVisitor_bef9>((*this).this_)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, (*this).end_label, rt::zeroed!(__Cr_tuple_ae173));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1083<Next> {
    pub this_: *mut WasmLoweringReducer<Next>,
    pub end_label: *mut turboshaft_Label_6dde7<WordWithBits<32>>,
}

impl WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1083<MachineOptimizationReducer<EmitProjectionReducer_3688>> {
    #[inline]
    pub unsafe fn turboshaft_call_ConditionWithHint_EarlyExitConfig_const_4714b(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: WasmLoweringReducer_EarlyExitConfig<MachineOptimizationReducer<EmitProjectionReducer_3688>>,
    ) {
        if early_exit.negated {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_0473e(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::Asm::<Assembler_GraphVisitor_c47c>((*this).this_)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, condition, (*this).end_label, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_bool_ref_0(early_exit.result_value));
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_35a30(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::Asm::<Assembler_GraphVisitor_c47c>((*this).this_)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, condition, (*this).end_label, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_bool_ref_0(early_exit.result_value));
        }
    }
}

impl WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1083<StringEscapeAnalysisReducer_6c3f> {
    #[inline]
    pub unsafe fn turboshaft_call_ConditionWithHint_EarlyExitConfig_const_10d2a(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: WasmLoweringReducer_EarlyExitConfig<StringEscapeAnalysisReducer_6c3f>,
    ) {
        if early_exit.negated {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_0870e(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer_6c3f>::Asm::<Assembler_GraphVisitor_bef9>((*this).this_)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, condition, (*this).end_label, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_bool_ref_0(early_exit.result_value));
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_b3a39(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer_6c3f>::Asm::<Assembler_GraphVisitor_bef9>((*this).this_)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, condition, (*this).end_label, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_bool_ref_0(early_exit.result_value));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1091<Next> {
    pub this_: *mut WasmLoweringReducer<Next>,
    pub end_label: *mut turboshaft_Label_6dde7<WordWithBits<32>>,
}

impl WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1091<MachineOptimizationReducer<EmitProjectionReducer_3688>> {
    #[inline]
    pub unsafe fn turboshaft_call_V_Word32_const_64b64(this: *const Self, condition: V<WordWithBits<32>>) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__48cc1(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::Asm::<Assembler_GraphVisitor_c47c>((*this).this_)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, (*this).end_label, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(condition));
    }
}

impl WasmLoweringReducer_ReduceWasmTypeCheckRtt_Lambda_1091<StringEscapeAnalysisReducer_6c3f> {
    #[inline]
    pub unsafe fn turboshaft_call_V_Word32_const_60165(this: *const Self, condition: V<WordWithBits<32>>) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__b524d(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer_6c3f>::Asm::<Assembler_GraphVisitor_bef9>((*this).this_)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, (*this).end_label, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(condition));
    }
}

/// An early exit of a type check: when its condition is true (or false, if
/// {negated}), the result of the type check is {result_value}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_EarlyExitConfig<Next> {
    pub negated: bool,
    pub result_value: bool,
    pub _of: std::marker::PhantomData<Next>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1253<Next> {
    pub this_: *mut WasmLoweringReducer<Next>,
    pub if_true: *mut Block,
    pub if_false: *mut Block,
}

impl WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1253<MachineOptimizationReducer<EmitProjectionReducer_3688>> {
    #[inline]
    pub unsafe fn turboshaft_call_ConditionWithHint_EarlyExitConfig_const_7ffbd(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: WasmLoweringReducer_EarlyExitConfig<MachineOptimizationReducer<EmitProjectionReducer_3688>>,
    ) {
        let target: *mut Block = if early_exit.result_value { (*this).if_true } else { (*this).if_false };
        if early_exit.negated {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_GotoIfNot_ConditionWithHint_Block_ptr_40e2a(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::Asm::<Assembler_GraphVisitor_c47c>((*this).this_)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, condition, target);
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_GotoIf_ConditionWithHint_Block_ptr_24944(
                &raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::Asm::<
                    Assembler_GraphVisitor_c47c,
                >((*this).this_))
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

impl WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1253<StringEscapeAnalysisReducer_6c3f> {
    #[inline]
    pub unsafe fn turboshaft_call_ConditionWithHint_EarlyExitConfig_const_246d5(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: WasmLoweringReducer_EarlyExitConfig<StringEscapeAnalysisReducer_6c3f>,
    ) {
        let target: *mut Block = if early_exit.result_value { (*this).if_true } else { (*this).if_false };
        if early_exit.negated {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_GotoIfNot_ConditionWithHint_Block_ptr_e353b(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer_6c3f>::Asm::<Assembler_GraphVisitor_bef9>((*this).this_)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, condition, target);
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_GotoIf_ConditionWithHint_Block_ptr_b18a4(
                &raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer_6c3f>::Asm::<Assembler_GraphVisitor_bef9>(
                    (*this).this_,
                ))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
pub struct WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1262<Next> {
    pub this_: *mut WasmLoweringReducer<Next>,
    pub if_true: *mut Block,
    pub if_false: *mut Block,
    pub hint: BranchHint,
}

impl WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1262<MachineOptimizationReducer<EmitProjectionReducer_3688>> {
    #[inline]
    pub unsafe fn turboshaft_call_V_Word32_const_4192a(this: *const Self, condition: V<WordWithBits<32>>) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_Branch_ConditionWithHint_Block_ptr_Block_ptr_8805c(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::Asm::<Assembler_GraphVisitor_c47c>((*this).this_)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConditionWithHint::new(condition, (*this).hint), (*this).if_true, (*this).if_false);
    }
}

impl WasmLoweringReducer_BranchOnWasmTypeCheckRtt_Lambda_1262<StringEscapeAnalysisReducer_6c3f> {
    #[inline]
    pub unsafe fn turboshaft_call_V_Word32_const_a9b31(this: *const Self, condition: V<WordWithBits<32>>) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Branch_ConditionWithHint_Block_ptr_Block_ptr_8ed45(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer_6c3f>::Asm::<Assembler_GraphVisitor_bef9>((*this).this_)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(condition, (*this).hint), (*this).if_true, (*this).if_false);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_RejectNonWasmObject_Lambda<Next> {
    pub this_: *mut WasmLoweringReducer<Next>,
    pub result_label: *mut turboshaft_Label_6dde7<WordWithBits<32>>,
}

impl WasmLoweringReducer_RejectNonWasmObject_Lambda<MachineOptimizationReducer<EmitProjectionReducer_3688>> {
    #[inline]
    pub unsafe fn turboshaft_call_ConditionWithHint_EarlyExitConfig_const_ac708(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: WasmLoweringReducer_EarlyExitConfig<MachineOptimizationReducer<EmitProjectionReducer_3688>>,
    ) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_0473e(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::Asm::<Assembler_GraphVisitor_c47c>((*this).this_)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, condition, (*this).result_label, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
    }
}

impl WasmLoweringReducer_RejectNonWasmObject_Lambda<StringEscapeAnalysisReducer_6c3f> {
    #[inline]
    pub unsafe fn turboshaft_call_ConditionWithHint_EarlyExitConfig_const_4c4f9(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: WasmLoweringReducer_EarlyExitConfig<StringEscapeAnalysisReducer_6c3f>,
    ) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_0870e(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer_6c3f>::Asm::<Assembler_GraphVisitor_bef9>((*this).this_)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, condition, (*this).result_label, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer_TrapOnNonWasmObject_Lambda<Next> {
    pub this_: *mut WasmLoweringReducer<Next>,
    pub frame_state: OptionalV<EagerFrameState>,
}

impl WasmLoweringReducer_TrapOnNonWasmObject_Lambda<MachineOptimizationReducer<EmitProjectionReducer_3688>> {
    #[inline]
    pub unsafe fn turboshaft_call_ConditionWithHint_EarlyExitConfig_const_ca408(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: WasmLoweringReducer_EarlyExitConfig<MachineOptimizationReducer<EmitProjectionReducer_3688>>,
    ) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_60e2>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_1a44f(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::Asm::<Assembler_GraphVisitor_c47c>((*this).this_)).base_GraphVisitor_f667.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(condition.condition()), (*this).frame_state, trap_id::kTrapIllegalCast);
    }
}

impl WasmLoweringReducer_TrapOnNonWasmObject_Lambda<StringEscapeAnalysisReducer_6c3f> {
    #[inline]
    pub unsafe fn turboshaft_call_ConditionWithHint_EarlyExitConfig_const_65e67(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: WasmLoweringReducer_EarlyExitConfig<StringEscapeAnalysisReducer_6c3f>,
    ) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_f0c00(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer_6c3f>::Asm::<Assembler_GraphVisitor_bef9>((*this).this_)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(condition.condition()), (*this).frame_state, trap_id::kTrapIllegalCast);
    }
}
