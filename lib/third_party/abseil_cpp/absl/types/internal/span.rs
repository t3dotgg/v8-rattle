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

use crate::lib::__algorithm::equal::__Cr_equal_T_T_T_T_315_943d9;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;

/// Wrappers for access to container data pointers.
#[inline]
pub unsafe fn GetDataImpl<T: Copy>(c: *const __Cr_vector_a38e9<T, allocator<T>>, p2: i8) -> *const T {
    __Cr_vector_a38e9::<T, allocator<T>>::data_const(c)
}

#[inline]
pub unsafe fn GetData<T: Copy>(c: *const __Cr_vector_a38e9<T, allocator<T>>) -> *const T { GetDataImpl::<T>(c, 0) }

#[inline]
pub unsafe fn EqualImpl_Span_const_i32(a: Span<i32, *const i32>, b: Span<i32, *const i32>) -> bool {
    __Cr_equal_T_T_T_T_315_943d9::<i32>(a.begin(), a.end(), b.begin(), b.end())
}
