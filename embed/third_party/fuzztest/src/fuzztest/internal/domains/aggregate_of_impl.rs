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
// From third_party/fuzztest/src/fuzztest/internal/domains/aggregate_of_impl.h
// What libv8.so has in another form than third_party/fuzztest/src/fuzztest/internal/domains/aggregate_of_impl.rs, or alone.

use super::*;
use crate::lib::tuple::ConstructCopy;

impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy>
    AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>
{
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>: ConstructMove,
    {
        *(this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>) = DomainBase::<
            AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
            T,
            U,
            vector<U, allocator<U>>,
            vector<T, allocator<T>>,
        >::new_move(
            other as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>,
        );
        tuple_4::<Inner0, Inner1, Inner2, Inner3>::construct_move(&raw mut (*this).inner, &raw mut (*other).inner);
    }
}

impl<
    T: Copy,
    const REQUIRE_CUSTOM: i32,
    Inner0: Copy,
    Inner1: Copy,
    Inner2: Copy,
    Inner3: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
> AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>
{
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        DomainBase<Self, T, tuple_4<U, V, W, X>>: NewCopy,
        TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>: ConstructCopy,
    {
        *(this as *mut DomainBase<Self, T, tuple_4<U, V, W, X>>) =
            <DomainBase<Self, T, tuple_4<U, V, W, X>> as NewCopy>::new_copy(
                other as *const DomainBase<Self, T, tuple_4<U, V, W, X>>,
            );
        tuple_4::<Inner0, Inner1, Inner2, Inner3>::construct_copy(&raw mut (*this).inner, &raw const (*other).inner);
    }
}

impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy>
    memory_pool::ConstructMove<
        *mut AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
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
    > for AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>: ConstructMove,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        AggregateOfImpl4::<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>::construct_move(this, other)
    }
}

impl<
    T: Copy,
    const REQUIRE_CUSTOM: i32,
    Inner0: Copy,
    Inner1: Copy,
    Inner2: Copy,
    Inner3: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
>
    memory_pool::ConstructMove<
        *const AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>,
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
    > for AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>
where
    DomainBase<Self, T, tuple_4<U, V, W, X>>: NewCopy,
    TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>: ConstructCopy,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *const Self) {
        AggregateOfImpl4::<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>::construct_copy(
            this, other,
        )
    }
}

pub trait ApplyIndex<T, const N: i32, U, V, W, X, F>: Sized {
    unsafe fn apply_index(ret: Self, f: F);
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool;
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool;
}

pub trait BindAggregateTuple<T>: Sized {
    unsafe fn bind_aggregate(value: Self, p2: integral_constant<i32>) -> tuple_1_2<*mut T>;
}

pub trait FromValue<T, T_2>: Sized {
    unsafe fn from_value(
        ret: *mut optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >,
        this: *const Self,
        value: *const T_2,
    );
}

pub trait ValidateCorpusValueElementOfImplCorpusType<T>: Sized {
    unsafe fn validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: T);
}
