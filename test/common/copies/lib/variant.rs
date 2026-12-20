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

use crate::lib::__functional::operations::{equal_to, not_equal_to};
use crate::lib::__fwd::variant::variant_npos;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::string::string;
use crate::lib::variant::{
    __access___base, __access___variant, __alt_0_WasmValue, __alt_0_i32, __base___dispatcher_0,
    __base___dispatcher_0_0, __base___dispatcher_1, __base___dispatcher_1_1, __convert_to_bool_equal_to,
    __throw_bad_variant_access, __union, __union_0_2, __union_1_2,
    __variant___value_visitor___convert_to_bool_equal_to, __visitation___base, __visitation___variant,
};
use crate::src::copies::lib::__utility::in_place::{
    in_place_index_0, in_place_index_1, in_place_index_t_0, in_place_index_t_1,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::copies::lib::__memory::construct_at::{__construct_at_5e3b, __construct_at_a22f};
use crate::test_::common::copies::lib::__type_traits::invoke::{
    __invoke_04ea, __invoke_0dbf, __invoke_0e16, __invoke_1666, __invoke_35f8, __invoke_3c38, __invoke_8514,
    __invoke_8ef2, __invoke_Lambda___alt_1_string_ref, __invoke_Lambda_i32_ref, __invoke_Lambda_string_ref,
};
use crate::test_::common::wasm::fuzzer_common::PrintValue_PrintSymbol;
use crate::test_::fuzzer::wasm::deopt::op_shl_Lambda;

// Light N-dimensional array of function pointers. Used in place of std::array to avoid
// adding a dependency.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_2_6a247 {
    pub __buf_: [Option<
        unsafe fn(
            *mut __variant___value_visitor___convert_to_bool_equal_to,
            *const __base_1_i32_string,
            *const __base_1_i32_string,
        ) -> bool,
    >; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_2_a8916 {
    pub __buf_: [Option<
        unsafe fn(
            *mut __variant___value_visitor___convert_to_bool_not_equal_to,
            *const __base_1_i32_string,
            *const __base_1_i32_string,
        ) -> bool,
    >; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_2_92062 {
    pub __buf_: [Option<unsafe fn(*mut __dtor___traits_i32_string_1___destroy_Lambda, *mut __base_1_i32_string)>; 2],
}

impl __Cr___farray_fn_2_6a247 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<
        unsafe fn(
            *mut __variant___value_visitor___convert_to_bool_equal_to,
            *const __base_1_i32_string,
            *const __base_1_i32_string,
        ) -> bool,
    > {
        (&raw const (*this).__buf_
            as *const Option<
                unsafe fn(
                    *mut __variant___value_visitor___convert_to_bool_equal_to,
                    *const __base_1_i32_string,
                    *const __base_1_i32_string,
                ) -> bool,
            >)
            .add(__n)
    }
}

impl __Cr___farray_fn_2_a8916 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<
        unsafe fn(
            *mut __variant___value_visitor___convert_to_bool_not_equal_to,
            *const __base_1_i32_string,
            *const __base_1_i32_string,
        ) -> bool,
    > {
        (&raw const (*this).__buf_
            as *const Option<
                unsafe fn(
                    *mut __variant___value_visitor___convert_to_bool_not_equal_to,
                    *const __base_1_i32_string,
                    *const __base_1_i32_string,
                ) -> bool,
            >)
            .add(__n)
    }
}

impl __Cr___farray_fn_2_92062 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor___traits_i32_string_1___destroy_Lambda, *mut __base_1_i32_string)> {
        (&raw const (*this).__buf_
            as *const Option<unsafe fn(*mut __dtor___traits_i32_string_1___destroy_Lambda, *mut __base_1_i32_string)>)
            .add(__n)
    }
}

impl __union {
    #[inline]
    pub unsafe fn __access___get_alt___union_1_0_i32_string_ref___union_1_0_i32_string_ref_in_place_index_t_0_4_cb37c(
        __v: *const __union_1_0_i32_string,
        p2: in_place_index_t_0,
    ) -> *const __alt_0_i32 {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_1_1_string_ref___union_1_1_string_ref_in_place_index_t_0_476_fd4be(
        __v: *const __union_1_1_string,
        p2: in_place_index_t_0,
    ) -> *const __alt_1_string {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_1_0_i32_string_ref___union_1_0_i32_string_ref_in_place_index_t_0_4_af9b9(
        __v: *mut __union_1_0_i32_string,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_i32 {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_1_1_string_ref___union_1_1_string_ref_in_place_index_t_0_476_ae634(
        __v: *mut __union_1_1_string,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_string {
        &raw mut (*__v).__head
    }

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
    pub unsafe fn __access___get_alt___union_1_0_i32_string_ref_1___union_1_0_i32_string_ref_in_place_index_t_1_4_3176c(
        __v: *const __union_1_0_i32_string,
        p2: in_place_index_t_1,
    ) -> *const __alt_1_string {
        Self::__access___get_alt___union_1_1_string_ref___union_1_1_string_ref_in_place_index_t_0_476_fd4be(
            &raw const (*__v).__tail,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_1_0_i32_string_ref_1___union_1_0_i32_string_ref_in_place_index_t_1_4_4c67a(
        __v: *mut __union_1_0_i32_string,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_string {
        Self::__access___get_alt___union_1_1_string_ref___union_1_1_string_ref_in_place_index_t_0_476_ae634(
            &raw mut (*__v).__tail,
            in_place_index_0,
        )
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
    pub unsafe fn __get_alt_0___base_1_i32_string_ref(__v: *const __base_1_i32_string) -> *const __alt_0_i32 {
        __union::__access___get_alt___union_1_0_i32_string_ref___union_1_0_i32_string_ref_in_place_index_t_0_4_cb37c(
            &raw const (*__v).__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_0___impl_i32_string_ref___impl_i32_string_ref_488_a1737(
        __v: *const __impl_i32_string,
    ) -> *const __alt_0_i32 {
        __union::__access___get_alt___union_1_0_i32_string_ref___union_1_0_i32_string_ref_in_place_index_t_0_4_cb37c(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_88bf(__v: *mut __assignment___traits_i32_string) -> *mut __alt_0_i32 {
        __union::__access___get_alt___union_1_0_i32_string_ref___union_1_0_i32_string_ref_in_place_index_t_0_4_af9b9(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_0___impl_i32_string_ref___impl_i32_string_ref_488_7dfa9(
        __v: *mut __impl_i32_string,
    ) -> *mut __alt_0_i32 {
        __union::__access___get_alt___union_1_0_i32_string_ref___union_1_0_i32_string_ref_in_place_index_t_0_4_af9b9(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_0449(__v: *mut __impl_WasmValue_PrintSymbol) -> *mut __alt_0_WasmValue {
        __union::__get_alt_cb00(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt_1___base_1_i32_string_ref___base_1_i32_string_ref_488_00d3d(
        __v: *const __base_1_i32_string,
    ) -> *const __alt_1_string {
        __union::__access___get_alt___union_1_0_i32_string_ref_1___union_1_0_i32_string_ref_in_place_index_t_1_4_3176c(
            &raw const (*__v).__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_1___impl_i32_string_ref___impl_i32_string_ref_488_69800(
        __v: *const __impl_i32_string,
    ) -> *const __alt_1_string {
        __union::__access___get_alt___union_1_0_i32_string_ref_1___union_1_0_i32_string_ref_in_place_index_t_1_4_3176c(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_00c9(__v: *mut __assignment___traits_i32_string) -> *mut __alt_1_string {
        __union::__access___get_alt___union_1_0_i32_string_ref_1___union_1_0_i32_string_ref_in_place_index_t_1_4_4c67a(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_1___base_1_i32_string_ref___base_1_i32_string_ref_488_6cb05(
        __v: *mut __base_1_i32_string,
    ) -> *mut __alt_1_string {
        __union::__access___get_alt___union_1_0_i32_string_ref_1___union_1_0_i32_string_ref_in_place_index_t_1_4_4c67a(
            &raw mut (*__v).__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_1___impl_i32_string_ref___impl_i32_string_ref_488_7dc11(
        __v: *mut __impl_i32_string,
    ) -> *mut __alt_1_string {
        __union::__access___get_alt___union_1_0_i32_string_ref_1___union_1_0_i32_string_ref_in_place_index_t_1_4_4c67a(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_0570(__v: *mut __impl_WasmValue_PrintSymbol) -> *mut __alt_1_PrintSymbol {
        __union::__get_alt_9b8c(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }
}

impl __access___variant {
    #[inline]
    pub unsafe fn __get_alt_0_variant_i32_string_ref(__v: *const variant_i32_string) -> *const __alt_0_i32 {
        __access___base::__access___get_alt_0___impl_i32_string_ref___impl_i32_string_ref_488_a1737(
            &raw const (*__v).__impl_,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_08fe(__v: *mut variant_WasmValue_PrintSymbol) -> *mut __alt_0_WasmValue {
        __access___base::__get_alt_0_0449(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_variant_i32_string_ref(__v: *const variant_i32_string) -> *const __alt_1_string {
        __access___base::__access___get_alt_1___impl_i32_string_ref___impl_i32_string_ref_488_69800(
            &raw const (*__v).__impl_,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_9365(__v: *mut variant_WasmValue_PrintSymbol) -> *mut __alt_1_PrintSymbol {
        __access___base::__get_alt_1_0570(&raw mut (*__v).__impl_)
    }
}

impl __visitation___base {
    #[inline]
    pub unsafe fn __visit_alt_at_0b07(
        __index: usize,
        __visitor: *mut __variant___value_visitor___convert_to_bool_equal_to,
        __vs: *const __impl_i32_string,
        __vs_4: *const __impl_i32_string,
    ) -> bool {
        rt::known(*__Cr___farray_fn_2_6a247::op_index(__base___visit_alt_at_0b07___fdiagonal.p(), __index))(
            __visitor,
            __base_1_i32_string::__as_base_const(&raw const (*__vs).base.base.base.base.base.base.base.base),
            __base_1_i32_string::__as_base_const(&raw const (*__vs_4).base.base.base.base.base.base.base.base),
        )
    }

    #[inline]
    pub unsafe fn __visit_alt_at_f8a2(
        __index: usize,
        __visitor: *mut __variant___value_visitor___convert_to_bool_not_equal_to,
        __vs: *const __impl_i32_string,
        __vs_4: *const __impl_i32_string,
    ) -> bool {
        rt::known(*__Cr___farray_fn_2_a8916::op_index(__base___visit_alt_at_f8a2___fdiagonal.p(), __index))(
            __visitor,
            __base_1_i32_string::__as_base_const(&raw const (*__vs).base.base.base.base.base.base.base.base),
            __base_1_i32_string::__as_base_const(&raw const (*__vs_4).base.base.base.base.base.base.base.base),
        )
    }
}

pub static __base___visit_alt_at_f8a2___fdiagonal: rt::Const<__Cr___farray_fn_2_a8916> =
    rt::Const::new(__Cr___farray_fn_2_a8916 {
        __buf_: [
            Some(
                __base___dispatcher_0_0::__dispatch_4ba1
                    as unsafe fn(
                        *mut __variant___value_visitor___convert_to_bool_not_equal_to,
                        *const __base_1_i32_string,
                        *const __base_1_i32_string,
                    ) -> bool,
            ),
            Some(
                __base___dispatcher_1_1::__dispatch_5ee8
                    as unsafe fn(
                        *mut __variant___value_visitor___convert_to_bool_not_equal_to,
                        *const __base_1_i32_string,
                        *const __base_1_i32_string,
                    ) -> bool,
            ),
        ],
    });

pub static __base___visit_alt_at_0b07___fdiagonal: rt::Const<__Cr___farray_fn_2_6a247> =
    rt::Const::new(__Cr___farray_fn_2_6a247 {
        __buf_: [
            Some(
                __base___dispatcher_0_0::__dispatch_3f1a
                    as unsafe fn(
                        *mut __variant___value_visitor___convert_to_bool_equal_to,
                        *const __base_1_i32_string,
                        *const __base_1_i32_string,
                    ) -> bool,
            ),
            Some(
                __base___dispatcher_1_1::__dispatch_51b9
                    as unsafe fn(
                        *mut __variant___value_visitor___convert_to_bool_equal_to,
                        *const __base_1_i32_string,
                        *const __base_1_i32_string,
                    ) -> bool,
            ),
        ],
    });

impl __visitation___base {
    #[inline]
    pub unsafe fn __visit_alt_Lambda_c071(
        __visitor: *mut __dtor___traits_i32_string_1___destroy_Lambda,
        __vs: *mut __dtor___traits_i32_string_1,
    ) {
        rt::known(*Self::__visitation___at_fn_2___farray_fn_2_ref_usize_526_25418(
            __base___visit_alt_Lambda_c071___fmatrix.p(),
            __base_1_i32_string::index(__vs as *const __base_1_i32_string),
        ))(__visitor, __base_1_i32_string::__as_base(__vs as *mut __base_1_i32_string));
    }
}

pub static __base___visit_alt_Lambda_c071___fmatrix: rt::Const<__Cr___farray_fn_2_92062> =
    rt::Const::new(__Cr___farray_fn_2_92062 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_7c46
                    as unsafe fn(*mut __dtor___traits_i32_string_1___destroy_Lambda, *mut __base_1_i32_string),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_1230
                    as unsafe fn(*mut __dtor___traits_i32_string_1___destroy_Lambda, *mut __base_1_i32_string),
            ),
        ],
    });

impl __visitation___base {
    #[inline]
    pub unsafe fn __visitation___at_fn_2___farray_fn_2_ref_usize_526_25418(
        __elems: *const __Cr___farray_fn_2_92062,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor___traits_i32_string_1___destroy_Lambda, *mut __base_1_i32_string)> {
        __Cr___farray_fn_2_92062::op_index(__elems, __index)
    }
}

impl __base___dispatcher_0_0 {
    #[inline]
    pub unsafe fn __dispatch_3f1a(
        __f: *mut __variant___value_visitor___convert_to_bool_equal_to,
        __vs: *const __base_1_i32_string,
        __vs_3: *const __base_1_i32_string,
    ) -> bool {
        __invoke_8ef2(
            __f,
            *__access___base::__get_alt_0___base_1_i32_string_ref(__vs),
            *__access___base::__get_alt_0___base_1_i32_string_ref(__vs_3),
        )
    }

    #[inline]
    pub unsafe fn __dispatch_4ba1(
        __f: *mut __variant___value_visitor___convert_to_bool_not_equal_to,
        __vs: *const __base_1_i32_string,
        __vs_3: *const __base_1_i32_string,
    ) -> bool {
        __invoke_8514(
            __f,
            *__access___base::__get_alt_0___base_1_i32_string_ref(__vs),
            *__access___base::__get_alt_0___base_1_i32_string_ref(__vs_3),
        )
    }
}

impl __base___dispatcher_0 {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_7c46(
        __f: *mut __dtor___traits_i32_string_1___destroy_Lambda,
        __vs: *mut __base_1_i32_string,
    ) {
    }
}

impl __base___dispatcher_1_1 {
    #[inline]
    pub unsafe fn __dispatch_51b9(
        __f: *mut __variant___value_visitor___convert_to_bool_equal_to,
        __vs: *const __base_1_i32_string,
        __vs_3: *const __base_1_i32_string,
    ) -> bool {
        __invoke_35f8(
            __f,
            __access___base::__access___get_alt_1___base_1_i32_string_ref___base_1_i32_string_ref_488_00d3d(__vs),
            __access___base::__access___get_alt_1___base_1_i32_string_ref___base_1_i32_string_ref_488_00d3d(__vs_3),
        )
    }

    #[inline]
    pub unsafe fn __dispatch_5ee8(
        __f: *mut __variant___value_visitor___convert_to_bool_not_equal_to,
        __vs: *const __base_1_i32_string,
        __vs_3: *const __base_1_i32_string,
    ) -> bool {
        __invoke_1666(
            __f,
            __access___base::__access___get_alt_1___base_1_i32_string_ref___base_1_i32_string_ref_488_00d3d(__vs),
            __access___base::__access___get_alt_1___base_1_i32_string_ref___base_1_i32_string_ref_488_00d3d(__vs_3),
        )
    }
}

impl __base___dispatcher_1 {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1230(
        __f: *mut __dtor___traits_i32_string_1___destroy_Lambda,
        __vs: *mut __base_1_i32_string,
    ) {
        __invoke_Lambda___alt_1_string_ref(
            __f,
            __access___base::__access___get_alt_1___base_1_i32_string_ref___base_1_i32_string_ref_488_6cb05(__vs),
        );
    }
}

impl __visitation___variant {
    #[inline]
    pub unsafe fn __visit_alt_at_3842(
        __index: usize,
        __visitor: *mut __variant___value_visitor___convert_to_bool_equal_to,
        __vs: *const variant_i32_string,
        __vs_4: *const variant_i32_string,
    ) -> bool {
        __visitation___base::__visit_alt_at_0b07(
            __index,
            __visitor,
            &raw const (*__vs).__impl_,
            &raw const (*__vs_4).__impl_,
        )
    }

    #[inline]
    pub unsafe fn __visit_alt_at_4974(
        __index: usize,
        __visitor: *mut __variant___value_visitor___convert_to_bool_not_equal_to,
        __vs: *const variant_i32_string,
        __vs_4: *const variant_i32_string,
    ) -> bool {
        __visitation___base::__visit_alt_at_f8a2(
            __index,
            __visitor,
            &raw const (*__vs).__impl_,
            &raw const (*__vs_4).__impl_,
        )
    }

    #[inline]
    pub unsafe fn __visit_value_at_92e3(
        __index: usize,
        __visitor: *mut __convert_to_bool_equal_to,
        __vs: *const variant_i32_string,
        __vs_4: *const variant_i32_string,
    ) -> bool {
        Self::__visit_alt_at_3842(
            __index,
            &mut Self::__make_value_visitor___convert_to_bool_equal_to(__visitor),
            __vs,
            __vs_4,
        )
    }

    #[inline]
    pub unsafe fn __visit_value_at_dc8d(
        __index: usize,
        __visitor: *mut __convert_to_bool_not_equal_to,
        __vs: *const variant_i32_string,
        __vs_4: *const variant_i32_string,
    ) -> bool {
        Self::__visit_alt_at_4974(
            __index,
            &mut Self::__make_value_visitor___convert_to_bool_not_equal_to(__visitor),
            __vs,
            __vs_4,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant___value_visitor___convert_to_bool_not_equal_to {
    pub __visitor: *mut __convert_to_bool_not_equal_to,
}

impl __variant___value_visitor___convert_to_bool_equal_to {
    #[inline]
    pub unsafe fn call___alt_0_i32_ref___alt_0_i32_ref(
        this: *const Self,
        __alts: __alt_0_i32,
        __alts_2: __alt_0_i32,
    ) -> bool {
        __invoke_0dbf(*(*this).__visitor, __alts.__value, __alts_2.__value)
    }

    #[inline]
    pub unsafe fn call_bc80(this: *const Self, __alts: *const __alt_1_string, __alts_2: *const __alt_1_string) -> bool {
        __invoke_3c38(*(*this).__visitor, &raw const (*__alts).__value, &raw const (*__alts_2).__value)
    }
}

impl __variant___value_visitor___convert_to_bool_not_equal_to {
    #[inline]
    pub unsafe fn call___alt_0_i32_ref___alt_0_i32_ref(
        this: *const Self,
        __alts: __alt_0_i32,
        __alts_2: __alt_0_i32,
    ) -> bool {
        __invoke_04ea(*(*this).__visitor, __alts.__value, __alts_2.__value)
    }

    #[inline]
    pub unsafe fn call_4fa4(this: *const Self, __alts: *const __alt_1_string, __alts_2: *const __alt_1_string) -> bool {
        __invoke_0e16(*(*this).__visitor, &raw const (*__alts).__value, &raw const (*__alts_2).__value)
    }
}

impl __visitation___variant {
    #[inline]
    pub unsafe fn __make_value_visitor___convert_to_bool_not_equal_to(
        __visitor: *mut __convert_to_bool_not_equal_to,
    ) -> __variant___value_visitor___convert_to_bool_not_equal_to {
        __variant___value_visitor___convert_to_bool_not_equal_to { __visitor }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_PrintSymbol {
    pub __value: PrintValue_PrintSymbol,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_string {
    pub __value: string,
}

impl __alt_1_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).__value); }
}

impl __alt_0_i32 {
    #[inline]
    pub unsafe fn new(p1: in_place_t) -> Self { Self { __value: 0 } }

    #[inline]
    pub unsafe fn new_i32_ref(p1: in_place_t, __args: i32) -> Self { Self { __value: __args } }
}

impl __alt_0_WasmValue {
    #[inline]
    pub unsafe fn new_WasmValue_ref(p1: in_place_t, __args: *const WasmValue) -> Self { Self { __value: *__args } }
}

impl __alt_1_PrintSymbol {
    #[inline]
    pub unsafe fn new_PrintSymbol(p1: in_place_t, __args: PrintValue_PrintSymbol) -> Self { Self { __value: __args } }
}

impl __alt_1_string {
    #[inline]
    pub unsafe fn ctor_const_i8_ptr(this: *mut Self, p1: in_place_t, __args: *const i8) {
        string::ctor_0(&raw mut (*this).__value, __args, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, p1: in_place_t, __args: *mut string) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).__value, __args);
    }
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
pub struct __union_1_0_i32_string {
    pub __tail: __union_1_1_string,
}

impl __union_1_0_i32_string {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_i32 { &raw const *self as *mut __alt_0_i32 }
}

impl __union_1_0_i32_string {
    #[inline]
    pub unsafe fn ctor_1_const_i8_ptr(this: *mut Self, p1: in_place_index_t_1, __args: *const i8) {
        __union_1_1_string::ctor_const_i8_ptr(&raw mut (*this).__tail, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_string(this: *mut Self, p1: in_place_index_t_1, __args: *mut string) {
        __union_1_1_string::ctor_string(&raw mut (*this).__tail, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_string) };
        *this.__head() = __alt_0_i32::new(in_place);
        this
    }

    #[inline]
    pub unsafe fn new_i32_ref(p1: in_place_index_t_0, __args: i32) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_string) };
        *this.__head() = __alt_0_i32::new_i32_ref(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_1_string {
    pub __head: __alt_1_string,
}

impl __union_1_1_string {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_2 { &raw const *self as *mut __union_1_2 }
}

impl __union_1_1_string {
    #[inline]
    pub unsafe fn ctor_const_i8_ptr(this: *mut Self, p1: in_place_index_t_0, __args: *const i8) {
        __alt_1_string::ctor_const_i8_ptr(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, p1: in_place_index_t_0, __args: *mut string) {
        __alt_1_string::ctor_string(&raw mut (*this).__head, in_place, __args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_i32_string {
    pub __data: __union_1_0_i32_string,
    pub __index: u8,
}

impl __base_1_i32_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_i32_string::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_WasmValue_PrintSymbol {
    pub __data: __union_0_0_WasmValue_PrintSymbol,
    pub __index: u8,
}

impl __base_1_i32_string {
    #[inline]
    pub unsafe fn new_0_i32_ref(p1: in_place_index_t_0, __args: i32) -> Self {
        Self { __data: __union_1_0_i32_string::new_i32_ref(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_0(p1: in_place_index_t_0) -> Self {
        Self { __data: __union_1_0_i32_string::new(in_place_index_0), __index: 0 }
    }

    #[inline]
    pub unsafe fn ctor_1_const_i8_ptr(this: *mut Self, p1: in_place_index_t_1, __args: *const i8) {
        __union_1_0_i32_string::ctor_1_const_i8_ptr(&raw mut (*this).__data, in_place_index_1, __args);
        (*this).__index = 1;
    }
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
}

impl __base_1_i32_string {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_0_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_i32_string {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_0_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_i32_string {
    #[inline]
    pub unsafe fn __as_base(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn __as_base_const(this: *const Self) -> *const Self { this }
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
pub struct __dtor___traits_i32_string_1___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor___traits_i32_string_1 {
    pub base: __base_1_i32_string,
}

impl __dtor___traits_i32_string_1 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { base: __base_1_i32_string::new_0(p1) } }

    #[inline]
    pub unsafe fn new_i32_ref(p1: in_place_index_t_0, p2: i32) -> Self {
        Self { base: __base_1_i32_string::new_0_i32_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_1, p2: *const i8) {
        __base_1_i32_string::ctor_1_const_i8_ptr(this as *mut __base_1_i32_string, p1, p2);
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_i32_string::valueless_by_exception(this as *const __base_1_i32_string) {
            __visitation___base::__visit_alt_Lambda_c071(
                &mut __dtor___traits_i32_string_1___destroy_Lambda { _empty: 0 },
                this,
            );
        }
        (*this).base.__index = 255;
    }
}

impl __dtor___traits_i32_string_1___destroy_Lambda {
    #[inline]
    pub unsafe fn call___alt_1_string(this: *const Self, __alt: *mut __alt_1_string) { __alt_1_string::dtor(__alt); }
}

impl __dtor___traits_i32_string_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_i32_string::dtor(this as *mut __base_1_i32_string);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor___traits_i32_string {
    pub base: __dtor___traits_i32_string_1,
}

impl __ctor___traits_i32_string {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { base: __dtor___traits_i32_string_1::new(p1) } }

    #[inline]
    pub unsafe fn new_i32_ref(p1: in_place_index_t_0, p2: i32) -> Self {
        Self { base: __dtor___traits_i32_string_1::new_i32_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_1, p2: *const i8) {
        __dtor___traits_i32_string_1::ctor(this as *mut __dtor___traits_i32_string_1, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __dtor___traits_i32_string_1::dtor(this as *mut __dtor___traits_i32_string_1);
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
pub struct __move_constructor___traits_i32_string_1 {
    pub base: __ctor___traits_i32_string,
}

impl __move_constructor___traits_i32_string_1 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { base: __ctor___traits_i32_string::new(p1) } }

    #[inline]
    pub unsafe fn new_i32_ref(p1: in_place_index_t_0, p2: i32) -> Self {
        Self { base: __ctor___traits_i32_string::new_i32_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_1, p2: *const i8) {
        __ctor___traits_i32_string::ctor(this as *mut __ctor___traits_i32_string, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor___traits_i32_string::dtor(this as *mut __ctor___traits_i32_string); }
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
pub struct __copy_constructor___traits_i32_string_1 {
    pub base: __move_constructor___traits_i32_string_1,
}

impl __copy_constructor___traits_i32_string_1 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self {
        Self { base: __move_constructor___traits_i32_string_1::new(p1) }
    }

    #[inline]
    pub unsafe fn new_i32_ref(p1: in_place_index_t_0, p2: i32) -> Self {
        Self { base: __move_constructor___traits_i32_string_1::new_i32_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_1, p2: *const i8) {
        __move_constructor___traits_i32_string_1::ctor(this as *mut __move_constructor___traits_i32_string_1, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __move_constructor___traits_i32_string_1::dtor(this as *mut __move_constructor___traits_i32_string_1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment___traits_i32_string {
    pub base: __copy_constructor___traits_i32_string_1,
}

impl __assignment___traits_i32_string {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self {
        Self { base: __copy_constructor___traits_i32_string_1::new(p1) }
    }

    #[inline]
    pub unsafe fn new_i32_ref(p1: in_place_index_t_0, p2: i32) -> Self {
        Self { base: __copy_constructor___traits_i32_string_1::new_i32_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_1, p2: *const i8) {
        __copy_constructor___traits_i32_string_1::ctor(this as *mut __copy_constructor___traits_i32_string_1, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __copy_constructor___traits_i32_string_1::dtor(this as *mut __copy_constructor___traits_i32_string_1);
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

impl __assignment___traits_i32_string {
    #[inline]
    pub unsafe fn __emplace_0_i32_ref(this: *mut Self, __args: *mut i32) -> *mut i32 {
        __dtor___traits_i32_string_1::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_a22f(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, *__args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_88bf(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_string(this: *mut Self, __args: *mut string) -> *mut string {
        __dtor___traits_i32_string_1::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_5e3b(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, __args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_00c9(this)).__value
    }

    #[inline]
    pub unsafe fn __assign_alt_0_i32_i32_ref(this: *mut Self, __a: *mut __alt_0_i32, __arg: *mut i32) {
        if __base_1_i32_string::index(&raw const (*this).base.base.base.base.base) == 0 {
            (*__a).__value = *__arg;
        } else {
            Self::__emplace_0_i32_ref(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_1_string_const_i8_ptr(this: *mut Self, __a: *mut __alt_1_string, __arg: *const i8) {
        if __base_1_i32_string::index(&raw const (*this).base.base.base.base.base) == 1 {
            string::op_assign_i8_ptr(&raw mut (*__a).__value, __arg);
        } else {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), __arg, rt::zeroed!(allocator_i8));
                Self::__emplace_1_string(this, t_1.live())
            };
        }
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
pub struct __move_assignment___traits_i32_string_1 {
    pub base: __assignment___traits_i32_string,
}

impl __move_assignment___traits_i32_string_1 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { base: __assignment___traits_i32_string::new(p1) } }

    #[inline]
    pub unsafe fn new_i32_ref(p1: in_place_index_t_0, p2: i32) -> Self {
        Self { base: __assignment___traits_i32_string::new_i32_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_1, p2: *const i8) {
        __assignment___traits_i32_string::ctor(this as *mut __assignment___traits_i32_string, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __assignment___traits_i32_string::dtor(this as *mut __assignment___traits_i32_string);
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
pub struct __copy_assignment___traits_i32_string_1 {
    pub base: __move_assignment___traits_i32_string_1,
}

impl __copy_assignment___traits_i32_string_1 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self {
        Self { base: __move_assignment___traits_i32_string_1::new(p1) }
    }

    #[inline]
    pub unsafe fn new_i32_ref(p1: in_place_index_t_0, p2: i32) -> Self {
        Self { base: __move_assignment___traits_i32_string_1::new_i32_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_1, p2: *const i8) {
        __move_assignment___traits_i32_string_1::ctor(this as *mut __move_assignment___traits_i32_string_1, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __move_assignment___traits_i32_string_1::dtor(this as *mut __move_assignment___traits_i32_string_1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_i32_string {
    pub base: __copy_assignment___traits_i32_string_1,
}

impl __impl_i32_string {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self {
        Self { base: __copy_assignment___traits_i32_string_1::new(p1) }
    }

    #[inline]
    pub unsafe fn new_i32_ref(p1: in_place_index_t_0, p2: i32) -> Self {
        Self { base: __copy_assignment___traits_i32_string_1::new_i32_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_1, p2: *const i8) {
        __copy_assignment___traits_i32_string_1::ctor(this as *mut __copy_assignment___traits_i32_string_1, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __copy_assignment___traits_i32_string_1::dtor(this as *mut __copy_assignment___traits_i32_string_1);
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

impl __impl_i32_string {
    #[inline]
    pub unsafe fn __assign_0_i32_ref(this: *mut Self, __arg: *mut i32) {
        __assignment___traits_i32_string::__assign_alt_0_i32_i32_ref(
            &raw mut (*this).base.base.base,
            __access___base::__access___get_alt_0___impl_i32_string_ref___impl_i32_string_ref_488_7dfa9(this),
            __arg,
        );
    }

    #[inline]
    pub unsafe fn __assign_1_const_i8_ptr(this: *mut Self, __arg: *const i8) {
        __assignment___traits_i32_string::__assign_alt_1_string_const_i8_ptr(
            &raw mut (*this).base.base.base,
            __access___base::__access___get_alt_1___impl_i32_string_ref___impl_i32_string_ref_488_7dc11(this),
            __arg,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_i32_string {
    pub __impl_: __impl_i32_string,
}

impl rt::Destroy for variant_i32_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut variant_i32_string) { variant_i32_string::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_WasmValue_PrintSymbol {
    pub __impl_: __impl_WasmValue_PrintSymbol,
}

impl variant_i32_string {
    #[inline]
    pub unsafe fn new_i32_0() -> Self { Self { __impl_: __impl_i32_string::new(in_place_index_0) } }

    #[inline]
    pub unsafe fn ctor_const_i8_ptr_0_0_0_string_1_0(this: *mut Self, __arg: *const i8) {
        __impl_i32_string::ctor(&raw mut (*this).__impl_, in_place_index_1, __arg);
    }

    #[inline]
    pub unsafe fn new_i32_ref_0_0_0_i32_0_0(__arg: i32) -> Self {
        Self { __impl_: __impl_i32_string::new_i32_ref(in_place_index_0, __arg) }
    }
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
}

impl variant_i32_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_i32_string::dtor(&raw mut (*this).__impl_); }

    #[inline]
    pub unsafe fn op_assign_const_i8_ptr_0_string_1_0(this: *mut Self, __arg: *const i8) -> *mut Self {
        __impl_i32_string::__assign_1_const_i8_ptr(&raw mut (*this).__impl_, __arg);
        this
    }

    #[inline]
    pub unsafe fn op_assign_i32_ref_0_i32_0_0(this: *mut Self, __arg: *mut i32) -> *mut Self {
        __impl_i32_string::__assign_0_i32_ref(&raw mut (*this).__impl_, __arg);
        this
    }

    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_i32_string::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_0_WasmValue_PrintSymbol::valueless_by_exception(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl variant_i32_string {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_i32_string::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_WasmValue_PrintSymbol {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __convert_to_bool_not_equal_to {
    pub _empty: u8,
}

impl __convert_to_bool_equal_to {
    #[inline]
    pub unsafe fn call_i32_ref_i32_ref(self, __t1: i32, __t2: i32) -> bool {
        equal_to { _empty: 0 }.call_i32_ref_i32_ref(__t1, __t2)
    }

    #[inline]
    pub unsafe fn call_string_ref_string_ref(self, __t1: *const string, __t2: *const string) -> bool {
        equal_to { _empty: 0 }.call_string_ref_string_ref(__t1, __t2)
    }
}

impl __convert_to_bool_not_equal_to {
    #[inline]
    pub unsafe fn call_i32_ref_i32_ref(self, __t1: i32, __t2: i32) -> bool {
        not_equal_to { _empty: 0 }.call_i32_ref_i32_ref(__t1, __t2)
    }

    #[inline]
    pub unsafe fn call_string_ref_string_ref(self, __t1: *const string, __t2: *const string) -> bool {
        not_equal_to { _empty: 0 }.call_string_ref_string_ref(__t1, __t2)
    }
}

#[inline]
pub unsafe fn op_eq_i32_string(__lhs: *const variant_i32_string, __rhs: *const variant_i32_string) -> bool {
    if variant_i32_string::index(__lhs) != variant_i32_string::index(__rhs) {
        return false;
    }
    if variant_i32_string::valueless_by_exception(__lhs) {
        return true;
    }
    __visitation___variant::__visit_value_at_92e3(
        variant_i32_string::index(__lhs),
        &mut __convert_to_bool_equal_to { _empty: 0 },
        __lhs,
        __rhs,
    )
}

#[inline]
pub unsafe fn op_ne_i32_string(__lhs: *const variant_i32_string, __rhs: *const variant_i32_string) -> bool {
    if variant_i32_string::index(__lhs) != variant_i32_string::index(__rhs) {
        return true;
    }
    if variant_i32_string::valueless_by_exception(__lhs) {
        return false;
    }
    __visitation___variant::__visit_value_at_dc8d(
        variant_i32_string::index(__lhs),
        &mut __convert_to_bool_not_equal_to { _empty: 0 },
        __lhs,
        __rhs,
    )
}

#[inline]
pub unsafe fn visit_Lambda_b4e7(__visitor: *mut op_shl_Lambda, __vs: *const variant_i32_string) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = variant_i32_string::index(__vs);
    match on_1 {
        0 => {
            __invoke_Lambda_i32_ref(__visitor, (*__access___variant::__get_alt_0_variant_i32_string_ref(__vs)).__value);
        }
        1 => {
            __invoke_Lambda_string_ref(
                __visitor,
                &raw const (*__access___variant::__get_alt_1_variant_i32_string_ref(__vs)).__value,
            );
        }
        _ => {
            match on_1 {
                2 => {}
                3 => {}
                4 => {}
                5 => {}
                6 => {}
                7 => {}
                8 => {}
                9 => {}
                10 => {}
                _ => {}
            }
            __throw_bad_variant_access(c"std::visit: variant is valueless".as_ptr());
        }
    }
}
