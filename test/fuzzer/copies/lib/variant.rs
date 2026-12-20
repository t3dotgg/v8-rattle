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

use crate::lib::__functional::operations::{__Cr_equal_to_ba65a, not_equal_to};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__type_traits::invoke::__Cr___invoke_Lambda_ref_T_88_500c7;
use crate::lib::__utility::in_place::{in_place, in_place_index_t, in_place_t};
use crate::lib::string::basic_string;
use crate::lib::variant::{
    __Cr___farray_fn_2_6a247, __Cr___farray_fn_2_92062, __Cr___farray_fn_2_a8916, __access___base, __access___union,
    __access___variant, __alt, __alt_1_string, __assignment___traits_i32_string, __base_1_i32_string,
    __convert_to_bool, __copy_assignment___traits_i32_string_1, __ctor___traits_i32_string, __dtor___destroy_Lambda,
    __impl_i32_string, __move_assignment___traits_i32_string_1, __throw_bad_variant_access, __traits_i32_string,
    __union_1_0_i32_string, __union_1_1_string, __variant___value_visitor, __variant_detail___copy_constructor_f4995,
    __variant_detail___dtor_ec50d, __variant_detail___move_constructor_0d429, __visitation___base,
    __visitation___base___dispatcher_0b739, __visitation___base___dispatcher_281e9, __visitation___variant,
    variant_i32_string,
};
use crate::src::copies::lib::__utility::in_place::{in_place_index_0, in_place_index_1};
use crate::test_::fuzzer::copies::lib::__memory::construct_at::{__construct_at_5e3b, __construct_at_a22f};
use crate::test_::fuzzer::copies::lib::__type_traits::invoke::{
    __invoke_04ea, __invoke_0dbf, __invoke_0e16, __invoke_1666, __invoke_35f8, __invoke_3c38, __invoke_8514,
    __invoke_8ef2, __invoke_Lambda_i32_ref, __invoke_Lambda_string_ref,
};
use crate::test_::fuzzer::wasm::deopt::op_shl_Lambda;

impl __access___base {
    #[inline]
    pub unsafe fn __get_alt_0___base_1_i32_string_ref(__v: *const __base_1_i32_string) -> *const __alt<0, i32> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_8b5db::<0, i32, basic_string<i8>, 1, 2>(
            &raw const (*__v).__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_0___impl_i32_string_ref___impl_i32_string_ref_488_a1737(
        __v: *const __impl_i32_string,
    ) -> *const __alt<0, i32> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_8b5db::<0, i32, basic_string<i8>, 1, 2>(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_88bf(__v: *mut __assignment___traits_i32_string) -> *mut __alt<0, i32> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_bc319::<0, i32, basic_string<i8>, 1, 2>(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_0___impl_i32_string_ref___impl_i32_string_ref_488_7dfa9(
        __v: *mut __impl_i32_string,
    ) -> *mut __alt<0, i32> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_bc319::<0, i32, basic_string<i8>, 1, 2>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_1___base_1_i32_string_ref___base_1_i32_string_ref_488_00d3d(
        __v: *const __base_1_i32_string,
    ) -> *const __alt_1_string {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_f9879::<0, i32, basic_string<i8>, 1, 2>(
            &raw const (*__v).__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_1___impl_i32_string_ref___impl_i32_string_ref_488_69800(
        __v: *const __impl_i32_string,
    ) -> *const __alt_1_string {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_f9879::<0, i32, basic_string<i8>, 1, 2>(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_00c9(__v: *mut __assignment___traits_i32_string) -> *mut __alt_1_string {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_ff86b::<0, i32, basic_string<i8>, 1, 2>(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_1___base_1_i32_string_ref___base_1_i32_string_ref_488_6cb05(
        __v: *mut __base_1_i32_string,
    ) -> *mut __alt_1_string {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_ff86b::<0, i32, basic_string<i8>, 1, 2>(
            &raw mut (*__v).__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_1___impl_i32_string_ref___impl_i32_string_ref_488_7dc11(
        __v: *mut __impl_i32_string,
    ) -> *mut __alt_1_string {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_ff86b::<0, i32, basic_string<i8>, 1, 2>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }
}

impl __access___variant {
    #[inline]
    pub unsafe fn __get_alt_0_variant_i32_string_ref(__v: *const variant_i32_string) -> *const __alt<0, i32> {
        __access___base::__access___get_alt_0___impl_i32_string_ref___impl_i32_string_ref_488_a1737(
            &raw const (*__v).__impl_,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_variant_i32_string_ref(__v: *const variant_i32_string) -> *const __alt_1_string {
        __access___base::__access___get_alt_1___impl_i32_string_ref___impl_i32_string_ref_488_69800(
            &raw const (*__v).__impl_,
        )
    }
}

impl __visitation___base {
    #[inline]
    pub unsafe fn __visit_alt_at_0b07(
        __index: usize,
        __visitor: *mut __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>>,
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
        __visitor: *mut __variant___value_visitor<__convert_to_bool<not_equal_to>>,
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
                __visitation___base___dispatcher_281e9::<0>::__dispatch_4ba1
                    as unsafe fn(
                        *mut __variant___value_visitor<__convert_to_bool<not_equal_to>>,
                        *const __base_1_i32_string,
                        *const __base_1_i32_string,
                    ) -> bool,
            ),
            Some(
                __visitation___base___dispatcher_281e9::<1>::__dispatch_5ee8
                    as unsafe fn(
                        *mut __variant___value_visitor<__convert_to_bool<not_equal_to>>,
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
                __visitation___base___dispatcher_281e9::<0>::__dispatch_3f1a
                    as unsafe fn(
                        *mut __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>>,
                        *const __base_1_i32_string,
                        *const __base_1_i32_string,
                    ) -> bool,
            ),
            Some(
                __visitation___base___dispatcher_281e9::<1>::__dispatch_51b9
                    as unsafe fn(
                        *mut __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>>,
                        *const __base_1_i32_string,
                        *const __base_1_i32_string,
                    ) -> bool,
            ),
        ],
    });

impl __visitation___base {
    #[inline]
    pub unsafe fn __visit_alt_Lambda_c071(
        __visitor: *mut __dtor___destroy_Lambda<__traits_i32_string>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_i32_string, __base_1_i32_string>,
    ) {
        rt::known(*Self::__at::<__traits_i32_string, __base_1_i32_string, 2>(
            __base___visit_alt_Lambda_c071___fmatrix.p(),
            __base_1_i32_string::__variant_detail_index_const_ed213(__vs as *const __base_1_i32_string),
        ))(__visitor, __base_1_i32_string::__variant_detail___as_base_a5827(__vs as *mut __base_1_i32_string));
    }
}

pub static __base___visit_alt_Lambda_c071___fmatrix: rt::Const<__Cr___farray_fn_2_92062> =
    rt::Const::new(__Cr___farray_fn_2_92062 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_7c46
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_i32_string>, *mut __base_1_i32_string),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_1230
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_i32_string>, *mut __base_1_i32_string),
            ),
        ],
    });

impl __visitation___base___dispatcher_281e9<0> {
    #[inline]
    pub unsafe fn __dispatch_3f1a(
        __f: *mut __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>>,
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
        __f: *mut __variant___value_visitor<__convert_to_bool<not_equal_to>>,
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

impl __visitation___base___dispatcher_0b739<0> {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_7c46(
        __f: *mut __dtor___destroy_Lambda<__traits_i32_string>,
        __vs: *mut __base_1_i32_string,
    ) {
    }
}

impl __visitation___base___dispatcher_281e9<1> {
    #[inline]
    pub unsafe fn __dispatch_51b9(
        __f: *mut __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>>,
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
        __f: *mut __variant___value_visitor<__convert_to_bool<not_equal_to>>,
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

impl __visitation___base___dispatcher_0b739<1> {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1230(
        __f: *mut __dtor___destroy_Lambda<__traits_i32_string>,
        __vs: *mut __base_1_i32_string,
    ) {
        __Cr___invoke_Lambda_ref_T_88_500c7::<__traits_i32_string, 1>(
            __f,
            __access___base::__access___get_alt_1___base_1_i32_string_ref___base_1_i32_string_ref_488_6cb05(__vs),
        );
    }
}

impl __visitation___variant {
    #[inline]
    pub unsafe fn __visit_alt_at_3842(
        __index: usize,
        __visitor: *mut __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>>,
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
        __visitor: *mut __variant___value_visitor<__convert_to_bool<not_equal_to>>,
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
        __visitor: *mut __convert_to_bool<__Cr_equal_to_ba65a>,
        __vs: *const variant_i32_string,
        __vs_4: *const variant_i32_string,
    ) -> bool {
        Self::__visit_alt_at_3842(
            __index,
            &mut Self::__make_value_visitor::<__Cr_equal_to_ba65a>(__visitor),
            __vs,
            __vs_4,
        )
    }

    #[inline]
    pub unsafe fn __visit_value_at_dc8d(
        __index: usize,
        __visitor: *mut __convert_to_bool<not_equal_to>,
        __vs: *const variant_i32_string,
        __vs_4: *const variant_i32_string,
    ) -> bool {
        Self::__visit_alt_at_4974(__index, &mut Self::__make_value_visitor::<not_equal_to>(__visitor), __vs, __vs_4)
    }
}

impl __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>> {
    #[inline]
    pub unsafe fn __visitation_call___alt_0_i32_ref___alt_0_i32_ref___alt_0_i32_ref___alt_0_i32_ref_const_634_766e7(
        this: *const Self,
        __alts: __alt<0, i32>,
        __alts_2: __alt<0, i32>,
    ) -> bool {
        __invoke_0dbf(*(*this).__visitor, __alts.__value, __alts_2.__value)
    }

    #[inline]
    pub unsafe fn call_bc80(this: *const Self, __alts: *const __alt_1_string, __alts_2: *const __alt_1_string) -> bool {
        __invoke_3c38(*(*this).__visitor, &raw const (*__alts).__value, &raw const (*__alts_2).__value)
    }
}

impl __variant___value_visitor<__convert_to_bool<not_equal_to>> {
    #[inline]
    pub unsafe fn __visitation_call___alt_0_i32_ref___alt_0_i32_ref___alt_0_i32_ref___alt_0_i32_ref_const_634_5cb86(
        this: *const Self,
        __alts: __alt<0, i32>,
        __alts_2: __alt<0, i32>,
    ) -> bool {
        __invoke_04ea(*(*this).__visitor, __alts.__value, __alts_2.__value)
    }

    #[inline]
    pub unsafe fn call_4fa4(this: *const Self, __alts: *const __alt_1_string, __alts_2: *const __alt_1_string) -> bool {
        __invoke_0e16(*(*this).__visitor, &raw const (*__alts).__value, &raw const (*__alts_2).__value)
    }
}

impl __alt<0, i32> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_t_684_6b184(p1: in_place_t) -> Self { Self { __value: 0 } }
}

impl __alt_1_string {
    #[inline]
    pub unsafe fn ctor_const_i8_ptr(this: *mut Self, p1: in_place_t, __args: *const i8) {
        <basic_string<i8>>::ctor_0(&raw mut (*this).__value, __args, rt::zeroed!(allocator<i8>));
    }
}

impl __union_1_0_i32_string {
    #[inline]
    pub unsafe fn ctor_1_const_i8_ptr(this: *mut Self, p1: in_place_index_t<1>, __args: *const i8) {
        __union_1_1_string::ctor_const_i8_ptr(&raw mut (*this).__tail, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn ctor_1_string(this: *mut Self, p1: in_place_index_t<1>, __args: *mut basic_string<i8>) {
        __union_1_1_string::ctor_string(&raw mut (*this).__tail, in_place_index_0, __args);
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_string), _of: std::marker::PhantomData };
        *this.__head() = __alt::<0, i32>::__variant_detail_new_in_place_t_684_6b184(in_place);
        this
    }

    #[inline]
    pub unsafe fn new_i32_ref(p1: in_place_index_t<0>, __args: i32) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_string), _of: std::marker::PhantomData };
        *this.__head() = __alt::<0, i32>::__variant_detail_new_in_place_t_T_684_07019(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __union_1_1_string {
    #[inline]
    pub unsafe fn ctor_const_i8_ptr(this: *mut Self, p1: in_place_index_t<0>, __args: *const i8) {
        __alt_1_string::ctor_const_i8_ptr(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, p1: in_place_index_t<0>, __args: *mut basic_string<i8>) {
        __alt_1_string::ctor_in_place_t_string_ref_684(&raw mut (*this).__head, in_place, __args);
    }
}

impl __base_1_i32_string {
    #[inline]
    pub unsafe fn __variant_detail_dtor_9be10(this: *mut Self) {
        __union_1_0_i32_string::dtor(&raw mut (*this).__data);
    }

    #[inline]
    pub unsafe fn new_0_i32_ref(p1: in_place_index_t<0>, __args: i32) -> Self {
        Self {
            __data: __union_1_0_i32_string::new_i32_ref(in_place_index_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_0(p1: in_place_index_t<0>) -> Self {
        Self { __data: __union_1_0_i32_string::new(in_place_index_0), __index: 0, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_1_const_i8_ptr(this: *mut Self, p1: in_place_index_t<1>, __args: *const i8) {
        __union_1_0_i32_string::ctor_1_const_i8_ptr(&raw mut (*this).__data, in_place_index_1, __args);
        (*this).__index = 1;
    }
}

impl __variant_detail___dtor_ec50d<__traits_i32_string, __base_1_i32_string> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_9117f(p1: in_place_index_t<0>) -> Self {
        Self { base: __base_1_i32_string::new_0(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_i32_ref(p1: in_place_index_t<0>, p2: i32) -> Self {
        Self { base: __base_1_i32_string::new_0_i32_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t<1>, p2: *const i8) {
        __base_1_i32_string::ctor_1_const_i8_ptr(this as *mut __base_1_i32_string, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail___destroy_1f6c4(this: *mut Self) {
        if !__base_1_i32_string::__variant_detail_valueless_by_exception_const_45167(this as *const __base_1_i32_string)
        {
            __visitation___base::__visit_alt_Lambda_c071(
                &mut __dtor___destroy_Lambda::<__traits_i32_string> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_2e642(this: *mut Self) {
        Self::__variant_detail___destroy_1f6c4(this);
        __base_1_i32_string::__variant_detail_dtor_9be10(this as *mut __base_1_i32_string);
    }
}

impl __ctor___traits_i32_string {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_06569(p1: in_place_index_t<0>) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_i32_string, __base_1_i32_string>::__variant_detail_new_in_place_index_t_0_9117f(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_i32_ref(p1: in_place_index_t<0>, p2: i32) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_i32_string, __base_1_i32_string>::new_in_place_index_t_0_i32_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t<1>, p2: *const i8) {
        __variant_detail___dtor_ec50d::<__traits_i32_string, __base_1_i32_string>::ctor(
            this as *mut __variant_detail___dtor_ec50d<__traits_i32_string, __base_1_i32_string>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_42fea(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_i32_string, __base_1_i32_string>::__variant_detail_dtor_2e642(
            this as *mut __variant_detail___dtor_ec50d<__traits_i32_string, __base_1_i32_string>,
        );
    }
}

impl __variant_detail___move_constructor_0d429<__traits_i32_string, __base_1_i32_string> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_6bbc9(p1: in_place_index_t<0>) -> Self {
        Self {
            base: __ctor___traits_i32_string::__variant_detail_new_in_place_index_t_0_06569(p1),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_i32_ref(p1: in_place_index_t<0>, p2: i32) -> Self {
        Self { base: __ctor___traits_i32_string::new_in_place_index_t_0_i32_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_i8_ptr_ref(this: *mut Self, p1: in_place_index_t<1>, p2: *const i8) {
        __ctor___traits_i32_string::ctor(this as *mut __ctor___traits_i32_string, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_63036(this: *mut Self) {
        __ctor___traits_i32_string::__variant_detail_dtor_42fea(this as *mut __ctor___traits_i32_string);
    }
}

impl __variant_detail___copy_constructor_f4995<__traits_i32_string, __base_1_i32_string> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_bbc74(p1: in_place_index_t<0>) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_i32_string, __base_1_i32_string>::__variant_detail_new_in_place_index_t_0_6bbc9(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_i32_ref(p1: in_place_index_t<0>, p2: i32) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_i32_string, __base_1_i32_string>::new_in_place_index_t_0_i32_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_i8_ptr_ref(this: *mut Self, p1: in_place_index_t<1>, p2: *const i8) {
        __variant_detail___move_constructor_0d429::<__traits_i32_string, __base_1_i32_string>::ctor_in_place_index_t_1_i8_ptr_ref(this as *mut __variant_detail___move_constructor_0d429<__traits_i32_string, __base_1_i32_string>, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_b8f57(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_i32_string, __base_1_i32_string>::__variant_detail_dtor_63036(this as *mut __variant_detail___move_constructor_0d429<__traits_i32_string, __base_1_i32_string>);
    }
}

impl __assignment___traits_i32_string {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_41a77(p1: in_place_index_t<0>) -> Self {
        Self { base: __variant_detail___copy_constructor_f4995::<__traits_i32_string, __base_1_i32_string>::__variant_detail_new_in_place_index_t_0_bbc74(p1), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_i32_ref(p1: in_place_index_t<0>, p2: i32) -> Self {
        Self { base: __variant_detail___copy_constructor_f4995::<__traits_i32_string, __base_1_i32_string>::new_in_place_index_t_0_i32_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_i8_ptr_ref(this: *mut Self, p1: in_place_index_t<1>, p2: *const i8) {
        __variant_detail___copy_constructor_f4995::<__traits_i32_string, __base_1_i32_string>::ctor_in_place_index_t_1_i8_ptr_ref(this as *mut __variant_detail___copy_constructor_f4995<__traits_i32_string, __base_1_i32_string>, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_fea10(this: *mut Self) {
        __variant_detail___copy_constructor_f4995::<__traits_i32_string, __base_1_i32_string>::__variant_detail_dtor_b8f57(this as *mut __variant_detail___copy_constructor_f4995<__traits_i32_string, __base_1_i32_string>);
    }

    #[inline]
    pub unsafe fn __emplace_0_i32_ref(this: *mut Self, __args: *mut i32) -> *mut i32 {
        __variant_detail___dtor_ec50d::<__traits_i32_string, __base_1_i32_string>::__variant_detail___destroy_1f6c4(
            &raw mut (*this).base.base.base.base,
        );
        __construct_at_a22f(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, *__args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_88bf(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_string(this: *mut Self, __args: *mut basic_string<i8>) -> *mut basic_string<i8> {
        __variant_detail___dtor_ec50d::<__traits_i32_string, __base_1_i32_string>::__variant_detail___destroy_1f6c4(
            &raw mut (*this).base.base.base.base,
        );
        __construct_at_5e3b(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, __args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_00c9(this)).__value
    }

    #[inline]
    pub unsafe fn __assign_alt_0_i32_i32_ref(this: *mut Self, __a: *mut __alt<0, i32>, __arg: *mut i32) {
        if __base_1_i32_string::__variant_detail_index_const_ed213(&raw const (*this).base.base.base.base.base) == 0 {
            (*__a).__value = *__arg;
        } else {
            Self::__emplace_0_i32_ref(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_1_string_const_i8_ptr(this: *mut Self, __a: *mut __alt_1_string, __arg: *const i8) {
        if __base_1_i32_string::__variant_detail_index_const_ed213(&raw const (*this).base.base.base.base.base) == 1 {
            <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*__a).__value, __arg);
        } else {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), __arg, rt::zeroed!(allocator<i8>));
                Self::__emplace_1_string(this, t_1.live());
            }
        }
    }
}

impl __move_assignment___traits_i32_string_1 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_485a1(p1: in_place_index_t<0>) -> Self {
        Self {
            base: __assignment___traits_i32_string::__variant_detail_new_in_place_index_t_0_41a77(p1),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_i32_ref_63763(p1: in_place_index_t<0>, p2: i32) -> Self {
        Self { base: __assignment___traits_i32_string::new_i32_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_i8_ptr_ref(this: *mut Self, p1: in_place_index_t<1>, p2: *const i8) {
        __assignment___traits_i32_string::ctor_in_place_index_t_1_i8_ptr_ref(
            this as *mut __assignment___traits_i32_string,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_cb178(this: *mut Self) {
        __assignment___traits_i32_string::__variant_detail_dtor_fea10(this as *mut __assignment___traits_i32_string);
    }
}

impl __copy_assignment___traits_i32_string_1 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_531c8(p1: in_place_index_t<0>) -> Self {
        Self {
            base: __move_assignment___traits_i32_string_1::__variant_detail_new_in_place_index_t_0_485a1(p1),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_i32_ref_1846e(p1: in_place_index_t<0>, p2: i32) -> Self {
        Self {
            base: __move_assignment___traits_i32_string_1::__variant_detail_new_in_place_index_t_0_i32_ref_63763(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_i8_ptr_ref(this: *mut Self, p1: in_place_index_t<1>, p2: *const i8) {
        __move_assignment___traits_i32_string_1::ctor_in_place_index_t_1_i8_ptr_ref(
            this as *mut __move_assignment___traits_i32_string_1,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_76a7c(this: *mut Self) {
        __move_assignment___traits_i32_string_1::__variant_detail_dtor_cb178(
            this as *mut __move_assignment___traits_i32_string_1,
        );
    }
}

impl __impl_i32_string {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self {
        Self {
            base: __copy_assignment___traits_i32_string_1::__variant_detail_new_in_place_index_t_0_531c8(p1),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_i32_ref_f92ac(p1: in_place_index_t<0>, p2: i32) -> Self {
        Self {
            base: __copy_assignment___traits_i32_string_1::__variant_detail_new_in_place_index_t_0_i32_ref_1846e(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t<1>, p2: *const i8) {
        __copy_assignment___traits_i32_string_1::ctor_in_place_index_t_1_i8_ptr_ref(
            this as *mut __copy_assignment___traits_i32_string_1,
            p1,
            p2,
        );
        // get in_place_index_t constructor & friends
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_2aaae(this: *mut Self) {
        __copy_assignment___traits_i32_string_1::__variant_detail_dtor_76a7c(
            this as *mut __copy_assignment___traits_i32_string_1,
        );
    }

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

impl rt::Destroy for variant_i32_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut variant_i32_string) { variant_i32_string::__Cr_dtor_2dac4(this) }
}

impl variant_i32_string {
    #[inline]
    pub unsafe fn new_i32_0() -> Self {
        Self { __impl_: __impl_i32_string::new(in_place_index_0), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_const_i8_ptr_0_0_0_string_1_0(this: *mut Self, __arg: *const i8) {
        __impl_i32_string::ctor(&raw mut (*this).__impl_, in_place_index_1, __arg);
    }

    #[inline]
    pub unsafe fn new_i32_ref_0_0_0_i32_0_0(__arg: i32) -> Self {
        Self {
            __impl_: __impl_i32_string::__variant_detail_new_in_place_index_t_0_i32_ref_f92ac(in_place_index_0, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2dac4(this: *mut Self) {
        __impl_i32_string::__variant_detail_dtor_2aaae(&raw mut (*this).__impl_);
    }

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
}

impl __convert_to_bool<__Cr_equal_to_ba65a> {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_i32_ref_i32_ref_i32_ref_const_1453_ab119(self, __t1: i32, __t2: i32) -> bool {
        __Cr_equal_to_ba65a { _empty: 0 }.__Cr_call_T_T_const_311_a2ee9(__t1, __t2)
    }

    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_string_ref_string_ref_const_1453_c8b2b(
        self,
        __t1: *const basic_string<i8>,
        __t2: *const basic_string<i8>,
    ) -> bool {
        __Cr_equal_to_ba65a { _empty: 0 }.call_string_ref_string_ref(__t1, __t2)
    }
}

impl __convert_to_bool<not_equal_to> {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_i32_ref_i32_ref_i32_ref_const_1453_b8480(self, __t1: i32, __t2: i32) -> bool {
        not_equal_to { _empty: 0 }.call_i32_ref_i32_ref(__t1, __t2)
    }

    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_string_ref_string_ref_const_1453_0ef40(
        self,
        __t1: *const basic_string<i8>,
        __t2: *const basic_string<i8>,
    ) -> bool {
        not_equal_to { _empty: 0 }.call_string_ref_string_ref(__t1, __t2)
    }
}

#[inline]
pub unsafe fn op_eq_i32_string(__lhs: *const variant_i32_string, __rhs: *const variant_i32_string) -> bool {
    if variant_i32_string::__Cr_index_const_79791(__lhs) != variant_i32_string::__Cr_index_const_79791(__rhs) {
        return false;
    }
    if variant_i32_string::__Cr_valueless_by_exception_const_8dcfd(__lhs) {
        return true;
    }
    __visitation___variant::__visit_value_at_92e3(
        variant_i32_string::__Cr_index_const_79791(__lhs),
        &mut __convert_to_bool::<__Cr_equal_to_ba65a> { _empty: 0, _of: std::marker::PhantomData },
        __lhs,
        __rhs,
    )
}

#[inline]
pub unsafe fn op_ne_i32_string(__lhs: *const variant_i32_string, __rhs: *const variant_i32_string) -> bool {
    if variant_i32_string::__Cr_index_const_79791(__lhs) != variant_i32_string::__Cr_index_const_79791(__rhs) {
        return true;
    }
    if variant_i32_string::__Cr_valueless_by_exception_const_8dcfd(__lhs) {
        return false;
    }
    __visitation___variant::__visit_value_at_dc8d(
        variant_i32_string::__Cr_index_const_79791(__lhs),
        &mut __convert_to_bool::<not_equal_to> { _empty: 0, _of: std::marker::PhantomData },
        __lhs,
        __rhs,
    )
}

#[inline]
pub unsafe fn visit_Lambda_b4e7(__visitor: *mut op_shl_Lambda, __vs: *const variant_i32_string) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = variant_i32_string::__Cr_index_const_79791(__vs);
    match on_1 {
        0 => {
            // New line required
            __invoke_Lambda_i32_ref(__visitor, (*__access___variant::__get_alt_0_variant_i32_string_ref(__vs)).__value);
        }
        1 => {
            // New line required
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
