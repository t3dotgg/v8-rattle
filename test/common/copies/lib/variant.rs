// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/variant

use crate::lib::utility::{IN_PLACE, in_place_index_t};
use crate::lib::variant::{
    AssignmentWasmValuePrintSymbol, BaseWasmValuePrintSymbol, CopyAssignmentPrintSymbol, CopyConstructorPrintSymbol,
    CtorWasmValuePrintSymbol, DtorPrintSymbol, ImplWasmValuePrintSymbol, MoveAssignmentWasmValuePrintSymbol,
    MoveConstructorPrintSymbol, UnionWasmValuePrintSymbol, VariantPrintSymbol, __alt,
};
use crate::src::copies::lib::utility::IN_PLACE_INDEX_0;
use crate::src::wasm::wasm_value::WasmValue;

impl UnionWasmValuePrintSymbol {
    #[inline]
    pub unsafe fn new_0(p1: in_place_index_t<0>, __args: *const WasmValue) -> Self {
        Self { __head: __alt::<0, WasmValue>::new_3(IN_PLACE, __args), _of: std::marker::PhantomData }
    }
}

impl BaseWasmValuePrintSymbol {
    #[inline]
    pub unsafe fn from_in_place_index_t_wasm_value(p1: in_place_index_t<0>, __args: *const WasmValue) -> Self {
        Self {
            __data: UnionWasmValuePrintSymbol::new_0(IN_PLACE_INDEX_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }
}

impl DtorPrintSymbol {
    #[inline]
    pub unsafe fn new_wasm_value(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self { base: BaseWasmValuePrintSymbol::from_in_place_index_t_wasm_value(p1, p2), _of: std::marker::PhantomData }
    }
}

impl CtorWasmValuePrintSymbol {
    #[inline]
    pub unsafe fn new_in_place_index_t_wasm_value(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self { base: DtorPrintSymbol::new_wasm_value(p1, p2), _of: std::marker::PhantomData }
    }
}

impl MoveConstructorPrintSymbol {
    #[inline]
    pub unsafe fn new_wasm_value(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self { base: CtorWasmValuePrintSymbol::new_in_place_index_t_wasm_value(p1, p2), _of: std::marker::PhantomData }
    }
}

impl CopyConstructorPrintSymbol {
    #[inline]
    pub unsafe fn new_wasm_value(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self { base: MoveConstructorPrintSymbol::new_wasm_value(p1, p2), _of: std::marker::PhantomData }
    }
}

impl AssignmentWasmValuePrintSymbol {
    #[inline]
    pub unsafe fn with_wasm_value(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self { base: CopyConstructorPrintSymbol::new_wasm_value(p1, p2), _of: std::marker::PhantomData }
    }
}

impl MoveAssignmentWasmValuePrintSymbol {
    #[inline]
    pub unsafe fn new_wasm_value(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self { base: AssignmentWasmValuePrintSymbol::with_wasm_value(p1, p2), _of: std::marker::PhantomData }
    }
}

impl CopyAssignmentPrintSymbol {
    #[inline]
    pub unsafe fn new_wasm_value(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self { base: MoveAssignmentWasmValuePrintSymbol::new_wasm_value(p1, p2), _of: std::marker::PhantomData }
    }
}

impl ImplWasmValuePrintSymbol {
    #[inline]
    pub unsafe fn with_print_symbol(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self { base: CopyAssignmentPrintSymbol::new_wasm_value(p1, p2), _of: std::marker::PhantomData }
    }
}

impl VariantPrintSymbol {
    #[inline]
    pub unsafe fn from_wasm_value(__arg: *const WasmValue) -> Self {
        Self {
            __impl: ImplWasmValuePrintSymbol::with_print_symbol(IN_PLACE_INDEX_0, __arg),
            _of: std::marker::PhantomData,
        }
    }
}
