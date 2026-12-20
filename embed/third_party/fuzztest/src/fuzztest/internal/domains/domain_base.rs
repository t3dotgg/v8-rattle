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
// From third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h
// What libv8.so has in another form than third_party/fuzztest/src/fuzztest/internal/domains/domain_base.rs, or alone.

use super::*;
use crate::lib::memory::DestroyAt;
use crate::src::base::growing_circular_queue::Allocate;

/// `DomainBase` is the base class for all domain implementations.
///
/// The type parameters are as follows:
///
/// - `Derived`: Instead of virtual inheritance, the domain hierarchy uses the
///   Curiously Recurring Template Pattern (CRTP). A class `X` deriving from
///   `DomainBase` needs to instantiate the template with `Derived = X`.
/// - `ValueType`: The type of the user-facing values the domain represents.
///   If the deriving class is itself a template parameterized by its user value
///   type (as the first type parameter), you may omit this parameter.
/// - `CorpusType`: The type of the corpus values that the domain implementation
///   uses internally. Typically this is the same as `ValueType` (which is the
///   default), but sometimes the domain may need to maintain different or
///   additional information to be able to efficiently perform value mutation.
///
/// The domain implementation can access `ValueType` and `CorpusType` through
/// the type members `DomainBase::value_type` and `DomainBase::corpus_type`.
///
/// To implement a domain, a deriving class should implement at least the
/// following methods. See the documentation of the interface class `Domain<T>`
/// for a detailed description of each method.
///
/// - corpus_type Init(absl::BitGenRef prng)
///
///   The method that returns an initial value. To support seeding, this function
///   may first call `MaybeGetRandomSeed()` and return its non-nullopt result.
///   TODO(b/303324603): Move the call to `MaybeGetRandomSeed()` to a wrapper.
///
/// - void Mutate(corpus_type& val, absl::BitGenRef prng,
///               const MutationMetadata& metadata, bool only_shrink)
///
///   The method that mutates the corpus value.
///
/// - absl::Status ValidateCorpusValue(const corpus_type& val) const
///
///   The method to validate that the corpus value satisfies the domain's
///   constraints.
///
/// - auto GetPrinter() const
///
///   The method that returns the domain's printer---a class that provides one of
///   the following two methods for printing user/corpus values.
///   TODO(b/303324603): Add more documentation about printers.
///
///     void PrintUserValue(const value_type& val,
///                         RawSink out,
///                         PrintMode mode) const
///
///     void PrintCorpusValue(const corpus_type& val,
///                           RawSink out,
///                           PrintMode mode) const
///
/// In addition, if the domain has a custom `CorpusType`, it will need to
/// override (by shadowing) the methods `GetValue()`, `FromValue()`,
/// `ParseCorpus()`, and `SerializeCorpus()`. See the default implementations of
/// these methods below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainBase<
    Derived,
    ValueType,
    CorpusType,
    T = vector<CorpusType, allocator<CorpusType>>,
    U = vector<ValueType, allocator<ValueType>>,
> {
    pub seeds: T,
    pub seed_provider: function<__policy_func<unsafe fn(*mut U, *const __policy_storage)>>,
    pub _of: PhantomData<(Derived, ValueType, CorpusType)>,
}

impl<Derived: Copy, ValueType: Copy, CorpusType: Copy>
    DomainBase<
        Derived,
        ValueType,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[inline]
    pub unsafe fn new_copy_domain_base_2(other: *const Self) -> Self
    where
        VectorConstructTransaction<CorpusType, allocator<CorpusType>, vector<CorpusType, allocator<CorpusType>>>:
            rt::Destroy,
        allocator<CorpusType>: Allocate<CorpusType>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: NewCopy,
        CorpusType: NewWithZone<*const CorpusType, (), false, (), (), false>,
    {
        Self {
            seeds: vector::<CorpusType, allocator<CorpusType>>::new_copy_vector(&raw const (*other).seeds),
            seed_provider: function::<
                __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>,
            >::new_copy(&raw const (*other).seed_provider),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Destroy,
        *mut CorpusType: DestroyAt<(), 0>,
    {
        function::<__policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>>::destroy(&raw mut (*this).seed_provider);
        vector::<CorpusType, allocator<CorpusType>>::destroy_2(&raw mut (*this).seeds);
    }
}

impl<Derived: Copy, ValueType: Copy, CorpusType: Copy, T: Copy, U: Copy>
    DomainBase<Derived, ValueType, CorpusType, T, U>
{
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self
    where
        T: NewWithZone<*mut T, (), false, (), (), false>,
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: NewMove,
    {
        Self {
            seeds: <T as NewWithZone<*mut T, (), false, (), (), false>>::new(&raw mut (*other).seeds),
            seed_provider: function::<__policy_func<unsafe fn(*mut U, *const __policy_storage)>>::new_move(
                &raw mut (*other).seed_provider,
            ),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: Destroy,
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        function::<__policy_func<unsafe fn(*mut U, *const __policy_storage)>>::destroy(&raw mut (*this).seed_provider);
        <T as Dtor<(), (), (), 0, 0, 0>>::dtor(&raw mut (*this).seeds);
    }
}

impl<Derived: Copy, ValueType: Copy, T: Copy> DomainBase<Derived, ValueType, list<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Destroy,
    {
        function::<__policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>>::destroy(&raw mut (*this).seed_provider);
        vector::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::destroy_5(&raw mut (*this).seeds);
    }
}
