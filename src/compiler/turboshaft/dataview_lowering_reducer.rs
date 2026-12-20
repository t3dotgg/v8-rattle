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
    AssemblerOpInterface_14cc, AssemblerOpInterface_14cc_ControlFlowHelper_IfState, AssemblerOpInterface_3260,
    AssemblerOpInterface_3260_ControlFlowHelper_IfState, Assembler_9a5c, Assembler_GraphVisitor_bef9,
    ConditionWithHint,
};
use crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer_e5ed;
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Float32_f32, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, OptionalOpIndex,
    V_Object, V_Word32, V_Word64,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer_d739;
use crate::src::compiler::turboshaft::operations::{LoadOp_Kind, RegisterRepresentationForArrayType};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::variable_reducer::{VariableReducer_2ee4, VariableReducer_7ccb};
use crate::src::compiler::write_barrier_kind::kNoWriteBarrier;
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataViewLoweringReducer_4fec {
    pub base: FastApiCallLoweringReducer_e5ed,
}

impl DataViewLoweringReducer_4fec {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FastApiCallLoweringReducer_e5ed::ctor(this as *mut FastApiCallLoweringReducer_e5ed);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        FastApiCallLoweringReducer_e5ed::dtor(this as *mut FastApiCallLoweringReducer_e5ed);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataViewLoweringReducer_ed97 {
    pub base: MachineLoweringReducer_d739,
}

impl DataViewLoweringReducer_ed97 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { MachineLoweringReducer_d739::ctor(this as *mut MachineLoweringReducer_d739); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MachineLoweringReducer_d739::dtor(this as *mut MachineLoweringReducer_d739); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataViewLoweringReducer_3bfc {
    pub base: VariableReducer_2ee4,
}

impl DataViewLoweringReducer_3bfc {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { VariableReducer_2ee4::ctor(this as *mut VariableReducer_2ee4); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VariableReducer_2ee4::dtor(this as *mut VariableReducer_2ee4); }
}

impl DataViewLoweringReducer_ed97 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_bef9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_bef9
    }
}

impl DataViewLoweringReducer_3bfc {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_9a5c { (this as *mut u8).sub(32) as *mut Assembler_9a5c }
}

impl DataViewLoweringReducer_ed97 {
    #[inline]
    pub unsafe fn BuildReverseBytes(this: *mut Self, type_: ExternalArrayType, value: OpIndex) -> OpIndex {
        match type_ {
            kExternalInt8Array | kExternalUint8Array | kExternalUint8ClampedArray => return value,
            kExternalInt16Array => {
                return AssemblerOpInterface_3260::Word32ShiftRightArithmetic(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::Word32ReverseBytes(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_OpIndex(value),
                    )),
                    ConstOrV_Word32_u32::new(16),
                )
                .base;
            }
            kExternalFloat16Array | kExternalUint16Array => {
                return AssemblerOpInterface_3260::Word32ShiftRightLogical(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::Word32ReverseBytes(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_OpIndex(value),
                    )),
                    ConstOrV_Word32_u32::new(16),
                )
                .base;
            }
            kExternalInt32Array | kExternalUint32Array => {
                return AssemblerOpInterface_3260::Word32ReverseBytes(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(value),
                )
                .base;
            }
            kExternalFloat32Array => {
                let bytes = AssemblerOpInterface_3260::BitcastFloat32ToWord32(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Float32_f32::new_OpIndex(value),
                );
                let reversed = AssemblerOpInterface_3260::Word32ReverseBytes(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(bytes),
                );
                return AssemblerOpInterface_3260::BitcastWord32ToFloat32(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(reversed),
                )
                .base;
            }
            kExternalFloat64Array => {
                let bytes = AssemblerOpInterface_3260::BitcastFloat64ToWord64(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Float64_f64::new_OpIndex(value),
                );
                let reversed = AssemblerOpInterface_3260::Word64ReverseBytes(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_Word64(bytes),
                );
                return AssemblerOpInterface_3260::BitcastWord64ToFloat64(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_Word64(reversed),
                )
                .base;
            }
            kExternalBigInt64Array | kExternalBigUint64Array => {
                return AssemblerOpInterface_3260::Word64ReverseBytes(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_OpIndex(value),
                )
                .base;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl DataViewLoweringReducer_3bfc {
    #[inline]
    pub unsafe fn BuildReverseBytes(this: *mut Self, type_: ExternalArrayType, value: OpIndex) -> OpIndex {
        match type_ {
            kExternalInt8Array | kExternalUint8Array | kExternalUint8ClampedArray => return value,
            kExternalInt16Array => {
                return AssemblerOpInterface_14cc::Word32ShiftRightArithmetic(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_14cc::Word32ReverseBytes(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_OpIndex(value),
                    )),
                    ConstOrV_Word32_u32::new(16),
                )
                .base;
            }
            kExternalFloat16Array | kExternalUint16Array => {
                return AssemblerOpInterface_14cc::Word32ShiftRightLogical(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_14cc::Word32ReverseBytes(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_OpIndex(value),
                    )),
                    ConstOrV_Word32_u32::new(16),
                )
                .base;
            }
            kExternalInt32Array | kExternalUint32Array => {
                return AssemblerOpInterface_14cc::Word32ReverseBytes(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(value),
                )
                .base;
            }
            kExternalFloat32Array => {
                let bytes = AssemblerOpInterface_14cc::BitcastFloat32ToWord32(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                    ConstOrV_Float32_f32::new_OpIndex(value),
                );
                let reversed = AssemblerOpInterface_14cc::Word32ReverseBytes(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(bytes),
                );
                return AssemblerOpInterface_14cc::BitcastWord32ToFloat32(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(reversed),
                )
                .base;
            }
            kExternalFloat64Array => {
                let bytes = AssemblerOpInterface_14cc::BitcastFloat64ToWord64(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_OpIndex(value),
                );
                let reversed = AssemblerOpInterface_14cc::Word64ReverseBytes(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                    ConstOrV_Word64_usize::new_Word64(bytes),
                );
                return AssemblerOpInterface_14cc::BitcastWord64ToFloat64(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                    ConstOrV_Word64_usize::new_Word64(reversed),
                )
                .base;
            }
            kExternalBigInt64Array | kExternalBigUint64Array => {
                return AssemblerOpInterface_14cc::Word64ReverseBytes(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                    ConstOrV_Word64_usize::new_OpIndex(value),
                )
                .base;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl DataViewLoweringReducer_ed97 {
    #[inline]
    pub unsafe fn ReduceLoadDataViewElement(
        this: *mut Self,
        object: V_Object,
        storage: V_Word64,
        index: V_Word64,
        is_little_endian: V_Word32,
        element_type: ExternalArrayType,
    ) -> OpIndex {
        let machine_type = AccessBuilder::ForTypedArrayElement(element_type, true).machine_type;
        let memory_rep = MemoryRepresentation::FromMachineType(machine_type);
        let value = AssemblerOpInterface_3260::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_b2e17(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            storage.base,
            OptionalOpIndex::new_OpIndex(index.base),
            LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::MaybeUnaligned(memory_rep)),
            memory_rep,
            0,
            0,
        );
        let result = VariableReducer_7ccb::NewLoopInvariantVariable(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base,
            RegisterRepresentationForArrayType(element_type).base,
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
                        ConditionWithHint::new(is_little_endian, branch_hint::kNone),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer_7ccb::SetVariable(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base,
                        result,
                        value,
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
                    VariableReducer_7ccb::SetVariable(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base,
                        result,
                        Self::BuildReverseBytes(this, element_type, value),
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
        AssemblerOpInterface_3260::Retain(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
        VariableReducer_7ccb::GetVariable(&raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base, result)
    }
}

impl DataViewLoweringReducer_3bfc {
    #[inline]
    pub unsafe fn ReduceLoadDataViewElement(
        this: *mut Self,
        object: V_Object,
        storage: V_Word64,
        index: V_Word64,
        is_little_endian: V_Word32,
        element_type: ExternalArrayType,
    ) -> OpIndex {
        let machine_type = AccessBuilder::ForTypedArrayElement(element_type, true).machine_type;
        let memory_rep = MemoryRepresentation::FromMachineType(machine_type);
        let value = AssemblerOpInterface_14cc::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_bb120(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
            storage.base,
            OptionalOpIndex::new_OpIndex(index.base),
            LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::MaybeUnaligned(memory_rep)),
            memory_rep,
            0,
            0,
        );
        let result = VariableReducer_2ee4::NewLoopInvariantVariable(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base,
            RegisterRepresentationForArrayType(element_type).base,
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_14cc_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_14cc::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_14cc::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                        ConditionWithHint::new(is_little_endian, branch_hint::kNone),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer_2ee4::SetVariable(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base,
                        result,
                        value,
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_14cc::ControlFlowHelper_BindElse(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer_2ee4::SetVariable(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base,
                        result,
                        Self::BuildReverseBytes(this, element_type, value),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_14cc::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        AssemblerOpInterface_14cc::Retain(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
            object,
        );
        VariableReducer_2ee4::GetVariable(&raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base, result)
    }
}

impl DataViewLoweringReducer_ed97 {
    #[inline]
    pub unsafe fn ReduceStoreDataViewElement(
        this: *mut Self,
        object: V_Object,
        storage: V_Word64,
        index: V_Word64,
        value: OpIndex,
        is_little_endian: V_Word32,
        element_type: ExternalArrayType,
    ) -> OpIndex {
        let machine_type = AccessBuilder::ForTypedArrayElement(element_type, true).machine_type;
        let value_to_store = VariableReducer_7ccb::NewLoopInvariantVariable(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base,
            RegisterRepresentationForArrayType(element_type).base,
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
                        ConditionWithHint::new(is_little_endian, branch_hint::kNone),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer_7ccb::SetVariable(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base,
                        value_to_store,
                        value,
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
                    VariableReducer_7ccb::SetVariable(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base,
                        value_to_store,
                        Self::BuildReverseBytes(this, element_type, value),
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
        let memory_rep = MemoryRepresentation::FromMachineType(machine_type);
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
            storage.base,
            OptionalOpIndex::new_OpIndex(index.base),
            VariableReducer_7ccb::GetVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base,
                value_to_store,
            ),
            LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::MaybeUnaligned(memory_rep)),
            memory_rep,
            kNoWriteBarrier,
            0,
            0,
            false,
            kTrustedPointerNullTag,
        );
        AssemblerOpInterface_3260::Retain(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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

impl DataViewLoweringReducer_3bfc {
    #[inline]
    pub unsafe fn ReduceStoreDataViewElement(
        this: *mut Self,
        object: V_Object,
        storage: V_Word64,
        index: V_Word64,
        value: OpIndex,
        is_little_endian: V_Word32,
        element_type: ExternalArrayType,
    ) -> OpIndex {
        let machine_type = AccessBuilder::ForTypedArrayElement(element_type, true).machine_type;
        let value_to_store = VariableReducer_2ee4::NewLoopInvariantVariable(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base,
            RegisterRepresentationForArrayType(element_type).base,
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_14cc_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_14cc::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_14cc::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                        ConditionWithHint::new(is_little_endian, branch_hint::kNone),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer_2ee4::SetVariable(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base,
                        value_to_store,
                        value,
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_14cc::ControlFlowHelper_BindElse(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer_2ee4::SetVariable(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base,
                        value_to_store,
                        Self::BuildReverseBytes(this, element_type, value),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_14cc::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let memory_rep = MemoryRepresentation::FromMachineType(machine_type);
        AssemblerOpInterface_14cc::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_61d2e(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
            storage.base,
            OptionalOpIndex::new_OpIndex(index.base),
            VariableReducer_2ee4::GetVariable(
                &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base,
                value_to_store,
            ),
            LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::MaybeUnaligned(memory_rep)),
            memory_rep,
            kNoWriteBarrier,
            0,
            0,
            false,
            kTrustedPointerNullTag,
        );
        AssemblerOpInterface_14cc::Retain(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
            object,
        );
        OpIndex::new()
    }
}
