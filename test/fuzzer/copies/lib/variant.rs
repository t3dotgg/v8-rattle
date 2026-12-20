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

use crate::lib::functional::{EqualToVoid, not_equal_to};
use crate::lib::memory::{__construct_at_ptr_ptr_3, allocator};
use crate::lib::string::basic_string;
use crate::lib::type_traits::{__invoke, __invoke_13};
use crate::lib::utility::{IN_PLACE, in_place_index_t, in_place_t};
use crate::lib::variant::{
    AccessBase, AltStringBasicString1, AssignmentI32String, BaseI32Available, CopyAssignmentString, DestroyClosure,
    Farray2, Farray2_2, Farray2_3, ImplI32String, TraitsI32String, UnionI32String, UnionStringBasicString1,
    VariantString, VisitationBase, VisitationVariant, __alt, __base_dispatcher, __base_dispatcher_2, __convert_to_bool,
    __dtor, __throw_bad_variant_access, __value_visitor, __variant,
};
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1};
use crate::test_::fuzzer::wasm::deopt::PrintI32Closure;

impl __base_dispatcher<0> {
    #[inline]
    pub unsafe fn __dispatch_void_equal_to___convert_to_bool___value_visitor_move_0(
        __f: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        __vs: *const BaseI32Available,
        __vs_3: *const BaseI32Available,
    ) -> bool {
        __invoke_13::<
            __value_visitor<__convert_to_bool<EqualToVoid>>,
            __alt<0, i32>,
            __alt<0, i32>,
            bool,
            *const __alt<0, i32>,
            *const __alt<0, i32>,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            __f,
            *AccessBase::__get_alt_base_0_3::<i32, basic_string<i8>, UnionI32String>(__vs),
            *AccessBase::__get_alt_base_0_3::<i32, basic_string<i8>, UnionI32String>(__vs_3),
        )
    }

    #[inline]
    pub unsafe fn __dispatch_void_not_equal_to___convert_to_bool___value_visitor_move(
        __f: *mut __value_visitor<__convert_to_bool<not_equal_to>>,
        __vs: *const BaseI32Available,
        __vs_3: *const BaseI32Available,
    ) -> bool {
        __invoke_13::<
            __value_visitor<__convert_to_bool<not_equal_to>>,
            __alt<0, i32>,
            __alt<0, i32>,
            bool,
            *const __alt<0, i32>,
            *const __alt<0, i32>,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            __f,
            *AccessBase::__get_alt_base_0_3::<i32, basic_string<i8>, UnionI32String>(__vs),
            *AccessBase::__get_alt_base_0_3::<i32, basic_string<i8>, UnionI32String>(__vs_3),
        )
    }
}

impl __base_dispatcher_2<0> {
    #[inline]
    pub unsafe fn __dispatch_0_base_ref_5(__f: *mut DestroyClosure<TraitsI32String>, __vs: *mut BaseI32Available) {}
}

impl __base_dispatcher<1> {
    #[inline]
    pub unsafe fn __dispatch_void_equal_to___convert_to_bool___value_visitor_move_1(
        __f: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        __vs: *const BaseI32Available,
        __vs_3: *const BaseI32Available,
    ) -> bool {
        __invoke_13::<
            __value_visitor<__convert_to_bool<EqualToVoid>>,
            *const AltStringBasicString1,
            *const AltStringBasicString1,
            bool,
            *const AltStringBasicString1,
            *const AltStringBasicString1,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            __f,
            AccessBase::__get_alt_base_1_3::<i32, basic_string<i8>, UnionI32String>(__vs),
            AccessBase::__get_alt_base_1_3::<i32, basic_string<i8>, UnionI32String>(__vs_3),
        )
    }

    #[inline]
    pub unsafe fn __dispatch_void_not_equal_to___convert_to_bool___value_visitor_move(
        __f: *mut __value_visitor<__convert_to_bool<not_equal_to>>,
        __vs: *const BaseI32Available,
        __vs_3: *const BaseI32Available,
    ) -> bool {
        __invoke_13::<
            __value_visitor<__convert_to_bool<not_equal_to>>,
            *const AltStringBasicString1,
            *const AltStringBasicString1,
            bool,
            *const AltStringBasicString1,
            *const AltStringBasicString1,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            __f,
            AccessBase::__get_alt_base_1_3::<i32, basic_string<i8>, UnionI32String>(__vs),
            AccessBase::__get_alt_base_1_3::<i32, basic_string<i8>, UnionI32String>(__vs_3),
        )
    }
}

impl __base_dispatcher_2<1> {
    #[inline]
    pub unsafe fn __dispatch_1_base_ref_5(__f: *mut DestroyClosure<TraitsI32String>, __vs: *mut BaseI32Available) {
        __invoke::<DestroyClosure<TraitsI32String>, *mut AltStringBasicString1, AltStringBasicString1, 0, 0, ()>(
            __f,
            AccessBase::__get_alt_1_3::<i32, basic_string<i8>, UnionI32String, *mut UnionI32String>(__vs),
        );
    }
}

impl VisitationBase {
    #[inline]
    pub unsafe fn __visit_alt_at_i32_void_equal_to___convert_to_bool___value_visitor(
        __index: usize,
        __visitor: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        __vs: *const ImplI32String,
        __vs_4: *const ImplI32String,
    ) -> bool {
        rt::known(*Farray2::index(VISIT_ALT_AT_FDIAGONAL_VOID_EQUAL_TO_CONVERT_TO_BOOL_VALUE_VISITOR.p(), __index))(
            __visitor,
            BaseI32Available::__as_base_const(&raw const (*__vs).base.base.base.base.base.base.base.base),
            BaseI32Available::__as_base_const(&raw const (*__vs_4).base.base.base.base.base.base.base.base),
        )
    }

    #[inline]
    pub unsafe fn __visit_alt_at_i32_void_not_equal_to___convert_to_bool___value_visitor(
        __index: usize,
        __visitor: *mut __value_visitor<__convert_to_bool<not_equal_to>>,
        __vs: *const ImplI32String,
        __vs_4: *const ImplI32String,
    ) -> bool {
        rt::known(*Farray2_2::index(
            VISIT_ALT_AT_FDIAGONAL_VOID_NOT_EQUAL_TO_CONVERT_TO_BOOL_VALUE_VISITOR.p(),
            __index,
        ))(
            __visitor,
            BaseI32Available::__as_base_const(&raw const (*__vs).base.base.base.base.base.base.base.base),
            BaseI32Available::__as_base_const(&raw const (*__vs_4).base.base.base.base.base.base.base.base),
        )
    }
}

pub static VISIT_ALT_AT_FDIAGONAL_VOID_NOT_EQUAL_TO_CONVERT_TO_BOOL_VALUE_VISITOR: rt::Const<Farray2_2> =
    rt::Const::new(Farray2_2 {
        __buf: [
            Some(
                __base_dispatcher::<0>::__dispatch_void_not_equal_to___convert_to_bool___value_visitor_move
                    as unsafe fn(
                        *mut __value_visitor<__convert_to_bool<not_equal_to>>,
                        *const BaseI32Available,
                        *const BaseI32Available,
                    ) -> bool,
            ),
            Some(
                __base_dispatcher::<1>::__dispatch_void_not_equal_to___convert_to_bool___value_visitor_move
                    as unsafe fn(
                        *mut __value_visitor<__convert_to_bool<not_equal_to>>,
                        *const BaseI32Available,
                        *const BaseI32Available,
                    ) -> bool,
            ),
        ],
    });

pub static VISIT_ALT_AT_FDIAGONAL_VOID_EQUAL_TO_CONVERT_TO_BOOL_VALUE_VISITOR: rt::Const<Farray2> =
    rt::Const::new(Farray2 {
        __buf: [
            Some(
                __base_dispatcher::<0>::__dispatch_void_equal_to___convert_to_bool___value_visitor_move_0
                    as unsafe fn(
                        *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
                        *const BaseI32Available,
                        *const BaseI32Available,
                    ) -> bool,
            ),
            Some(
                __base_dispatcher::<1>::__dispatch_void_equal_to___convert_to_bool___value_visitor_move_1
                    as unsafe fn(
                        *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
                        *const BaseI32Available,
                        *const BaseI32Available,
                    ) -> bool,
            ),
        ],
    });

impl VisitationBase {
    #[inline]
    pub unsafe fn __visit_alt_i32(
        __visitor: *mut DestroyClosure<TraitsI32String>,
        __vs: *mut __dtor<TraitsI32String, BaseI32Available>,
    ) {
        rt::known(*Self::__at::<TraitsI32String, BaseI32Available, 2>(
            VISIT_ALT_FMATRIX.p(),
            BaseI32Available::index(__vs as *const BaseI32Available),
        ))(__visitor, BaseI32Available::__as_base(__vs as *mut BaseI32Available));
    }
}

pub static VISIT_ALT_FMATRIX: rt::Const<Farray2_3> = rt::Const::new(Farray2_3 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_0_base_ref_5
                as unsafe fn(*mut DestroyClosure<TraitsI32String>, *mut BaseI32Available),
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_1_base_ref_5
                as unsafe fn(*mut DestroyClosure<TraitsI32String>, *mut BaseI32Available),
        ),
    ],
});

impl __alt<0, i32> {
    #[inline]
    pub unsafe fn from_0(p1: in_place_t) -> Self { Self { __value: 0 } }
}

impl AltStringBasicString1 {
    #[inline]
    pub unsafe fn construct_str(this: *mut Self, p1: in_place_t, __args: *const i8) {
        <basic_string<i8>>::construct_with_s(&raw mut (*this).__value, __args, rt::zeroed!(allocator<i8>));
    }
}

impl UnionI32String {
    #[inline]
    pub unsafe fn construct_str(this: *mut Self, p1: in_place_index_t<1>, __args: *const i8) {
        UnionStringBasicString1::construct_str(&raw mut (*this).__tail, IN_PLACE_INDEX_0, __args);
    }

    #[inline]
    pub unsafe fn construct_string(this: *mut Self, p1: in_place_index_t<1>, __args: *mut basic_string<i8>) {
        UnionStringBasicString1::construct::<*mut basic_string<i8>>(&raw mut (*this).__tail, IN_PLACE_INDEX_0, __args);
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self {
        let mut this = Self { __tail: rt::room!(UnionStringBasicString1), _of: std::marker::PhantomData };
        *this.__head() = __alt::<0, i32>::from_0(IN_PLACE);
        this
    }

    #[inline]
    pub unsafe fn with_args(p1: in_place_index_t<0>, __args: i32) -> Self {
        let mut this = Self { __tail: rt::room!(UnionStringBasicString1), _of: std::marker::PhantomData };
        *this.__head() = __alt::<0, i32>::new(IN_PLACE, __args);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl UnionStringBasicString1 {
    #[inline]
    pub unsafe fn construct_str(this: *mut Self, p1: in_place_index_t<0>, __args: *const i8) {
        AltStringBasicString1::construct_str(&raw mut (*this).__head, IN_PLACE, __args);
    }
}

impl BaseI32Available {
    #[inline]
    pub unsafe fn from_in_place_index_t_string(p1: in_place_index_t<0>) -> Self {
        Self { __data: UnionI32String::new(IN_PLACE_INDEX_0), __index: 0, _of: std::marker::PhantomData }
    }
}

impl AssignmentI32String {
    #[inline]
    pub unsafe fn __emplace_i32(this: *mut Self, __args: *mut i32) -> *mut i32 {
        __dtor::<TraitsI32String, BaseI32Available>::__destroy_3(&raw mut (*this).base.base.base.base);
        __construct_at_ptr_ptr_3::<UnionI32String, in_place_index_t<0>, i32, *mut i32>(
            &raw mut (*this).base.base.base.base.base.__data,
            IN_PLACE_INDEX_0,
            *__args,
        );
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*AccessBase::__get_alt_traits___assignment_ref_0_4::<i32, basic_string<i8>, UnionI32String>(this))
            .__value
    }

    #[inline]
    pub unsafe fn __assign_alt_string(this: *mut Self, __a: *mut AltStringBasicString1, __arg: *const i8) {
        if BaseI32Available::index(&raw const (*this).base.base.base.base.base) == 1 {
            <basic_string<i8>>::assign_str_2(&raw mut (*__a).__value, __arg);
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), __arg, rt::zeroed!(allocator<i8>));
                Self::__emplace_1_2(this, t.live());
            }
        }
    }
}

impl ImplI32String {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self {
        Self { base: CopyAssignmentString::new(p1), _of: std::marker::PhantomData }
    }
}

impl VariantString {
    #[inline]
    pub unsafe fn new() -> Self { Self { __impl: ImplI32String::new(IN_PLACE_INDEX_0), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __arg: *const i8) {
        ImplI32String::construct::<1, *const i8, *const i8>(&raw mut (*this).__impl, IN_PLACE_INDEX_1, __arg);
    }
}

impl __convert_to_bool<EqualToVoid> {
    #[inline]
    pub unsafe fn call_i32(self, __t1: i32, __t2: i32) -> bool { EqualToVoid { _empty: 0 }.call_i32(__t1, __t2) }

    #[inline]
    pub unsafe fn call_string(self, __t1: *const basic_string<i8>, __t2: *const basic_string<i8>) -> bool {
        EqualToVoid { _empty: 0 }.call_string::<basic_string<i8>>(__t1, __t2)
    }
}

impl __convert_to_bool<not_equal_to> {
    #[inline]
    pub unsafe fn call_i32(self, __t1: i32, __t2: i32) -> bool { not_equal_to { _empty: 0 }.call_i32(__t1, __t2) }

    #[inline]
    pub unsafe fn call_string(self, __t1: *const basic_string<i8>, __t2: *const basic_string<i8>) -> bool {
        not_equal_to { _empty: 0 }.call_string(__t1, __t2)
    }
}

#[inline]
pub unsafe fn eq(__lhs: *const VariantString, __rhs: *const VariantString) -> bool {
    if VariantString::index(__lhs) != VariantString::index(__rhs) {
        return false;
    }
    if VariantString::valueless_by_exception(__lhs) {
        return true;
    }
    VisitationVariant::__visit_value_at::<EqualToVoid, VariantString>(
        VariantString::index(__lhs),
        &mut __convert_to_bool::<EqualToVoid> { _empty: 0, _of: std::marker::PhantomData },
        __lhs,
        __rhs,
    )
}

#[inline]
pub unsafe fn ne(__lhs: *const VariantString, __rhs: *const VariantString) -> bool {
    if VariantString::index(__lhs) != VariantString::index(__rhs) {
        return true;
    }
    if VariantString::valueless_by_exception(__lhs) {
        return false;
    }
    VisitationVariant::__visit_value_at::<not_equal_to, VariantString>(
        VariantString::index(__lhs),
        &mut __convert_to_bool::<not_equal_to> { _empty: 0, _of: std::marker::PhantomData },
        __lhs,
        __rhs,
    )
}

#[inline]
pub unsafe fn visit(__visitor: *mut PrintI32Closure, __vs: *const VariantString) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = VariantString::index(__vs);
    match on {
        0 => {
            // New line required
            __invoke::<PrintI32Closure, i32, *const i32, 0, 0, ()>(
                __visitor,
                (*__variant::__get_alt_variant_4::<i32, basic_string<i8>, UnionI32String, 0, i32>(__vs)).__value,
            );
        }
        1 => {
            // New line required
            __invoke::<PrintI32Closure, *const basic_string<i8>, *const basic_string<i8>, 0, 0, ()>(
                __visitor,
                &raw const (*__variant::__get_alt_variant_4::<
                    i32,
                    basic_string<i8>,
                    UnionI32String,
                    1,
                    basic_string<i8>,
                >(__vs))
                .__value,
            );
        }
        _ => {
            match on {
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
