// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/maglev-assert-types-reducer.h

use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface_7df2, Assembler_GraphVisitor_46d9};
use crate::src::compiler::turboshaft::builtin_call_descriptors::builtin_CheckMaglevType_Arguments;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer_ca24;
use crate::src::compiler::turboshaft::index::{V_None_, V_Object};
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::smi::Smi;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssertTypesReducer_48ed {
    pub base: DeadCodeEliminationReducer_ca24,
}

impl MaglevAssertTypesReducer_48ed {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationReducer_ca24::ctor(this as *mut DeadCodeEliminationReducer_ca24);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DeadCodeEliminationReducer_ca24::dtor(this as *mut DeadCodeEliminationReducer_ca24);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_46d9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_46d9
    }

    #[inline]
    pub unsafe fn ReduceCheckMaglevType(this: *mut Self, input: V_Object, expected_type: NodeType) -> V_None_ {
        AssemblerOpInterface_7df2::CallBuiltin_CheckMaglevType(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_d752
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            &builtin_CheckMaglevType_Arguments {
                object: input,
                type_: AssemblerOpInterface_7df2::SmiConstant(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_d752
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    Smi::FromEnum_NodeType(expected_type),
                ),
            },
        );
        V_None_::Invalid()
    }
}
