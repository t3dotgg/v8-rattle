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

use std::marker::PhantomData;
use crate::lib::functional::{EqualToVoid, not_equal_to};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::type_traits::__invoke_print_i32_closure;
use crate::lib::utility::{IN_PLACE, in_place_index_t, in_place_t};
use crate::lib::variant::{
    AssignmentString, CopyAssignmentI8I32, DestroyClosure, UnionAvailable_3, UnionI32Available, VariantI8I32,
    VisitationBase, VisitationVariant, __alt, __base, __base_dispatcher, __base_dispatcher_2, __convert_to_bool,
    __dtor, __farray_2, __farray_2_2, __farray_2_3, __impl, __throw_bad_variant_access, __traits_2, __value_visitor,
    __variant,
};
use crate::test_::fuzzer::wasm::deopt::PrintI32Closure;
use rt::{Place as _, Ptr, Text as _};

impl __base_dispatcher_2<0> {
    pub unsafe fn __dispatch_plain_void_equal_to_0(
        p0: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        p1: *const __base<UnionI32Available>,
        p2: *const __base<UnionI32Available>,
    ) -> bool {
        Self::__dispatch_convert_to_bool___value_visitor_move::<EqualToVoid, UnionI32Available, i32>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    pub unsafe fn __dispatch_plain_void_not_equal_to(
        p0: *mut __value_visitor<__convert_to_bool<not_equal_to>>,
        p1: *const __base<UnionI32Available>,
        p2: *const __base<UnionI32Available>,
    ) -> bool {
        Self::__dispatch_convert_to_bool___value_visitor_move::<not_equal_to, UnionI32Available, i32>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }
}

impl __base_dispatcher<0> {
    pub unsafe fn __dispatch_plain_0_ref_5(
        p0: *mut DestroyClosure<__traits_2<i32, string>>,
        p1: *mut __base<UnionI32Available>,
    ) {
        Self::__dispatch_base_ref::<__traits_2<i32, string>, UnionI32Available>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl __base_dispatcher_2<1> {
    pub unsafe fn __dispatch_plain_void_equal_to_1(
        p0: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        p1: *const __base<UnionI32Available>,
        p2: *const __base<UnionI32Available>,
    ) -> bool {
        Self::__dispatch_convert_to_bool___value_visitor_move_2::<EqualToVoid>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn __dispatch_plain_void_not_equal_to(
        p0: *mut __value_visitor<__convert_to_bool<not_equal_to>>,
        p1: *const __base<UnionI32Available>,
        p2: *const __base<UnionI32Available>,
    ) -> bool {
        Self::__dispatch_convert_to_bool___value_visitor_move_2::<not_equal_to>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }
}

impl __base_dispatcher<1> {
    pub unsafe fn __dispatch_plain_1_ref_5(
        p0: *mut DestroyClosure<__traits_2<i32, string>>,
        p1: *mut __base<UnionI32Available>,
    ) {
        Self::__dispatch::<
            DestroyClosure<__traits_2<i32, string>>,
            UnionI32Available,
            string,
            Ptr<__alt<1, string>>,
            (),
            Ptr<__base<UnionI32Available>>,
            Ptr<UnionI32Available>,
            Ptr<UnionAvailable_3<1, string, 2>>,
        >(Ptr::new(p0), Ptr::new(p1))
    }
}

impl VisitationBase {
    #[inline]
    pub unsafe fn __visit_alt_at_i32_equal_to(
        __index: usize,
        __visitor: Ptr<__value_visitor<__convert_to_bool<EqualToVoid>>>,
        __vs: Ptr<__impl<CopyAssignmentI8I32>>,
        __vs_2: Ptr<__impl<CopyAssignmentI8I32>>,
    ) -> bool {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_EQUAL_TO.p().index(__index))(
            __visitor.raw(),
            __base::<UnionI32Available>::__as_base(&*__vs).raw(),
            __base::<UnionI32Available>::__as_base(&*__vs_2).raw(),
        )
    }

    #[inline]
    pub unsafe fn __visit_alt_at_i32_not_equal_to(
        __index: usize,
        __visitor: Ptr<__value_visitor<__convert_to_bool<not_equal_to>>>,
        __vs: Ptr<__impl<CopyAssignmentI8I32>>,
        __vs_2: Ptr<__impl<CopyAssignmentI8I32>>,
    ) -> bool {
        rt::known(*VISIT_ALT_AT_FDIAGONAL_NOT_EQUAL_TO.p().index(__index))(
            __visitor.raw(),
            __base::<UnionI32Available>::__as_base(&*__vs).raw(),
            __base::<UnionI32Available>::__as_base(&*__vs_2).raw(),
        )
    }
}

pub static VISIT_ALT_AT_FDIAGONAL_NOT_EQUAL_TO: rt::Const<__farray_2_2> = rt::Const::new(__farray_2_2 {
    __buf: [
        Some(__base_dispatcher_2::<0>::__dispatch_plain_void_not_equal_to),
        Some(__base_dispatcher_2::<1>::__dispatch_plain_void_not_equal_to),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_EQUAL_TO: rt::Const<__farray_2> = rt::Const::new(__farray_2 {
    __buf: [
        Some(__base_dispatcher_2::<0>::__dispatch_plain_void_equal_to_0),
        Some(__base_dispatcher_2::<1>::__dispatch_plain_void_equal_to_1),
    ],
});

impl VisitationBase {
    #[inline]
    pub unsafe fn __visit_alt_i32(
        __visitor: Ptr<DestroyClosure<__traits_2<i32, string>>>,
        __vs: Ptr<__dtor<__traits_2<i32, string>, UnionI32Available>>,
    ) {
        rt::known(*Self::__at::<2, __traits_2<i32, string>, UnionI32Available>(VISIT_ALT_FMATRIX.p(), __vs.index()))(
            __visitor.raw(),
            __vs.__as_base_mut().raw(),
        );
    }
}

pub static VISIT_ALT_FMATRIX: rt::Const<__farray_2_3> = rt::Const::new(__farray_2_3 {
    __buf: [
        Some(__base_dispatcher::<0>::__dispatch_plain_0_ref_5),
        Some(__base_dispatcher::<1>::__dispatch_plain_1_ref_5),
    ],
});

impl __alt<0, i32> {
    #[inline]
    pub unsafe fn from_0(p1: in_place_t) -> Self { Self { __value: 0 } }
}

impl __alt<1, string> {
    #[inline]
    pub unsafe fn new_str(p1: in_place_t, __args: Ptr<i8>) -> Self {
        Self { __value: string::with_value(__args, rt::zeroed!(allocator<i8>)) }
    }
}

impl UnionAvailable_3<1, string, 2> {
    #[inline]
    pub unsafe fn with_args_str(p1: in_place_index_t<0>, __args: Ptr<i8>) -> Self {
        Self { __head: __alt::<1, string>::new_str(IN_PLACE, __args) }
    }
}

impl AssignmentString {
    #[inline]
    pub unsafe fn __assign_alt_string(&self, __a: Ptr<__alt<1, string>>, __arg: Ptr<i8>) {
        if __base::<UnionI32Available>::index(self) == 1 {
            __a.__value.assign_str_2(__arg);
        } else {
            self.__emplace::<string, _, Ptr<UnionAvailable_3<1, string, 2>>>(Ptr::to(
                &mut rt::scoped(string::with_value(__arg, rt::zeroed!(allocator<i8>))).0,
            ));
        }
    }
}

#[inline]
pub unsafe fn eq(__lhs: Ptr<VariantI8I32>, __rhs: Ptr<VariantI8I32>) -> bool {
    if __lhs.index() != __rhs.index() {
        return false;
    }
    if __lhs.valueless_by_exception() {
        return true;
    }
    VisitationVariant::__visit_value_at(
        __lhs.index(),
        Ptr::to(&mut __convert_to_bool::<EqualToVoid> { _empty: 0, _of: PhantomData }),
        __lhs,
        __rhs,
    )
}

#[inline]
pub unsafe fn ne(__lhs: Ptr<VariantI8I32>, __rhs: Ptr<VariantI8I32>) -> bool {
    if __lhs.index() != __rhs.index() {
        return true;
    }
    if __lhs.valueless_by_exception() {
        return false;
    }
    VisitationVariant::__visit_value_at(
        __lhs.index(),
        Ptr::to(&mut __convert_to_bool::<not_equal_to> { _empty: 0, _of: PhantomData }),
        __lhs,
        __rhs,
    )
}

#[inline]
pub unsafe fn visit(__visitor: Ptr<PrintI32Closure>, __vs: Ptr<VariantI8I32>) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = __vs.index();
    match on {
        0 => {
            // New line required
            __invoke_print_i32_closure(__visitor, __variant::__get_alt::<0, _, _, i32, _>(__vs).__value);
        }
        1 => {
            // New line required
            __invoke_print_i32_closure::<_, string>(
                __visitor,
                __variant::__get_alt::<1, _, _, string, Ptr<UnionAvailable_3<1, string, 2>>>(__vs).__value.p(),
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
            __throw_bad_variant_access(c"std::visit: variant is valueless".p());
        }
    }
}
