//
// Copyright 2019 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/types/internal/span.h

use crate::lib::absl::types::source_location::SourceLocation;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::third_party::abseil_cpp::absl::container::inlined_vector::InlinedVector;
use crate::third_party::abseil_cpp::absl::container::internal::inlined_vector::StorageDataSourceLocation;
use rt::{Place as _, Ptr, Text as _};

/// Wrappers for access to container data pointers.
#[inline]
pub unsafe fn get_data_impl_source_location(
    c: Ptr<InlinedVector<SourceLocation, 1, StorageDataSourceLocation>>,
    p2: i8,
) -> Ptr<SourceLocation> {
    c.data()
}

#[inline]
pub unsafe fn get_data_impl<T: Copy>(c: Ptr<vector<T, allocator<T>>>, p2: i8) -> Ptr<T> { c.data() }

rt::forward!(Ptr<InlinedVector<SourceLocation, 1, StorageDataSourceLocation>> as GetDataImpl<SourceLocation>: get_data_impl(c: Self, p2: i8) -> Ptr<SourceLocation> = get_data_impl_source_location);

impl<T: Copy> GetDataImpl<T> for Ptr<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn get_data_impl(c: Self, p2: i8) -> Ptr<T> { get_data_impl::<T>(c, p2) }
}

pub trait GetDataImpl<T>: Sized {
    unsafe fn get_data_impl(c: Self, p2: i8) -> Ptr<T>;
}

#[inline]
pub unsafe fn get_data<C: Copy, T: Copy>(c: Ptr<C>) -> Ptr<T>
where
    Ptr<C>: GetDataImpl<T>,
{
    <Ptr<C> as GetDataImpl<T>>::get_data_impl(c, 0)
}
