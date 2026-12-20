// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/dataview-lowering-reducer.h

use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{
    ExternalArrayType, branch_hint, kExternalBigInt64Array, kExternalBigUint64Array, kExternalFloat16Array,
    kExternalFloat32Array, kExternalFloat64Array, kExternalInt16Array, kExternalInt32Array, kExternalInt8Array,
    kExternalUint16Array, kExternalUint32Array, kExternalUint8Array, kExternalUint8ClampedArray,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, AssemblerOpInterface_ControlFlowHelper_IfState, Assembler_9a5c, Assembler_GraphVisitor_bef9,
    ConditionWithHint, EmitProjectionReducer_06b8, EmitProjectionReducer_a479, GraphEmitter_3461, GraphEmitter_f57e,
    ReducerBase,
};
use crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer;
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Float32_f32, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, OptionalOpIndex,
    V, WordWithBits,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer_d739;
use crate::src::compiler::turboshaft::operations::{LoadOp_Kind, RegisterRepresentationForArrayType};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer_6c3f;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::write_barrier_kind::kNoWriteBarrier;
use crate::src::objects::objects::Object;
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataViewLoweringReducer<Next> {
    pub base: Next,
}

pub type DataViewLoweringReducer_4fec =
    DataViewLoweringReducer<FastApiCallLoweringReducer<VariableReducer<EmitProjectionReducer_06b8>>>;

impl DataViewLoweringReducer_4fec {
    #[inline]
    pub unsafe fn turboshaft_ctor_72971(this: *mut Self) {
        FastApiCallLoweringReducer::<VariableReducer<EmitProjectionReducer_06b8>>::turboshaft_ctor_90059(
            this as *mut FastApiCallLoweringReducer<VariableReducer<EmitProjectionReducer_06b8>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_ad8d1(this: *mut Self) {
        FastApiCallLoweringReducer::<VariableReducer<EmitProjectionReducer_06b8>>::turboshaft_dtor_52ad0(
            this as *mut FastApiCallLoweringReducer<VariableReducer<EmitProjectionReducer_06b8>>,
        );
    }
}

impl DataViewLoweringReducer<MachineLoweringReducer_d739> {
    #[inline]
    pub unsafe fn turboshaft_ctor_977d5(this: *mut Self) {
        MachineLoweringReducer_d739::turboshaft_ctor_f1b13(this as *mut MachineLoweringReducer_d739);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_2527f(this: *mut Self) {
        MachineLoweringReducer_d739::turboshaft_dtor_63e69(this as *mut MachineLoweringReducer_d739);
    }

    #[inline]
    pub unsafe fn turboshaft_BuildReverseBytes_ExternalArrayType_OpIndex_e6942(
        this: *mut Self,
        type_: ExternalArrayType,
        value: OpIndex,
    ) -> OpIndex {
        match type_ {
            kExternalInt8Array | kExternalUint8Array | kExternalUint8ClampedArray => return value,
            kExternalInt16Array => return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32ShiftRightArithmetic_ConstOrV_Word32_u32_ConstOrV_Word32_u32_f7411(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32ReverseBytes_ConstOrV_Word32_u32_fcad1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(value))), ConstOrV_Word32_u32::new(16)).base,
            kExternalFloat16Array | kExternalUint16Array => return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32ShiftRightLogical_ConstOrV_Word32_u32_ConstOrV_Word32_u32_5acbf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32ReverseBytes_ConstOrV_Word32_u32_fcad1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(value))), ConstOrV_Word32_u32::new(16)).base,
            kExternalInt32Array | kExternalUint32Array => return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32ReverseBytes_ConstOrV_Word32_u32_fcad1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(value)).base,
            kExternalFloat32Array => {
                let bytes = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_BitcastFloat32ToWord32_ConstOrV_Float32_f32_d9448(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(value));
                let reversed = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32ReverseBytes_ConstOrV_Word32_u32_fcad1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bytes));
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_BitcastWord32ToFloat32_ConstOrV_Word32_u32_b0276(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(reversed)).base;
            }
            kExternalFloat64Array => {
                let bytes = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_BitcastFloat64ToWord64_ConstOrV_Float64_f64_54c3a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(value));
                let reversed = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word64ReverseBytes_ConstOrV_Word64_usize_98a04(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(bytes));
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_BitcastWord64ToFloat64_ConstOrV_Word64_usize_b301a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(reversed)).base;
            }
            kExternalBigInt64Array | kExternalBigUint64Array => return AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word64ReverseBytes_ConstOrV_Word64_usize_98a04(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(value)).base,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoadDataViewElement_V_Object_V_Word64_V_Word64_V_Word32_ExternalArr_f4841(
        this: *mut Self,
        object: V<Object>,
        storage: V<WordWithBits<64>>,
        index: V<WordWithBits<64>>,
        is_little_endian: V<WordWithBits<32>>,
        element_type: ExternalArrayType,
    ) -> OpIndex {
        let machine_type = AccessBuilder::ForTypedArrayElement(element_type, true).machine_type;
        let memory_rep = MemoryRepresentation::FromMachineType(machine_type);
        let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_b2e17(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, storage.base, OptionalOpIndex::new_OpIndex(index.base), LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::MaybeUnaligned(memory_rep)), memory_rep, 0, 0);
        let result = VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::NewLoopInvariantVariable(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base,
            RegisterRepresentationForArrayType(element_type).base,
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_f57e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_8ab5f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_32d56(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(is_little_endian, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::turboshaft_SetVariable_Variable_OpIndex_47c37(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base, result, value);
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_87cb2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::turboshaft_SetVariable_Variable_OpIndex_47c37(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base, result, Self::turboshaft_BuildReverseBytes_ExternalArrayType_OpIndex_e6942(this, element_type, value));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_9cf1d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        // We need to keep the {object} (either the JSArrayBuffer or the JSDataView)
        // alive so that the GC will not release the JSArrayBuffer (if there's any)
        // as long as we are still operating on it.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Retain_V_Object_a5cda(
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
        VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::GetVariable(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base,
            result,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStoreDataViewElement_V_Object_V_Word64_V_Word64_OpIndex_V_Word32_Ext_505e9(
        this: *mut Self,
        object: V<Object>,
        storage: V<WordWithBits<64>>,
        index: V<WordWithBits<64>>,
        value: OpIndex,
        is_little_endian: V<WordWithBits<32>>,
        element_type: ExternalArrayType,
    ) -> OpIndex {
        let machine_type = AccessBuilder::ForTypedArrayElement(element_type, true).machine_type;
        let value_to_store =
            VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::NewLoopInvariantVariable(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base,
                RegisterRepresentationForArrayType(element_type).base,
            );
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_f57e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_8ab5f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_32d56(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(is_little_endian, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::turboshaft_SetVariable_Variable_OpIndex_47c37(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base, value_to_store, value);
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_87cb2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::turboshaft_SetVariable_Variable_OpIndex_47c37(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base, value_to_store, Self::turboshaft_BuildReverseBytes_ExternalArrayType_OpIndex_e6942(this, element_type, value));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_9cf1d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let memory_rep = MemoryRepresentation::FromMachineType(machine_type);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_a8e5c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, storage.base, OptionalOpIndex::new_OpIndex(index.base), VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::GetVariable(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base, value_to_store), LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::MaybeUnaligned(memory_rep)), memory_rep, kNoWriteBarrier, 0, 0, false, kTrustedPointerNullTag);
        // We need to keep the {object} (either the JSArrayBuffer or the JSDataView)
        // alive so that the GC will not release the JSArrayBuffer (if there's any)
        // as long as we are still operating on it.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Retain_V_Object_a5cda(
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
        OpIndex::new()
    }
}

impl DataViewLoweringReducer<VariableReducer<EmitProjectionReducer_a479>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_e5675(this: *mut Self) {
        VariableReducer::<EmitProjectionReducer_a479>::turboshaft_ctor_97a4d(
            this as *mut VariableReducer<EmitProjectionReducer_a479>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_6e4f4(this: *mut Self) {
        VariableReducer::<EmitProjectionReducer_a479>::turboshaft_dtor_0502f(
            this as *mut VariableReducer<EmitProjectionReducer_a479>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_BuildReverseBytes_ExternalArrayType_OpIndex_d2253(
        this: *mut Self,
        type_: ExternalArrayType,
        value: OpIndex,
    ) -> OpIndex {
        match type_ {
            kExternalInt8Array | kExternalUint8Array | kExternalUint8ClampedArray => return value,
            kExternalInt16Array => return AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_Word32ShiftRightArithmetic_ConstOrV_Word32_u32_ConstOrV_Word32_u32_5ff0f(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_Word32ReverseBytes_ConstOrV_Word32_u32_8db15(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(value))), ConstOrV_Word32_u32::new(16)).base,
            kExternalFloat16Array | kExternalUint16Array => return AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_Word32ShiftRightLogical_ConstOrV_Word32_u32_ConstOrV_Word32_u32_72565(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_Word32ReverseBytes_ConstOrV_Word32_u32_8db15(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(value))), ConstOrV_Word32_u32::new(16)).base,
            kExternalInt32Array | kExternalUint32Array => return AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_Word32ReverseBytes_ConstOrV_Word32_u32_8db15(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(value)).base,
            kExternalFloat32Array => {
                let bytes = AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_BitcastFloat32ToWord32_ConstOrV_Float32_f32_b8739(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(value));
                let reversed = AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_Word32ReverseBytes_ConstOrV_Word32_u32_8db15(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bytes));
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_BitcastWord32ToFloat32_ConstOrV_Word32_u32_1baf5(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(reversed)).base;
            }
            kExternalFloat64Array => {
                let bytes = AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_BitcastFloat64ToWord64_ConstOrV_Float64_f64_65d7b(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(value));
                let reversed = AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_Word64ReverseBytes_ConstOrV_Word64_usize_6e8bc(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(bytes));
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_BitcastWord64ToFloat64_ConstOrV_Word64_usize_e1093(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(reversed)).base;
            }
            kExternalBigInt64Array | kExternalBigUint64Array => return AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_Word64ReverseBytes_ConstOrV_Word64_usize_6e8bc(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(value)).base,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoadDataViewElement_V_Object_V_Word64_V_Word64_V_Word32_ExternalArr_249a5(
        this: *mut Self,
        object: V<Object>,
        storage: V<WordWithBits<64>>,
        index: V<WordWithBits<64>>,
        is_little_endian: V<WordWithBits<32>>,
        element_type: ExternalArrayType,
    ) -> OpIndex {
        let machine_type = AccessBuilder::ForTypedArrayElement(element_type, true).machine_type;
        let memory_rep = MemoryRepresentation::FromMachineType(machine_type);
        let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_bb120(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, storage.base, OptionalOpIndex::new_OpIndex(index.base), LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::MaybeUnaligned(memory_rep)), memory_rep, 0, 0);
        let result = VariableReducer::<EmitProjectionReducer_a479>::NewLoopInvariantVariable(
            &raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base,
            RegisterRepresentationForArrayType(element_type).base,
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_3461>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_89e4d(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_3eeee(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, ConditionWithHint::new(is_little_endian, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<EmitProjectionReducer_a479>::turboshaft_SetVariable_Variable_OpIndex_b5c85(
                        &raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base,
                        result,
                        value,
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_13f28(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<EmitProjectionReducer_a479>::turboshaft_SetVariable_Variable_OpIndex_b5c85(
                        &raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base,
                        result,
                        Self::turboshaft_BuildReverseBytes_ExternalArrayType_OpIndex_d2253(this, element_type, value),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_5eb68(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        // We need to keep the {object} (either the JSArrayBuffer or the JSDataView)
        // alive so that the GC will not release the JSArrayBuffer (if there's any)
        // as long as we are still operating on it.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_Retain_V_Object_a75c1(
            &raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
            object,
        );
        VariableReducer::<EmitProjectionReducer_a479>::GetVariable(
            &raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base,
            result,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStoreDataViewElement_V_Object_V_Word64_V_Word64_OpIndex_V_Word32_Ext_dbeb3(
        this: *mut Self,
        object: V<Object>,
        storage: V<WordWithBits<64>>,
        index: V<WordWithBits<64>>,
        value: OpIndex,
        is_little_endian: V<WordWithBits<32>>,
        element_type: ExternalArrayType,
    ) -> OpIndex {
        let machine_type = AccessBuilder::ForTypedArrayElement(element_type, true).machine_type;
        let value_to_store = VariableReducer::<EmitProjectionReducer_a479>::NewLoopInvariantVariable(
            &raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base,
            RegisterRepresentationForArrayType(element_type).base,
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_3461>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_89e4d(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_3eeee(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, ConditionWithHint::new(is_little_endian, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<EmitProjectionReducer_a479>::turboshaft_SetVariable_Variable_OpIndex_b5c85(
                        &raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base,
                        value_to_store,
                        value,
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_13f28(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<EmitProjectionReducer_a479>::turboshaft_SetVariable_Variable_OpIndex_b5c85(
                        &raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base,
                        value_to_store,
                        Self::turboshaft_BuildReverseBytes_ExternalArrayType_OpIndex_d2253(this, element_type, value),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_5eb68(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let memory_rep = MemoryRepresentation::FromMachineType(machine_type);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_61d2e(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, storage.base, OptionalOpIndex::new_OpIndex(index.base), VariableReducer::<EmitProjectionReducer_a479>::GetVariable(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base, value_to_store), LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::MaybeUnaligned(memory_rep)), memory_rep, kNoWriteBarrier, 0, 0, false, kTrustedPointerNullTag);
        // We need to keep the {object} (either the JSArrayBuffer or the JSDataView)
        // alive so that the GC will not release the JSArrayBuffer (if there's any)
        // as long as we are still operating on it.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_Retain_V_Object_a75c1(
            &raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
            object,
        );
        OpIndex::new()
    }
}

impl<Next: Copy> DataViewLoweringReducer<Next> {
    #[inline]
    pub unsafe fn Asm<T: Copy>(this: *mut Self) -> *mut T { (this as *mut u8).sub(32) as *mut T }
}
