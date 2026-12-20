// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/domains/one_of_impl.h
// What libv8.so has in another form than third_party/fuzztest/src/fuzztest/internal/domains/one_of_impl.rs, or alone.

use super::*;
use crate::lib::variant::__union;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{ConstructMoveI32, Destroy_4};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplU32<Inner0, Inner1, T, U, V> {
    pub base: DomainBase<OneOfImplU32<Inner0, Inner1, T, U, V>, T, U>,
    pub domains: V,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, T, U)>,
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy, V: Copy> OneOfImplU32<Inner0, Inner1, T, U, V> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        DomainBase<Self, T, U>: aggregate_of_impl::NewCopy,
        V: ConstructCopy,
    {
        *(this as *mut DomainBase<Self, T, U>) =
            <DomainBase<Self, T, U> as aggregate_of_impl::NewCopy>::new_copy(other as *const DomainBase<Self, T, U>);
        <V as ConstructCopy>::construct_copy(&raw mut (*this).domains, &raw const (*other).domains);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        V: ConstructMoveI32,
    {
        *(this as *mut DomainBase<Self, T, U>) =
            <DomainBase<OneOfImplU32<Inner0, Inner1, T, U, V>, T, U>>::new_move(other as *mut DomainBase<Self, T, U>);
        <V as ConstructMoveI32>::construct_move(&raw mut (*this).domains, &raw mut (*other).domains);
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        V: Destroy_4,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        <V as Destroy_4>::destroy(&raw mut (*this).domains);
        <DomainBase<OneOfImplU32<Inner0, Inner1, T, U, V>, T, U>>::destroy(this as *mut DomainBase<Self, T, U>);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> VariantPrinter<V> {
        VariantPrinter::<V> { inner: &raw const (*this).domains }
    }
}

impl<T: Copy, U: Copy, V: Copy>
    memory_pool::ConstructMove<
        *mut OneOfImplU32<
            ElementOfImpl<T>,
            U,
            T,
            variant_2<__traits_2<ElementOfImplCorpusType, T>, __union<0, ElementOfImplCorpusType, T, 1, 2>>,
            V,
        >,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    >
    for OneOfImplU32<
        ElementOfImpl<T>,
        U,
        T,
        variant_2<__traits_2<ElementOfImplCorpusType, T>, __union<0, ElementOfImplCorpusType, T, 1, 2>>,
        V,
    >
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    V: ConstructMoveI32,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        OneOfImplU32::<
            ElementOfImpl<T>,
            U,
            T,
            variant_2<__traits_2<ElementOfImplCorpusType, T>, __union<0, ElementOfImplCorpusType, T, 1, 2>>,
            V,
        >::construct_move(this, other)
    }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy, V: Copy> v8_maybe::Destroy<(), (), (), 0, 0, 0>
    for OneOfImplU32<Inner0, Inner1, T, U, V>
where
    V: Destroy_4,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { OneOfImplU32::<Inner0, Inner1, T, U, V>::destroy_2(this) }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    OneOfImplGetValueClosure<
        OneOfImplU32<Inner0, Inner1, T, variant_2<__traits_2<U, V>, W>, X>,
        variant_2<__traits_2<U, V>, W>,
    >
{
    #[inline]
    pub unsafe fn call<Y: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>) -> T
    where
        *const X: GetI32<Y, N, Inner0, Inner1>,
        AccessBase: GetAlt<
                __copy_assignment_2<__traits_2<U, V>, W>,
                N,
                T,
                *const __impl<__copy_assignment_2<__traits_2<U, V>, W>>,
            >,
    {
        let domain = <*const X as GetI32<Y, N, Inner0, Inner1>>::get(&raw const (*(*this).this_).domains);
        DomainBase::<Y, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::get_value(
            domain as *const DomainBase<Y, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
            *get_2::<__traits_2<U, V>, W, T, N>((*this).v),
        )
    }

    #[inline]
    pub unsafe fn call_usize<const N: usize>(this: *const Self, i: integral_constant<usize>) -> T
    where
        *const X: GetI32<ElementOfImpl<T>, N, Inner0, Inner1>,
        AccessBase: GetAlt<
                __copy_assignment_2<__traits_2<U, V>, W>,
                N,
                ElementOfImplCorpusType,
                *const __impl<__copy_assignment_2<__traits_2<U, V>, W>>,
            >,
    {
        let domain =
            <*const X as GetI32<ElementOfImpl<T>, N, Inner0, Inner1>>::get(&raw const (*(*this).this_).domains);
        <ElementOfImpl<T>>::get_value(domain, *get_2::<__traits_2<U, V>, W, ElementOfImplCorpusType, N>((*this).v))
    }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    OneOfImplFromValueClosure_2<OneOfImplU32<Inner0, Inner1, T, U, V>, T, W>
{
    #[inline]
    pub unsafe fn call_2(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>)
    where
        OneOfImplFromValueClosure<OneOfImplU32<Inner0, Inner1, T, U, V>, T, W>: Call_5 + Call_6,
    {
        if !<OneOfImplFromValueClosure<OneOfImplU32<Inner0, Inner1, T, U, V>, T, W> as Call_5>::call(
            (*this).try_one_corpus,
            i,
        ) {
            <OneOfImplFromValueClosure<OneOfImplU32<Inner0, Inner1, T, U, V>, T, W> as Call_6>::call(
                (*this).try_one_corpus,
                i_2,
            );
        }
    }
}

pub trait NewWithInPlaceIndexTAndArgsI8<const N: usize, T, _Args0>: Sized {
    unsafe fn new(p1: in_place_index_t<N>, __args: T) -> Self;
}

pub trait EmplaceI8<_Args0, const IP: usize, T>: Sized {
    unsafe fn emplace(this: *mut Self, __args: *mut _Args0) -> *mut _Args0;
}

pub trait Get<T, const N: usize>: Sized {
    unsafe fn get(__v: Self) -> *const T;
}
