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
    AssignmentPrintSymbol, CtorPrintSymbol, ImplPrintSymbol, UnionWasmValuePrintSymbol, __alt, __base,
    __copy_assignment_2, __copy_constructor_2, __dtor_2, __holds_alternative, __move_assignment_2,
    __move_constructor_2, __traits_2, __variant, variant_2,
};
use crate::src::copies::lib::utility::IN_PLACE_INDEX_0;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::wasm::fuzzer_common::PrintSymbol;

impl UnionWasmValuePrintSymbol {
    #[inline]
    pub unsafe fn new_0(p1: in_place_index_t<0>, __args: *const WasmValue) -> Self {
        Self { __head: __alt::<0, WasmValue>::new_3(IN_PLACE, __args), _of: std::marker::PhantomData }
    }
}

impl __base<UnionWasmValuePrintSymbol> {
    #[inline]
    pub unsafe fn from_in_place_index_t_wasm_value(p1: in_place_index_t<0>, __args: *const WasmValue) -> Self {
        Self { __data: UnionWasmValuePrintSymbol::new_0(IN_PLACE_INDEX_0, __args), __index: 0 }
    }
}

impl __dtor_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol> {
    #[inline]
    pub unsafe fn new_wasm_value(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self {
            base: __base::<UnionWasmValuePrintSymbol>::from_in_place_index_t_wasm_value(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl CtorPrintSymbol {
    #[inline]
    pub unsafe fn new_in_place_index_t_wasm_value(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self {
            base: __dtor_2::<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>::new_wasm_value(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __move_constructor_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol> {
    #[inline]
    pub unsafe fn new_wasm_value(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self { base: CtorPrintSymbol::new_in_place_index_t_wasm_value(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __copy_constructor_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol> {
    #[inline]
    pub unsafe fn new_wasm_value(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self {
            base: __move_constructor_2::<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>::new_wasm_value(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl AssignmentPrintSymbol {
    #[inline]
    pub unsafe fn with_wasm_value(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self {
            base: __copy_constructor_2::<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>::new_wasm_value(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __move_assignment_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol> {
    #[inline]
    pub unsafe fn new_wasm_value(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self { base: AssignmentPrintSymbol::with_wasm_value(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __copy_assignment_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol> {
    #[inline]
    pub unsafe fn new_wasm_value(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self {
            base: __move_assignment_2::<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>::new_wasm_value(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl ImplPrintSymbol {
    #[inline]
    pub unsafe fn with_print_symbol(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self {
            base: __copy_assignment_2::<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>::new_wasm_value(
                p1, p2,
            ),
        }
    }
}

impl variant_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol> {
    #[inline]
    pub unsafe fn from_wasm_value(__arg: *const WasmValue) -> Self {
        Self { __impl: ImplPrintSymbol::with_print_symbol(IN_PLACE_INDEX_0, __arg), _of: std::marker::PhantomData }
    }
}

#[inline]
pub unsafe fn __generic_get_if(
    __v: *mut variant_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>,
) -> *mut PrintSymbol {
    if !__v.is_null()
        && __holds_alternative::<variant_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>, 1>(__v)
    {
        &raw mut (*__variant::__get_alt_variant_ref_1::<
            __traits_2<WasmValue, PrintSymbol>,
            UnionWasmValuePrintSymbol,
            PrintSymbol,
            (),
        >(__v))
        .__value
    } else {
        std::ptr::null_mut::<PrintSymbol>()
    }
}
