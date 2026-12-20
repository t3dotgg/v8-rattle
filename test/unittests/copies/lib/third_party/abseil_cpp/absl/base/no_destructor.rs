// Copyright 2023 The Abseil Authors.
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
// -----------------------------------------------------------------------------
// File: no_destructor.h
// -----------------------------------------------------------------------------
//
// This header file defines the absl::NoDestructor<T> wrapper for defining a
// static type that does not need to be destructed upon program exit. Instead,
// such an object survives during program exit (and can be safely accessed at
// any time).
//
// absl::NoDestructor<T> is useful when when a variable has static storage
// duration but its type has a non-trivial destructor. Global constructors are
// not recommended because of the C++'s static initialization order fiasco (See
// https://en.cppreference.com/w/cpp/language/siof). Global destructors are not
// allowed due to similar concerns about destruction ordering. Using
// absl::NoDestructor<T> as a function-local static prevents both of these
// issues.
//
// See below for complete details.
//
// From third_party/abseil-cpp/absl/base/no_destructor.h

use crate::lib::third_party::abseil_cpp::absl::base::no_destructor::{NoDestructor, NoDestructor_PlacementImpl};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::flat_hash_map_FastTypeIdType_a1b0;

impl NoDestructor<flat_hash_map_FastTypeIdType_a1b0, 16> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, x: *mut flat_hash_map_FastTypeIdType_a1b0) {
        NoDestructor_PlacementImpl::<flat_hash_map_FastTypeIdType_a1b0, 16>::ctor_0358(&raw mut (*this).impl_, x);
    }

    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const flat_hash_map_FastTypeIdType_a1b0 { Self::get_const(this) }
}

impl NoDestructor_PlacementImpl<flat_hash_map_FastTypeIdType_a1b0, 16> {
    #[inline]
    pub unsafe fn ctor_0358(this: *mut Self, args: *mut flat_hash_map_FastTypeIdType_a1b0) {
        rt::new_at(
            &raw mut (*this).space_ as *mut flat_hash_map_FastTypeIdType_a1b0,
            flat_hash_map_FastTypeIdType_a1b0::new_T::<true>(args),
        );
    }
}
