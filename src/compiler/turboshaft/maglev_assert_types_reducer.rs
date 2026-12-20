// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/maglev-assert-types-reducer.h

use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerMaglevAssertTypesReducer, AssemblerOpInterface, Construct, Destroy,
    GraphEmitterMaglevAssertTypesReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::CheckMaglevTypeArguments;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducerEmitProjectionReducer;
use crate::src::compiler::turboshaft::index::{None_, V};
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssertTypesReducer {
    pub base: DeadCodeEliminationReducerEmitProjectionReducer,
}

impl MaglevAssertTypesReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeadCodeEliminationReducerEmitProjectionReducer::construct::<
            AssemblerMaglevAssertTypesReducer,
            AssemblerMaglevAssertTypesReducer,
        >(this as *mut DeadCodeEliminationReducerEmitProjectionReducer);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DeadCodeEliminationReducerEmitProjectionReducer::destroy(
            this as *mut DeadCodeEliminationReducerEmitProjectionReducer,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerMaglevAssertTypesReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerMaglevAssertTypesReducer
    }

    #[inline]
    pub unsafe fn reduce_check_maglev_type(this: *mut Self, input: V<Object>, expected_type: NodeType) -> V<None_> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::call_builtin_check_maglev_type(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
            &CheckMaglevTypeArguments {
                object: input,
                type_: AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::smi_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                    Smi::from_enum_node_type(expected_type),
                ),
            },
        );
        V::invalid()
    }
}

impl Construct<(), (), (), (), (), ()> for MaglevAssertTypesReducer {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { MaglevAssertTypesReducer::construct(this) }
}

impl Destroy for MaglevAssertTypesReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MaglevAssertTypesReducer::destroy(this) }
}
