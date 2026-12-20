// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__variant/monostate.h, third_party/libc++/src/include/variant
// What libv8.so has in another form than lib/variant.rs, or alone.

use super::*;
use crate::lib::memory::ConstructWithInPlaceIndexT_2;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::Get;

impl __base_dispatcher<0> {
    #[inline]
    pub unsafe fn __dispatch_0_ref_11(__f: *mut DestroyClosure<TraitsDuration>, __vs: *mut __base<UnionDuration>) {
        __invoke::<DestroyClosure<TraitsDuration>, *mut AltDuration, AltDuration, 0, (), 0, 0>(
            __f,
            AccessBase::__get_alt::<
                UnionDuration,
                Ok<unique_ptr<Duration, default_delete<Duration>>>,
                *mut UnionDuration,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_ref_12(__f: *mut DestroyClosure<TraitsInstant>, __vs: *mut __base<UnionInstant>) {
        __invoke::<DestroyClosure<TraitsInstant>, *mut AltInstant, AltInstant, 0, (), 0, 0>(
            __f,
            AccessBase::__get_alt::<UnionInstant, Ok<unique_ptr<Instant, default_delete<Instant>>>, *mut UnionInstant>(
                __vs,
            ),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_ref_13(__f: *mut DestroyClosure<TraitsParsedDate>, __vs: *mut __base<UnionParsedDate>) {
        __invoke::<DestroyClosure<TraitsParsedDate>, *mut AltParsedDate, AltParsedDate, 0, (), 0, 0>(
            __f,
            AccessBase::__get_alt::<
                UnionParsedDate,
                Ok<unique_ptr<ParsedDate, default_delete<ParsedDate>>>,
                *mut UnionParsedDate,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_ref_14(
        __f: *mut DestroyClosure<TraitsParsedDateTime>,
        __vs: *mut __base<UnionParsedDateTime>,
    ) {
        __invoke::<DestroyClosure<TraitsParsedDateTime>, *mut AltParsedDateTime, AltParsedDateTime, 0, (), 0, 0>(
            __f,
            AccessBase::__get_alt::<
                UnionParsedDateTime,
                Ok<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>>,
                *mut UnionParsedDateTime,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_ref_15(
        __f: *mut DestroyClosure<TraitsParsedZonedDateTime>,
        __vs: *mut __base<UnionParsedZonedDateTime>,
    ) {
        __invoke::<
            DestroyClosure<TraitsParsedZonedDateTime>,
            *mut AltParsedZonedDateTime,
            AltParsedZonedDateTime,
            0,
            (),
            0,
            0,
        >(
            __f,
            AccessBase::__get_alt::<
                UnionParsedZonedDateTime,
                Ok<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>>,
                *mut UnionParsedZonedDateTime,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_ref_16(__f: *mut DestroyClosure<TraitsPlainDate>, __vs: *mut __base<UnionPlainDate>) {
        __invoke::<DestroyClosure<TraitsPlainDate>, *mut AltPlainDate, AltPlainDate, 0, (), 0, 0>(
            __f,
            AccessBase::__get_alt::<
                UnionPlainDate,
                Ok<unique_ptr<PlainDate, default_delete<PlainDate>>>,
                *mut UnionPlainDate,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_ref_17(
        __f: *mut DestroyClosure<TraitsPlainDateTime>,
        __vs: *mut __base<UnionPlainDateTime>,
    ) {
        __invoke::<DestroyClosure<TraitsPlainDateTime>, *mut AltPlainDateTime, AltPlainDateTime, 0, (), 0, 0>(
            __f,
            AccessBase::__get_alt::<
                UnionPlainDateTime,
                Ok<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>,
                *mut UnionPlainDateTime,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_ref_18(
        __f: *mut DestroyClosure<TraitsPlainMonthDay>,
        __vs: *mut __base<UnionPlainMonthDay>,
    ) {
        __invoke::<DestroyClosure<TraitsPlainMonthDay>, *mut AltPlainMonthDay, AltPlainMonthDay, 0, (), 0, 0>(
            __f,
            AccessBase::__get_alt::<
                UnionPlainMonthDay,
                Ok<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>,
                *mut UnionPlainMonthDay,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_ref_19(__f: *mut DestroyClosure<TraitsPlainTime>, __vs: *mut __base<UnionPlainTime>) {
        __invoke::<DestroyClosure<TraitsPlainTime>, *mut AltPlainTime, AltPlainTime, 0, (), 0, 0>(
            __f,
            AccessBase::__get_alt::<
                UnionPlainTime,
                Ok<unique_ptr<PlainTime, default_delete<PlainTime>>>,
                *mut UnionPlainTime,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_ref_20(
        __f: *mut DestroyClosure<TraitsPlainYearMonth>,
        __vs: *mut __base<UnionPlainYearMonth>,
    ) {
        __invoke::<DestroyClosure<TraitsPlainYearMonth>, *mut AltPlainYearMonth, AltPlainYearMonth, 0, (), 0, 0>(
            __f,
            AccessBase::__get_alt::<
                UnionPlainYearMonth,
                Ok<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>,
                *mut UnionPlainYearMonth,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_ref_21(__f: *mut DestroyClosure<TraitsProvider>, __vs: *mut __base<UnionProvider>) {
        __invoke::<DestroyClosure<TraitsProvider>, *mut AltProvider, AltProvider, 0, (), 0, 0>(
            __f,
            AccessBase::__get_alt::<
                UnionProvider,
                Ok<unique_ptr<Provider, default_delete<Provider>>>,
                *mut UnionProvider,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_0_ref_22(
        __f: *mut DestroyClosure<TraitsZonedDateTime>,
        __vs: *mut __base<UnionZonedDateTime>,
    ) {
        __invoke::<DestroyClosure<TraitsZonedDateTime>, *mut AltZonedDateTime, AltZonedDateTime, 0, (), 0, 0>(
            __f,
            AccessBase::__get_alt::<
                UnionZonedDateTime,
                Ok<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>,
                *mut UnionZonedDateTime,
            >(__vs),
        );
    }
}

impl<_Types1: Copy, T: Copy, U: Copy> ConstructWithInPlaceIndexT_2<1, _Types1> for variant<T, __copy_constructor<T, U>>
where
    U: ConstructWithInPlaceIndexT<1, *mut _Types1, _Types1>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<1>, __args: *mut _Types1) {
        variant::<T, __copy_constructor<T, U>>::construct::<_Types1>(this, p1, __args)
    }
}

impl<_Types2: Copy, T: Copy, U: Copy, _Types0: Copy> ConstructWithInPlaceIndexT_2<2, _Types2>
    for variant<T, __copy_constructor<T, UnionAvailable<U, 0, _Types0>>>
where
    U: ConstructWithInPlaceIndexT<1, *mut _Types2, _Types2>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<2>, __args: *mut _Types2) {
        variant::<T, __copy_constructor<T, UnionAvailable<U, 0, _Types0>>>::construct_2::<_Types2>(this, p1, __args)
    }
}

impl<U: Copy, _Types0: Copy, const N: usize, T: Copy> NewWithInPlaceIndexTAndArgsI8<0, U, _Types0> for variant_3<N, T>
where
    T: NewInPlaceIndexTI8_2<0, U, _Types0>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: U) -> Self {
        variant_3::<N, T>::new_in_place_index_t::<U, _Types0>(p1, __args)
    }
}

impl<_Args0: Copy, const IP: usize, _Types0: Copy, _Types1: Copy, T: Copy, U: Copy>
    one_of_impl::EmplaceI8<_Args0, IP, U> for variant_2<__traits_2<_Types0, _Types1>, T>
where
    __assignment<__traits_2<_Types0, _Types1>, __copy_constructor_2<__traits_2<_Types0, _Types1>, T>>:
        EmplaceI8<_Args0, IP, _Args0, U>,
{
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut _Args0) -> *mut _Args0 {
        variant_2::<__traits_2<_Types0, _Types1>, T>::emplace::<_Args0, IP, U>(this, __args)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize> Get<T, N> for *const variant_2<__traits_2<U, V>, W>
where
    AccessBase:
        GetAlt<__copy_assignment_2<__traits_2<U, V>, W>, N, T, *const __impl<__copy_assignment_2<__traits_2<U, V>, W>>>,
{
    #[inline(always)]
    unsafe fn get(__v: Self) -> *const T { get_2::<__traits_2<U, V>, W, T, N>(__v) }
}

impl<T: Copy, const N: usize> Get<T, N> for *const VariantBinaryOperationHint
where
    AccessBase: GetAlt<CopyAssignmentBinaryOperationHint, N, T, *const __impl<CopyAssignmentBinaryOperationHint>>,
{
    #[inline(always)]
    unsafe fn get(__v: Self) -> *const T {
        get_2::<__traits<monostate, CompareOperationHint, BinaryOperationHint>, UnionMonostateTriviallyAvailable, T, N>(
            __v,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, const N: usize> Get<T, N> for *const variant<U, V>
where
    variant<U, V>: Index + ValuelessByException,
    __variant: GetAltVariant<variant<U, V>, N, T, Self>,
{
    #[inline(always)]
    unsafe fn get(__v: Self) -> *const T { get::<variant<U, V>, T, N>(__v) }
}

impl<T: Copy, const N: usize, U: Copy, const M: usize> Get<T, M> for *const variant_3<N, U>
where
    variant_3<N, U>: Index + ValuelessByException,
    __variant: GetAltVariant<variant_3<N, U>, M, T, Self>,
{
    #[inline(always)]
    unsafe fn get(__v: Self) -> *const T { get::<variant_3<N, U>, T, M>(__v) }
}

rt::forward!(*const VariantStatsCounterUpdate as Get<StatsCounterUpdate, 0>: get(__v: Self) -> *const StatsCounterUpdate = get::<VariantStatsCounterUpdate, StatsCounterUpdate, 2>);

#[inline]
pub unsafe fn get_3<T: Copy, _Tp: Copy, const N: usize>(__v: *const T) -> *const _Tp
where
    *const T: Get<_Tp, N>,
{
    <*const T as Get<_Tp, N>>::get(__v)
}

#[inline]
pub unsafe fn visit_monostate_print_embedded_hint_parameter_closure(
    __visitor: *mut PrintEmbeddedHintParameterClosure,
    __vs: *const VariantBinaryOperationHint,
) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on = (*__vs).index();
    match on {
        0 => {
            // New line required
            __invoke_print_embedded_hint_parameter_closure(
                __visitor,
                (*__variant::__get_alt_variant_2::<
                    __traits<monostate, CompareOperationHint, BinaryOperationHint>,
                    UnionMonostateTriviallyAvailable,
                    0,
                    monostate,
                >(__vs))
                .__value,
            );
        }
        1 => {
            // New line required
            __invoke::<PrintEmbeddedHintParameterClosure, CompareOperationHint, CompareOperationHint, 0, (), 0, 0>(
                __visitor,
                (*__variant::__get_alt_variant_2::<
                    __traits<monostate, CompareOperationHint, BinaryOperationHint>,
                    UnionMonostateTriviallyAvailable,
                    1,
                    CompareOperationHint,
                >(__vs))
                .__value,
            );
        }
        2 => {
            // New line required
            __invoke::<PrintEmbeddedHintParameterClosure, BinaryOperationHint, BinaryOperationHint, 0, (), 0, 0>(
                __visitor,
                (*__variant::__get_alt_variant_2::<
                    __traits<monostate, CompareOperationHint, BinaryOperationHint>,
                    UnionMonostateTriviallyAvailable,
                    2,
                    BinaryOperationHint,
                >(__vs))
                .__value,
            );
        }
        _ => {
            match on {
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
