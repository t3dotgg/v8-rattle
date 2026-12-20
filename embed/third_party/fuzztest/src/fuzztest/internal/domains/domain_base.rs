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
    pub unsafe fn new_copy(other: *const Self) -> Self
    where
        VectorConstructTransaction<CorpusType, allocator<CorpusType>, vector<CorpusType, allocator<CorpusType>>>:
            rt::Destroy,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: NewCopy,
        CorpusType: NewWithZone<*const CorpusType, (), false, (), (), false>,
    {
        Self {
            seeds: vector::<CorpusType, allocator<CorpusType>>::new_copy_vector_2(&raw const (*other).seeds),
            seed_provider: <function<*mut vector<ValueType, allocator<ValueType>>>>::new_copy(
                &raw const (*other).seed_provider,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

pub trait FromValue_2<T, U, V, W>: Sized {
    unsafe fn from_value(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
        value: *const U,
    );
}

pub trait FromValue_2_2<T, T_2>: Sized {
    unsafe fn from_value(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
        value: *const T_2,
    );
}

pub trait NewWithV<T, _Up>: Sized {
    unsafe fn new(__v: _Up) -> Self;
}
