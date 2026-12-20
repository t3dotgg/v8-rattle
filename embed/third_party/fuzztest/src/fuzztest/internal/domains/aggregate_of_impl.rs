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
use crate::lib::memory::DestroyAt;
use crate::src::base::growing_circular_queue::Allocate;

impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>
{
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        VectorConstructTransaction<U, allocator<U>, vector<U, allocator<U>>>: rt::Destroy,
        allocator<U>: Allocate<U>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        V: ConstructCopy,
        U: NewWithZone<*const U, (), false, (), (), false>,
    {
        *(this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>) =
            DomainBase::<
                AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>,
                T,
                U,
                vector<U, allocator<U>>,
                vector<T, allocator<T>>,
            >::new_copy_domain_base_2(
                other as *const DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>,
            );
        <V as ConstructCopy>::construct_copy(&raw mut (*this).inner, &raw const (*other).inner);
    }
}

impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        V: Destroy_3,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        *mut U: DestroyAt<(), 0>,
    {
        <V as Destroy_3>::destroy(&raw mut (*this).inner);
        DomainBase::<
            AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>,
            T,
            U,
            vector<U, allocator<U>>,
            vector<T, allocator<T>>,
        >::destroy_2(this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>);
    }
}

impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy>
    AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        V: Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        *mut U: DestroyAt<(), 0>,
    {
        <V as Destroy>::destroy(&raw mut (*this).inner);
        DomainBase::<
            AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>,
            T,
            U,
            vector<U, allocator<U>>,
            vector<T, allocator<T>>,
        >::destroy_2(this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>);
    }
}

impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy> Dtor<(), (), (), 0, 0, 0>
    for AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>
where
    V: Destroy_3,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    *mut U: DestroyAt<(), 0>,
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { AggregateOfImpl::<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>::destroy(this) }
}

pub trait BindAggregateI32<T, U>: Sized {
    unsafe fn bind_aggregate(
        value: Self,
        p2: integral_constant<i32>,
    ) -> tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>;
}
