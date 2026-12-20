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
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::type_traits::{__invoke, __invoke_13};
use crate::lib::utility::{IN_PLACE, in_place_index_t, in_place_t};
use crate::lib::variant::{
    AccessBase, AssignmentString, CopyAssignmentI8I32, CtorString, DestroyClosure, MoveAssignmentI8I32,
    UnionAvailable_4, UnionI32Available, VariantI8I32, VisitationBase, VisitationVariant, __alt, __base,
    __base_dispatcher, __base_dispatcher_2, __convert_to_bool, __copy_constructor, __dtor, __farray_2, __farray_2_2,
    __farray_2_3, __impl, __move_constructor, __throw_bad_variant_access, __traits_2, __value_visitor, __variant,
};
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1};
use crate::test_::fuzzer::wasm::deopt::PrintI32Closure;

impl __base_dispatcher_2<0> {
    #[inline]
    pub unsafe fn __dispatch_void_equal_to_0(
        __f: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        __vs: *const __base<UnionI32Available>,
        __vs_2: *const __base<UnionI32Available>,
    ) -> bool {
        __invoke_13::<
            __value_visitor<__convert_to_bool<EqualToVoid>>,
            __alt<0, i32>,
            __alt<0, i32>,
            bool,
            *const __alt<0, i32>,
            *const __alt<0, i32>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >(
            __f,
            *AccessBase::__get_alt_base_0::<UnionI32Available, i32>(__vs),
            *AccessBase::__get_alt_base_0::<UnionI32Available, i32>(__vs_2),
        )
    }

    #[inline]
    pub unsafe fn __dispatch_void_not_equal_to(
        __f: *mut __value_visitor<__convert_to_bool<not_equal_to>>,
        __vs: *const __base<UnionI32Available>,
        __vs_2: *const __base<UnionI32Available>,
    ) -> bool {
        __invoke_13::<
            __value_visitor<__convert_to_bool<not_equal_to>>,
            __alt<0, i32>,
            __alt<0, i32>,
            bool,
            *const __alt<0, i32>,
            *const __alt<0, i32>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >(
            __f,
            *AccessBase::__get_alt_base_0::<UnionI32Available, i32>(__vs),
            *AccessBase::__get_alt_base_0::<UnionI32Available, i32>(__vs_2),
        )
    }
}

impl __base_dispatcher<0> {
    #[inline]
    pub unsafe fn __dispatch_0_ref_5(
        __f: *mut DestroyClosure<__traits_2<i32, string>>,
        __vs: *mut __base<UnionI32Available>,
    ) {
    }
}

impl __base_dispatcher_2<1> {
    #[inline]
    pub unsafe fn __dispatch_void_equal_to_1(
        __f: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        __vs: *const __base<UnionI32Available>,
        __vs_2: *const __base<UnionI32Available>,
    ) -> bool {
        __invoke_13::<
            __value_visitor<__convert_to_bool<EqualToVoid>>,
            *const __alt<1, string>,
            *const __alt<1, string>,
            bool,
            *const __alt<1, string>,
            *const __alt<1, string>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_base_1::<UnionI32Available, string>(__vs),
            AccessBase::__get_alt_base_1::<UnionI32Available, string>(__vs_2),
        )
    }

    #[inline]
    pub unsafe fn __dispatch_void_not_equal_to(
        __f: *mut __value_visitor<__convert_to_bool<not_equal_to>>,
        __vs: *const __base<UnionI32Available>,
        __vs_2: *const __base<UnionI32Available>,
    ) -> bool {
        __invoke_13::<
            __value_visitor<__convert_to_bool<not_equal_to>>,
            *const __alt<1, string>,
            *const __alt<1, string>,
            bool,
            *const __alt<1, string>,
            *const __alt<1, string>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >(
            __f,
            AccessBase::__get_alt_base_1::<UnionI32Available, string>(__vs),
            AccessBase::__get_alt_base_1::<UnionI32Available, string>(__vs_2),
        )
    }
}

impl __base_dispatcher<1> {
    #[inline]
    pub unsafe fn __dispatch_1_ref_5(
        __f: *mut DestroyClosure<__traits_2<i32, string>>,
        __vs: *mut __base<UnionI32Available>,
    ) {
        __invoke::<DestroyClosure<__traits_2<i32, string>>, *mut __alt<1, string>, __alt<1, string>, 0, (), 0, 0, 0>(
            __f,
            AccessBase::__get_alt_1::<
                UnionI32Available,
                string,
                *mut UnionI32Available,
                *mut UnionAvailable_4<1, string, 2>,
            >(__vs),
        );
    }
}

impl VisitationBase {
    #[inline]
    pub unsafe fn __visit_alt_at_i32_equal_to(
        __index: usize,
        __visitor: *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
        __vs: *const __impl<CopyAssignmentI8I32>,
        __vs_2: *const __impl<CopyAssignmentI8I32>,
    ) -> bool {
        rt::known(*__farray_2::index(VISIT_ALT_AT_FDIAGONAL_EQUAL_TO.p(), __index))(
            __visitor,
            __base::<UnionI32Available>::__as_base(&raw const (*__vs).base.base.base.base.base.base.base.base),
            __base::<UnionI32Available>::__as_base(&raw const (*__vs_2).base.base.base.base.base.base.base.base),
        )
    }

    #[inline]
    pub unsafe fn __visit_alt_at_i32_not_equal_to(
        __index: usize,
        __visitor: *mut __value_visitor<__convert_to_bool<not_equal_to>>,
        __vs: *const __impl<CopyAssignmentI8I32>,
        __vs_2: *const __impl<CopyAssignmentI8I32>,
    ) -> bool {
        rt::known(*__farray_2_2::index(VISIT_ALT_AT_FDIAGONAL_NOT_EQUAL_TO.p(), __index))(
            __visitor,
            __base::<UnionI32Available>::__as_base(&raw const (*__vs).base.base.base.base.base.base.base.base),
            __base::<UnionI32Available>::__as_base(&raw const (*__vs_2).base.base.base.base.base.base.base.base),
        )
    }
}

pub static VISIT_ALT_AT_FDIAGONAL_NOT_EQUAL_TO: rt::Const<__farray_2_2> = rt::Const::new(__farray_2_2 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_void_not_equal_to
                as unsafe fn(
                    *mut __value_visitor<__convert_to_bool<not_equal_to>>,
                    *const __base<UnionI32Available>,
                    *const __base<UnionI32Available>,
                ) -> bool,
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_void_not_equal_to
                as unsafe fn(
                    *mut __value_visitor<__convert_to_bool<not_equal_to>>,
                    *const __base<UnionI32Available>,
                    *const __base<UnionI32Available>,
                ) -> bool,
        ),
    ],
});

pub static VISIT_ALT_AT_FDIAGONAL_EQUAL_TO: rt::Const<__farray_2> = rt::Const::new(__farray_2 {
    __buf: [
        Some(
            __base_dispatcher_2::<0>::__dispatch_void_equal_to_0
                as unsafe fn(
                    *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
                    *const __base<UnionI32Available>,
                    *const __base<UnionI32Available>,
                ) -> bool,
        ),
        Some(
            __base_dispatcher_2::<1>::__dispatch_void_equal_to_1
                as unsafe fn(
                    *mut __value_visitor<__convert_to_bool<EqualToVoid>>,
                    *const __base<UnionI32Available>,
                    *const __base<UnionI32Available>,
                ) -> bool,
        ),
    ],
});

impl VisitationBase {
    #[inline]
    pub unsafe fn __visit_alt_i32(
        __visitor: *mut DestroyClosure<__traits_2<i32, string>>,
        __vs: *mut __dtor<__traits_2<i32, string>, UnionI32Available>,
    ) {
        rt::known(*Self::__at::<__traits_2<i32, string>, UnionI32Available, 2>(
            VISIT_ALT_FMATRIX.p(),
            __base::<UnionI32Available>::index(__vs as *const __base<UnionI32Available>),
        ))(__visitor, __base::<UnionI32Available>::__as_base_mut(__vs as *mut __base<UnionI32Available>));
    }
}

pub static VISIT_ALT_FMATRIX: rt::Const<__farray_2_3> = rt::Const::new(__farray_2_3 {
    __buf: [
        Some(
            __base_dispatcher::<0>::__dispatch_0_ref_5
                as unsafe fn(*mut DestroyClosure<__traits_2<i32, string>>, *mut __base<UnionI32Available>),
        ),
        Some(
            __base_dispatcher::<1>::__dispatch_1_ref_5
                as unsafe fn(*mut DestroyClosure<__traits_2<i32, string>>, *mut __base<UnionI32Available>),
        ),
    ],
});

impl __alt<0, i32> {
    #[inline]
    pub unsafe fn from_0(p1: in_place_t) -> Self { Self { __value: 0 } }
}

impl __alt<1, string> {
    #[inline]
    pub unsafe fn new_str(p1: in_place_t, __args: *const i8) -> Self {
        Self { __value: string::with_s(__args, rt::zeroed!(allocator<i8>)) }
    }
}

impl UnionI32Available {
    #[inline]
    pub unsafe fn new_in_place_index_t_str(p1: in_place_index_t<1>, __args: *const i8) -> Self {
        Self {
            __tail: UnionAvailable_4::<1, string, 2>::with_args_str(IN_PLACE_INDEX_0, __args),
            _of: std::marker::PhantomData,
        }
    }
}

impl UnionAvailable_4<1, string, 2> {
    #[inline]
    pub unsafe fn with_args_str(p1: in_place_index_t<0>, __args: *const i8) -> Self {
        Self { __head: __alt::<1, string>::new_str(IN_PLACE, __args) }
    }
}

impl __base<UnionI32Available> {
    #[inline]
    pub unsafe fn from_in_place_index_t_i32(p1: in_place_index_t<1>, __args: *const i8) -> Self {
        Self { __data: UnionI32Available::new_in_place_index_t_str(IN_PLACE_INDEX_1, __args), __index: 1 }
    }
}

impl __dtor<__traits_2<i32, string>, UnionI32Available> {
    #[inline]
    pub unsafe fn new_in_place_index_t_i32(p1: in_place_index_t<1>, p2: *const i8) -> Self {
        Self { base: __base::<UnionI32Available>::from_in_place_index_t_i32(p1, p2), _of: std::marker::PhantomData }
    }
}

impl CtorString {
    #[inline]
    pub unsafe fn new_in_place_index_t_i32(p1: in_place_index_t<1>, p2: *const i8) -> Self {
        Self {
            base: __dtor::<__traits_2<i32, string>, UnionI32Available>::new_in_place_index_t_i32(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __move_constructor<__traits_2<i32, string>, UnionI32Available> {
    #[inline]
    pub unsafe fn new_in_place_index_t_i32(p1: in_place_index_t<1>, p2: *const i8) -> Self {
        Self { base: CtorString::new_in_place_index_t_i32(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __copy_constructor<__traits_2<i32, string>, UnionI32Available> {
    #[inline]
    pub unsafe fn new_in_place_index_t_i32(p1: in_place_index_t<1>, p2: *const i8) -> Self {
        Self {
            base: __move_constructor::<__traits_2<i32, string>, UnionI32Available>::new_in_place_index_t_i32(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl AssignmentString {
    #[inline]
    pub unsafe fn with__i32(p1: in_place_index_t<1>, p2: *const i8) -> Self {
        Self {
            base: __copy_constructor::<__traits_2<i32, string>, UnionI32Available>::new_in_place_index_t_i32(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __assign_alt(this: *mut Self, __a: *mut __alt<0, i32>, __arg: *mut i32) {
        if __base::<UnionI32Available>::index(&raw const (*this).base.base.base.base.base) == 0 {
            (*__a).__value = *__arg;
        } else {
            Self::__emplace_0::<*mut i32>(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_string(this: *mut Self, __a: *mut __alt<1, string>, __arg: *const i8) {
        if __base::<UnionI32Available>::index(&raw const (*this).base.base.base.base.base) == 1 {
            string::assign_str_2(&raw mut (*__a).__value, __arg);
        } else {
            Self::__emplace_1::<string, *mut UnionAvailable_4<1, string, 2>>(
                this,
                &mut rt::scoped(string::with_s(__arg, rt::zeroed!(allocator<i8>))).0,
            );
        }
    }
}

impl MoveAssignmentI8I32 {
    #[inline]
    pub unsafe fn with__i32(p1: in_place_index_t<1>, p2: *const i8) -> Self {
        Self { base: AssignmentString::with__i32(p1, p2), _of: std::marker::PhantomData }
    }
}

impl CopyAssignmentI8I32 {
    #[inline]
    pub unsafe fn with__i32(p1: in_place_index_t<1>, p2: *const i8) -> Self {
        Self { base: MoveAssignmentI8I32::with__i32(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __impl<CopyAssignmentI8I32> {
    #[inline]
    pub unsafe fn with__string(p1: in_place_index_t<1>, p2: *const i8) -> Self {
        Self { base: CopyAssignmentI8I32::with__i32(p1, p2) }
    }

    #[inline]
    pub unsafe fn __assign(this: *mut Self, __arg: *mut i32) {
        AssignmentString::__assign_alt(
            &raw mut (*this).base.base.base,
            AccessBase::__get_alt_impl_ref_0_2::<__traits_2<i32, string>, UnionI32Available, i32>(this),
            __arg,
        );
    }

    #[inline]
    pub unsafe fn __assign_str(this: *mut Self, __arg: *const i8) {
        AssignmentString::__assign_alt_string(
            &raw mut (*this).base.base.base,
            AccessBase::__get_alt_impl_ref_1_2::<
                __traits_2<i32, string>,
                UnionI32Available,
                string,
                *mut UnionAvailable_4<1, string, 2>,
            >(this),
            __arg,
        );
    }
}

impl VariantI8I32 {
    #[inline]
    pub unsafe fn from_arg_str(__arg: *const i8) -> Self {
        Self {
            __impl: __impl::<CopyAssignmentI8I32>::with__string(IN_PLACE_INDEX_1, __arg),
            _of: std::marker::PhantomData,
        }
    }
}

impl __convert_to_bool<EqualToVoid> {
    #[inline]
    pub unsafe fn call_i32(self, __t1: i32, __t2: i32) -> bool { EqualToVoid { _empty: 0 }.call_i32(__t1, __t2) }

    #[inline]
    pub unsafe fn call_string(self, __t1: *const string, __t2: *const string) -> bool {
        EqualToVoid { _empty: 0 }.call::<string>(__t1, __t2)
    }
}

impl __convert_to_bool<not_equal_to> {
    #[inline]
    pub unsafe fn call_i32(self, __t1: i32, __t2: i32) -> bool { not_equal_to { _empty: 0 }.call_i32(__t1, __t2) }

    #[inline]
    pub unsafe fn call_string(self, __t1: *const string, __t2: *const string) -> bool {
        not_equal_to { _empty: 0 }.call_string(__t1, __t2)
    }
}

#[inline]
pub unsafe fn eq(__lhs: *const VariantI8I32, __rhs: *const VariantI8I32) -> bool {
    if VariantI8I32::index(__lhs) != VariantI8I32::index(__rhs) {
        return false;
    }
    if VariantI8I32::valueless_by_exception(__lhs) {
        return true;
    }
    VisitationVariant::__visit_value_at::<EqualToVoid, VariantI8I32>(
        VariantI8I32::index(__lhs),
        &mut __convert_to_bool::<EqualToVoid> { _empty: 0, _of: std::marker::PhantomData },
        __lhs,
        __rhs,
    )
}

#[inline]
pub unsafe fn ne(__lhs: *const VariantI8I32, __rhs: *const VariantI8I32) -> bool {
    if VariantI8I32::index(__lhs) != VariantI8I32::index(__rhs) {
        return true;
    }
    if VariantI8I32::valueless_by_exception(__lhs) {
        return false;
    }
    VisitationVariant::__visit_value_at::<not_equal_to, VariantI8I32>(
        VariantI8I32::index(__lhs),
        &mut __convert_to_bool::<not_equal_to> { _empty: 0, _of: std::marker::PhantomData },
        __lhs,
        __rhs,
    )
}

#[inline]
pub unsafe fn visit(__visitor: *mut PrintI32Closure, __vs: *const VariantI8I32) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = VariantI8I32::index(__vs);
    match on {
        0 => {
            // New line required
            __invoke::<PrintI32Closure, i32, *const i32, 0, (), 0, 0, 0>(
                __visitor,
                (*__variant::__get_alt_variant::<__traits_2<i32, string>, UnionI32Available, 0, i32>(__vs)).__value,
            );
        }
        1 => {
            // New line required
            __invoke::<PrintI32Closure, *const string, *const string, 0, (), 0, 0, 0>(
                __visitor,
                &raw const (*__variant::__get_alt_variant::<__traits_2<i32, string>, UnionI32Available, 1, string>(
                    __vs,
                ))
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
