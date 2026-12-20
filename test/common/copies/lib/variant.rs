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

use crate::lib::__fwd::variant::variant_npos;
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::variant::{
    __access___base, __access___variant, __alt_0_WasmValue, __throw_bad_variant_access, __union, __union_0_2,
};
use crate::src::copies::lib::__utility::in_place::{
    in_place_index_0, in_place_index_1, in_place_index_t_0, in_place_index_t_1,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::wasm::fuzzer_common::PrintValue_PrintSymbol;

impl __union {
    #[inline]
    pub unsafe fn __get_alt_cb00(
        __v: *mut __union_0_0_WasmValue_PrintSymbol,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_WasmValue {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt___union_0_1_PrintSymbol_ref(
        __v: *mut __union_0_1_PrintSymbol,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_PrintSymbol {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_9b8c(
        __v: *mut __union_0_0_WasmValue_PrintSymbol,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_PrintSymbol {
        Self::__get_alt___union_0_1_PrintSymbol_ref((*__v).__tail(), in_place_index_0)
    }
}

impl __access___base {
    #[inline]
    pub unsafe fn __get_alt_0_0449(__v: *mut __impl_WasmValue_PrintSymbol) -> *mut __alt_0_WasmValue {
        __union::__get_alt_cb00(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1_0570(__v: *mut __impl_WasmValue_PrintSymbol) -> *mut __alt_1_PrintSymbol {
        __union::__get_alt_9b8c(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }
}

impl __access___variant {
    #[inline]
    pub unsafe fn __get_alt_0_08fe(__v: *mut variant_WasmValue_PrintSymbol) -> *mut __alt_0_WasmValue {
        __access___base::__get_alt_0_0449(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_9365(__v: *mut variant_WasmValue_PrintSymbol) -> *mut __alt_1_PrintSymbol {
        __access___base::__get_alt_1_0570(&raw mut (*__v).__impl_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_PrintSymbol {
    pub __value: PrintValue_PrintSymbol,
}

impl __alt_0_WasmValue {
    #[inline]
    pub unsafe fn new_WasmValue_ref(p1: in_place_t, __args: *const WasmValue) -> Self { Self { __value: *__args } }
}

impl __alt_1_PrintSymbol {
    #[inline]
    pub unsafe fn new_PrintSymbol(p1: in_place_t, __args: PrintValue_PrintSymbol) -> Self { Self { __value: __args } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_WasmValue_PrintSymbol {
    pub __head: __alt_0_WasmValue,
}

impl __union_0_0_WasmValue_PrintSymbol {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_1_PrintSymbol { &raw const *self as *mut __union_0_1_PrintSymbol }
}

impl __union_0_0_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn new_1_PrintSymbol(p1: in_place_index_t_1, __args: PrintValue_PrintSymbol) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_WasmValue) };
        *this.__tail() = __union_0_1_PrintSymbol::new_PrintSymbol(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_WasmValue_ref(p1: in_place_index_t_0, __args: *const WasmValue) -> Self {
        Self { __head: __alt_0_WasmValue::new_WasmValue_ref(in_place, __args) }
    }

    #[inline]
    pub unsafe fn new_WasmValue(p1: in_place_index_t_0, __args: *mut WasmValue) -> Self {
        Self { __head: __alt_0_WasmValue::new_WasmValue(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_PrintSymbol {
    pub __head: __alt_1_PrintSymbol,
}

impl __union_0_1_PrintSymbol {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2 { &raw const *self as *mut __union_0_2 }
}

impl __union_0_1_PrintSymbol {
    #[inline]
    pub unsafe fn new_PrintSymbol(p1: in_place_index_t_0, __args: PrintValue_PrintSymbol) -> Self {
        Self { __head: __alt_1_PrintSymbol::new_PrintSymbol(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_WasmValue_PrintSymbol {
    pub __data: __union_0_0_WasmValue_PrintSymbol,
    pub __index: u8,
}

impl __base_0_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn new_0_WasmValue_ref(p1: in_place_index_t_0, __args: *const WasmValue) -> Self {
        Self { __data: __union_0_0_WasmValue_PrintSymbol::new_WasmValue_ref(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_0_WasmValue(p1: in_place_index_t_0, __args: *mut WasmValue) -> Self {
        Self { __data: __union_0_0_WasmValue_PrintSymbol::new_WasmValue(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_PrintSymbol(p1: in_place_index_t_1, __args: PrintValue_PrintSymbol) -> Self {
        Self { __data: __union_0_0_WasmValue_PrintSymbol::new_1_PrintSymbol(in_place_index_1, __args), __index: 1 }
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor___traits_WasmValue_PrintSymbol_0 {
    pub base: __base_0_WasmValue_PrintSymbol,
}

impl __dtor___traits_WasmValue_PrintSymbol_0 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_6bd90(
        p1: in_place_index_t_0,
        p2: *const WasmValue,
    ) -> Self {
        Self { base: __base_0_WasmValue_PrintSymbol::new_0_WasmValue_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_0cdce(
        p1: in_place_index_t_0,
        p2: *mut WasmValue,
    ) -> Self {
        Self { base: __base_0_WasmValue_PrintSymbol::new_0_WasmValue(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: PrintValue_PrintSymbol) -> Self {
        Self { base: __base_0_WasmValue_PrintSymbol::new_1_PrintSymbol(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor___traits_WasmValue_PrintSymbol {
    pub base: __dtor___traits_WasmValue_PrintSymbol_0,
}

impl __ctor___traits_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_751cb(
        p1: in_place_index_t_0,
        p2: *const WasmValue,
    ) -> Self {
        Self {
            base: __dtor___traits_WasmValue_PrintSymbol_0::__variant_detail_new_in_place_index_t_0_WasmValue_ref_6bd90(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_01454(
        p1: in_place_index_t_0,
        p2: *mut WasmValue,
    ) -> Self {
        Self {
            base: __dtor___traits_WasmValue_PrintSymbol_0::__variant_detail_new_in_place_index_t_0_WasmValue_ref_0cdce(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: PrintValue_PrintSymbol) -> Self {
        Self { base: __dtor___traits_WasmValue_PrintSymbol_0::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor___traits_WasmValue_PrintSymbol_0 {
    pub base: __ctor___traits_WasmValue_PrintSymbol,
}

impl __move_constructor___traits_WasmValue_PrintSymbol_0 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_088a2(
        p1: in_place_index_t_0,
        p2: *const WasmValue,
    ) -> Self {
        Self {
            base: __ctor___traits_WasmValue_PrintSymbol::__variant_detail_new_in_place_index_t_0_WasmValue_ref_751cb(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_b804f(
        p1: in_place_index_t_0,
        p2: *mut WasmValue,
    ) -> Self {
        Self {
            base: __ctor___traits_WasmValue_PrintSymbol::__variant_detail_new_in_place_index_t_0_WasmValue_ref_01454(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: PrintValue_PrintSymbol) -> Self {
        Self { base: __ctor___traits_WasmValue_PrintSymbol::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor___traits_WasmValue_PrintSymbol_0 {
    pub base: __move_constructor___traits_WasmValue_PrintSymbol_0,
}

impl __copy_constructor___traits_WasmValue_PrintSymbol_0 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_e0bac(
        p1: in_place_index_t_0,
        p2: *const WasmValue,
    ) -> Self {
        Self { base: __move_constructor___traits_WasmValue_PrintSymbol_0::__variant_detail_new_in_place_index_t_0_WasmValue_ref_088a2(p1, p2) }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_23b18(
        p1: in_place_index_t_0,
        p2: *mut WasmValue,
    ) -> Self {
        Self { base: __move_constructor___traits_WasmValue_PrintSymbol_0::__variant_detail_new_in_place_index_t_0_WasmValue_ref_b804f(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: PrintValue_PrintSymbol) -> Self {
        Self { base: __move_constructor___traits_WasmValue_PrintSymbol_0::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment___traits_WasmValue_PrintSymbol {
    pub base: __copy_constructor___traits_WasmValue_PrintSymbol_0,
}

impl __assignment___traits_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_7c711(
        p1: in_place_index_t_0,
        p2: *const WasmValue,
    ) -> Self {
        Self { base: __copy_constructor___traits_WasmValue_PrintSymbol_0::__variant_detail_new_in_place_index_t_0_WasmValue_ref_e0bac(p1, p2) }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_be47e(
        p1: in_place_index_t_0,
        p2: *mut WasmValue,
    ) -> Self {
        Self { base: __copy_constructor___traits_WasmValue_PrintSymbol_0::__variant_detail_new_in_place_index_t_0_WasmValue_ref_23b18(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: PrintValue_PrintSymbol) -> Self {
        Self { base: __copy_constructor___traits_WasmValue_PrintSymbol_0::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment___traits_WasmValue_PrintSymbol_0 {
    pub base: __assignment___traits_WasmValue_PrintSymbol,
}

impl __move_assignment___traits_WasmValue_PrintSymbol_0 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_dbeb4(
        p1: in_place_index_t_0,
        p2: *const WasmValue,
    ) -> Self {
        Self {
            base:
                __assignment___traits_WasmValue_PrintSymbol::__variant_detail_new_in_place_index_t_0_WasmValue_ref_7c711(
                    p1, p2,
                ),
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_f4787(
        p1: in_place_index_t_0,
        p2: *mut WasmValue,
    ) -> Self {
        Self {
            base:
                __assignment___traits_WasmValue_PrintSymbol::__variant_detail_new_in_place_index_t_0_WasmValue_ref_be47e(
                    p1, p2,
                ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: PrintValue_PrintSymbol) -> Self {
        Self { base: __assignment___traits_WasmValue_PrintSymbol::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment___traits_WasmValue_PrintSymbol_0 {
    pub base: __move_assignment___traits_WasmValue_PrintSymbol_0,
}

impl __copy_assignment___traits_WasmValue_PrintSymbol_0 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_35f62(
        p1: in_place_index_t_0,
        p2: *const WasmValue,
    ) -> Self {
        Self { base: __move_assignment___traits_WasmValue_PrintSymbol_0::__variant_detail_new_in_place_index_t_0_WasmValue_ref_dbeb4(p1, p2) }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_cd847(
        p1: in_place_index_t_0,
        p2: *mut WasmValue,
    ) -> Self {
        Self { base: __move_assignment___traits_WasmValue_PrintSymbol_0::__variant_detail_new_in_place_index_t_0_WasmValue_ref_f4787(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: PrintValue_PrintSymbol) -> Self {
        Self { base: __move_assignment___traits_WasmValue_PrintSymbol_0::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_WasmValue_PrintSymbol {
    pub base: __copy_assignment___traits_WasmValue_PrintSymbol_0,
}

impl __impl_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_fbcde(
        p1: in_place_index_t_0,
        p2: *const WasmValue,
    ) -> Self {
        Self { base: __copy_assignment___traits_WasmValue_PrintSymbol_0::__variant_detail_new_in_place_index_t_0_WasmValue_ref_35f62(p1, p2) }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_75184(
        p1: in_place_index_t_0,
        p2: *mut WasmValue,
    ) -> Self {
        Self { base: __copy_assignment___traits_WasmValue_PrintSymbol_0::__variant_detail_new_in_place_index_t_0_WasmValue_ref_cd847(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: PrintValue_PrintSymbol) -> Self {
        Self { base: __copy_assignment___traits_WasmValue_PrintSymbol_0::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_WasmValue_PrintSymbol {
    pub __impl_: __impl_WasmValue_PrintSymbol,
}

impl variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn new_PrintSymbol_0_0_3b9d(__arg: PrintValue_PrintSymbol) -> Self {
        Self { __impl_: __impl_WasmValue_PrintSymbol::new_in_place_index_t_1(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_WasmValue_ref_0_0b0a(__arg: *const WasmValue) -> Self {
        Self {
            __impl_: __impl_WasmValue_PrintSymbol::__variant_detail_new_in_place_index_t_0_WasmValue_ref_fbcde(
                in_place_index_0,
                __arg,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_WasmValue_0_0_0_WasmValue_0_0(__arg: *mut WasmValue) -> Self {
        Self {
            __impl_: __impl_WasmValue_PrintSymbol::__variant_detail_new_in_place_index_t_0_WasmValue_ref_75184(
                in_place_index_0,
                __arg,
            ),
        }
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_0_WasmValue_PrintSymbol::valueless_by_exception(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_0_WasmValue_PrintSymbol::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

#[inline]
pub unsafe fn __holds_alternative_0_WasmValue_PrintSymbol(__v: *const variant_WasmValue_PrintSymbol) -> bool {
    variant_WasmValue_PrintSymbol::index(__v) == 0
}

#[inline]
pub unsafe fn __holds_alternative_1_WasmValue_PrintSymbol(__v: *const variant_WasmValue_PrintSymbol) -> bool {
    variant_WasmValue_PrintSymbol::index(__v) == 1
}

#[inline]
pub unsafe fn __generic_get_0_43ff(__v: *mut variant_WasmValue_PrintSymbol) -> *mut WasmValue {
    if !__holds_alternative_0_WasmValue_PrintSymbol(__v) {
        if variant_WasmValue_PrintSymbol::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_08fe(__v)).__value
}

#[inline]
pub unsafe fn get_0_WasmValue_PrintSymbol(__v: *mut variant_WasmValue_PrintSymbol) -> *mut WasmValue {
    __generic_get_0_43ff(__v)
}

#[inline]
pub unsafe fn get_WasmValue_WasmValue_PrintSymbol(__v: *mut variant_WasmValue_PrintSymbol) -> *mut WasmValue {
    get_0_WasmValue_PrintSymbol(__v)
}

#[inline]
pub unsafe fn __generic_get_if_1_variant_WasmValue_PrintSymbol(
    __v: *mut variant_WasmValue_PrintSymbol,
) -> *mut PrintValue_PrintSymbol {
    if !__v.is_null() && __holds_alternative_1_WasmValue_PrintSymbol(__v) {
        &raw mut (*__access___variant::__get_alt_1_9365(__v)).__value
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
