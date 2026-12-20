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

use crate::lib::__utility::in_place::{in_place, in_place_index_t};
use crate::lib::variant::{
    __Cr___holds_alternative_T_1340_16157, __access___variant, __alt, __assignment___traits_WasmValue_PrintSymbol,
    __base_0_WasmValue_PrintSymbol, __copy_assignment___traits_WasmValue_PrintSymbol_0,
    __copy_constructor___traits_WasmValue_PrintSymbol_0, __ctor___traits_WasmValue_PrintSymbol,
    __dtor___traits_WasmValue_PrintSymbol_0, __impl_WasmValue_PrintSymbol,
    __move_assignment___traits_WasmValue_PrintSymbol_0, __move_constructor___traits_WasmValue_PrintSymbol_0,
    __union_0_0_WasmValue_PrintSymbol, variant_WasmValue_PrintSymbol,
};
use crate::src::copies::lib::__utility::in_place::in_place_index_0;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::wasm::fuzzer_common::PrintValue_PrintSymbol;

impl __union_0_0_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn new_WasmValue_ref(p1: in_place_index_t<0>, __args: *const WasmValue) -> Self {
        Self {
            __head: __alt::<0, WasmValue>::__variant_detail_new_in_place_t_T_684_abd05(in_place, __args),
            _of: std::marker::PhantomData,
        }
    }
}

impl __base_0_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn new_0_WasmValue_ref(p1: in_place_index_t<0>, __args: *const WasmValue) -> Self {
        Self {
            __data: __union_0_0_WasmValue_PrintSymbol::new_WasmValue_ref(in_place_index_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }
}

impl __dtor___traits_WasmValue_PrintSymbol_0 {
    #[inline]
    pub unsafe fn new_WasmValue_ref(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self { base: __base_0_WasmValue_PrintSymbol::new_0_WasmValue_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __ctor___traits_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn new_in_place_index_t_0_WasmValue_ref(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self { base: __dtor___traits_WasmValue_PrintSymbol_0::new_WasmValue_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __move_constructor___traits_WasmValue_PrintSymbol_0 {
    #[inline]
    pub unsafe fn new_WasmValue_ref(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self {
            base: __ctor___traits_WasmValue_PrintSymbol::new_in_place_index_t_0_WasmValue_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __copy_constructor___traits_WasmValue_PrintSymbol_0 {
    #[inline]
    pub unsafe fn new_WasmValue_ref(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self {
            base: __move_constructor___traits_WasmValue_PrintSymbol_0::new_WasmValue_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __assignment___traits_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn new_WasmValue_ref(p1: in_place_index_t<0>, p2: *const WasmValue) -> Self {
        Self {
            base: __copy_constructor___traits_WasmValue_PrintSymbol_0::new_WasmValue_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __move_assignment___traits_WasmValue_PrintSymbol_0 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_dbeb4(
        p1: in_place_index_t<0>,
        p2: *const WasmValue,
    ) -> Self {
        Self {
            base: __assignment___traits_WasmValue_PrintSymbol::new_WasmValue_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __copy_assignment___traits_WasmValue_PrintSymbol_0 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_35f62(
        p1: in_place_index_t<0>,
        p2: *const WasmValue,
    ) -> Self {
        Self { base: __move_assignment___traits_WasmValue_PrintSymbol_0::__variant_detail_new_in_place_index_t_0_WasmValue_ref_dbeb4(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __impl_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_fbcde(
        p1: in_place_index_t<0>,
        p2: *const WasmValue,
    ) -> Self {
        Self { base: __copy_assignment___traits_WasmValue_PrintSymbol_0::__variant_detail_new_in_place_index_t_0_WasmValue_ref_35f62(p1, p2), _of: std::marker::PhantomData }
    }
}

impl variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn new_WasmValue_ref_0_0b0a(__arg: *const WasmValue) -> Self {
        Self {
            __impl_: __impl_WasmValue_PrintSymbol::__variant_detail_new_in_place_index_t_0_WasmValue_ref_fbcde(
                in_place_index_0,
                __arg,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

#[inline]
pub unsafe fn __generic_get_if_1_variant_WasmValue_PrintSymbol(
    __v: *mut variant_WasmValue_PrintSymbol,
) -> *mut PrintValue_PrintSymbol {
    if !__v.is_null()
        && __Cr___holds_alternative_T_1340_16157::<
            WasmValue,
            PrintValue_PrintSymbol,
            __union_0_0_WasmValue_PrintSymbol,
            1,
        >(__v)
    {
        &raw mut (*__access___variant::__access___get_alt_T_495_c5d53::<WasmValue, PrintValue_PrintSymbol>(__v)).__value
    } else {
        std::ptr::null_mut::<PrintValue_PrintSymbol>()
    }
}

#[inline]
pub unsafe fn get_if_1_WasmValue_PrintSymbol(__v: *mut variant_WasmValue_PrintSymbol) -> *mut PrintValue_PrintSymbol {
    __generic_get_if_1_variant_WasmValue_PrintSymbol(__v)
}

#[inline]
pub unsafe fn get_if_PrintSymbol_0956(__v: *mut variant_WasmValue_PrintSymbol) -> *mut PrintValue_PrintSymbol {
    get_if_1_WasmValue_PrintSymbol(__v)
}
