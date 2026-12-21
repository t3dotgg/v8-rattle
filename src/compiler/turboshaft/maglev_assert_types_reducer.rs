// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/maglev-assert-types-reducer.h

use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerMaglevAssertTypesReducer, AssemblerOpInterfaceMaglevAssertTypesReducer,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::CheckMaglevTypeArguments;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::index::{None_, V};
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::wasm_js_lowering_reducer::WasmJSLoweringReducer;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssertTypesReducer {
    pub base:
        DeadCodeEliminationReducer<StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>>,
}

rt::derives!(MaglevAssertTypesReducer, base: DeadCodeEliminationReducer<StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>>);

impl MaglevAssertTypesReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        DeadCodeEliminationReducer::<StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        DeadCodeEliminationReducer::<StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>>::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerMaglevAssertTypesReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn reduce_check_maglev_type(&self, input: V<Object>, expected_type: NodeType) -> V<None_> {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMaglevAssertTypesReducer).call_builtin(Ptr::to(
            &mut CheckMaglevTypeArguments {
                object: input,
                type_: rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMaglevAssertTypesReducer)
                    .smi_constant(Smi::from_enum_node_type(expected_type)),
            },
        ));
        V::invalid()
    }
}
