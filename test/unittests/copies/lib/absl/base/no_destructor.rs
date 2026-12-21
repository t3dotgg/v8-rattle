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
use rt::{Place as _, Ptr, Text as _};

impl PlacementImpl<FlatHashMapFn> {
    #[inline]
    pub unsafe fn construct_from_fast_type_id_type(&self, args: Ptr<FlatHashMapFn>) {
        rt::new_at(
            self.space.p().cast::<FlatHashMapFn>(),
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
    pub unsafe fn construct_with_fast_type_id_type(&self, x: Ptr<FlatHashMapFn>) {
        self.impl_.construct_from_fast_type_id_type(x);
    }

    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<FlatHashMapFn> { self.get() }
}

/// absl::NoDestructor<T>
///
/// NoDestructor<T> is a wrapper around an object of type T that behaves as an
/// object of type T but never calls T's destructor. NoDestructor<T> makes it
/// safer and/or more efficient to use such objects in static storage contexts,
/// ideally as function scope static variables.
///
/// An instance of absl::NoDestructor<T> has similar type semantics to an
/// instance of T:
///
/// * Constructs in the same manner as an object of type T through perfect
///   forwarding.
/// * Provides pointer/reference semantic access to the object of type T via
///   `->`, `*`, and `get()`.
///   (Note that `const NoDestructor<T>` works like a pointer to const `T`.)
///
/// Additionally, NoDestructor<T> provides the following benefits:
///
/// * Never calls T's destructor for the object
/// * If the object is a function-local static variable, the type can be
///   lazily constructed.
///
/// An object of type NoDestructor<T> is "trivially destructible" in the notion
/// that its destructor is never run.
///
/// Usage as Function Scope Static Variables
///
/// Function static objects will be lazily initialized within static storage:
///
///    // Function scope.
///    const std::string& MyString() {
///      static const absl::NoDestructor<std::string> x("foo");
///      return *x;
///    }
///
/// For function static variables, NoDestructor avoids heap allocation and can be
/// inlined in static storage, resulting in exactly-once, thread-safe
/// construction of an object, and very fast access thereafter (the cost is a few
/// extra cycles).
///
/// Using NoDestructor<T> in this manner is generally better than other patterns
/// which require pointer chasing:
///
///   // Prefer using absl::NoDestructor<T> instead for the static variable.
///   const std::string& MyString() {
///     static const std::string* x = new std::string("foo");
///     return *x;
///   }
///
/// Usage as Global Static Variables
///
/// NoDestructor<T> allows declaration of a global object of type T that has a
/// non-trivial destructor since its destructor is never run. However, such
/// objects still need to worry about initialization order, so such use is not
/// recommended, strongly discouraged by the Google C++ Style Guide, and outright
/// banned in Chromium.
/// See https://google.github.io/styleguide/cppguide.html#Static_and_Global_Variables
///
///    // Global or namespace scope.
///    absl::NoDestructor<MyRegistry> reg{"foo", "bar", 8008};
///
/// Note that if your object already has a trivial destructor, you don't need to
/// use NoDestructor<T>.
rt::leads!(NoDestructor<FlatHashMapFn> => FlatHashMapFn, |this| this.arrow());
