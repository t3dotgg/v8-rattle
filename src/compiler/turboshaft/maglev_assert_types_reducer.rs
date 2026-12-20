// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/maglev-assert-types-reducer.h

use crate::src::base::template_meta_programming::list::List1WasmJSLoweringReducer;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerMaglevAssertTypesReducer, AssemblerOpInterfaceMaglevAssertTypesReducer,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{BuiltinCheckMaglevType, CheckMaglevTypeArguments};
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::index::{None_, V};
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::wasm_js_lowering_reducer::WasmJSLoweringReducer;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssertTypesReducer {
    pub base:
        DeadCodeEliminationReducer<StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>>,
}

impl MaglevAssertTypesReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeadCodeEliminationReducer::construct::<AssemblerMaglevAssertTypesReducer, AssemblerMaglevAssertTypesReducer>(
            this as *mut DeadCodeEliminationReducer<
                StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DeadCodeEliminationReducer::destroy(
            this as *mut DeadCodeEliminationReducer<
                StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerMaglevAssertTypesReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerMaglevAssertTypesReducer
    }

    #[inline]
    pub unsafe fn reduce_check_maglev_type(this: *mut Self, input: V<Object>, expected_type: NodeType) -> V<None_> {
        AssemblerOpInterfaceMaglevAssertTypesReducer::call_builtin::<
            BuiltinCheckMaglevType,
            *const CheckMaglevTypeArguments,
            Object,
            _,
            { BuiltinCheckMaglevType::FUNCTION },
            { BuiltinCheckMaglevType::CAN_TRIGGER_LAZY_DEOPT },
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &CheckMaglevTypeArguments {
                object: input,
                type_: AssemblerOpInterfaceMaglevAssertTypesReducer::smi_constant_4::<
                    StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>,
                    AssemblerMaglevAssertTypesReducer,
                    List1WasmJSLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Smi::from_enum_node_type(expected_type),
                ),
            },
        );
        V::invalid()
    }
}

rt::forward!(MaglevAssertTypesReducer as Construct<(), (), (), (), (), (), (), (), (), ()>: construct(this: *mut Self) = Self::construct);
rt::forward!(MaglevAssertTypesReducer as Destroy: destroy(this: *mut Self) = Self::destroy);
