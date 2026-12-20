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

use crate::lib::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::absl::base::no_destructor::{NoDestructor, PlacementImpl};
use crate::lib::functional::equal_to;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapFn;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;

impl PlacementImpl<FlatHashMapFn> {
    #[inline]
    pub unsafe fn construct_from_fast_type_id_type(this: *mut Self, args: *mut FlatHashMapFn) {
        rt::new_at(
            &raw mut (*this).space as *mut FlatHashMapFn,
            FlatHashMapFn::new_move::<
                true,
                map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
                Hash<FastTypeIdType>,
                equal_to<FastTypeIdType>,
            >(args),
        );
    }
}

impl NoDestructor<FlatHashMapFn> {
    #[inline]
    pub unsafe fn construct_with_fast_type_id_type(this: *mut Self, x: *mut FlatHashMapFn) {
        PlacementImpl::<FlatHashMapFn>::construct_from_fast_type_id_type(&raw mut (*this).impl_, x);
    }

    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *const FlatHashMapFn { Self::get(this) }
}
