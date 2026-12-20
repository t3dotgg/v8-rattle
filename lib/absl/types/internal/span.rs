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

pub trait Data<T, U>: Sized {
    unsafe fn data(this: T) -> U;
}

/// Wrappers for access to container data pointers.
#[inline]
pub unsafe fn get_data_impl<C: Copy, T: Copy>(c: *const C, p2: i8) -> *const T
where
    C: Data<*const C, *const T>,
{
    <C as Data<*const C, *const T>>::data(c)
}

#[inline]
pub unsafe fn get_data<C: Copy, T: Copy>(c: *const C) -> *const T
where
    C: Data<*const C, *const T>,
{
    get_data_impl::<C, T>(c, 0)
}
