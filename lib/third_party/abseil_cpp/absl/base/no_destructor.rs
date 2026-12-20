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

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__new::launder::{launder_HashtablezSampler, launder_const_string};
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::profiling::internal::sample_recorder::HashtablezSampler;

// absl::NoDestructor<T>
//
// NoDestructor<T> is a wrapper around an object of type T that behaves as an
// object of type T but never calls T's destructor. NoDestructor<T> makes it
// safer and/or more efficient to use such objects in static storage contexts,
// ideally as function scope static variables.
//
// An instance of absl::NoDestructor<T> has similar type semantics to an
// instance of T:
//
// * Constructs in the same manner as an object of type T through perfect
//   forwarding.
// * Provides pointer/reference semantic access to the object of type T via
//   `->`, `*`, and `get()`.
//   (Note that `const NoDestructor<T>` works like a pointer to const `T`.)
//
// Additionally, NoDestructor<T> provides the following benefits:
//
// * Never calls T's destructor for the object
// * If the object is a function-local static variable, the type can be
//   lazily constructed.
//
// An object of type NoDestructor<T> is "trivially destructible" in the notion
// that its destructor is never run.
//
// Usage as Function Scope Static Variables
//
// Function static objects will be lazily initialized within static storage:
//
//    // Function scope.
//    const std::string& MyString() {
//      static const absl::NoDestructor<std::string> x("foo");
//      return *x;
//    }
//
// For function static variables, NoDestructor avoids heap allocation and can be
// inlined in static storage, resulting in exactly-once, thread-safe
// construction of an object, and very fast access thereafter (the cost is a few
// extra cycles).
//
// Using NoDestructor<T> in this manner is generally better than other patterns
// which require pointer chasing:
//
//   // Prefer using absl::NoDestructor<T> instead for the static variable.
//   const std::string& MyString() {
//     static const std::string* x = new std::string("foo");
//     return *x;
//   }
//
// Usage as Global Static Variables
//
// NoDestructor<T> allows declaration of a global object of type T that has a
// non-trivial destructor since its destructor is never run. However, such
// objects still need to worry about initialization order, so such use is not
// recommended, strongly discouraged by the Google C++ Style Guide, and outright
// banned in Chromium.
// See https://google.github.io/styleguide/cppguide.html#Static_and_Global_Variables
//
//    // Global or namespace scope.
//    absl::NoDestructor<MyRegistry> reg{"foo", "bar", 8008};
//
// Note that if your object already has a trivial destructor, you don't need to
// use NoDestructor<T>.
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoDestructor_HashtablezSampler {
    // If the object is trivially destructible we use a member directly to avoid
    // potential once-init runtime initialization. It somewhat defeats the
    // purpose of NoDestructor in this case, but this makes the class more
    // friendly to generic code.
    pub impl_: NoDestructor_HashtablezSampler_PlacementImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoDestructor_string {
    // If the object is trivially destructible we use a member directly to avoid
    // potential once-init runtime initialization. It somewhat defeats the
    // purpose of NoDestructor in this case, but this makes the class more
    // friendly to generic code.
    pub impl_: NoDestructor_string_PlacementImpl,
}

impl NoDestructor_HashtablezSampler {
    // Forwards arguments to the T's constructor: calls T(args...).
    #[inline]
    pub unsafe fn ctor_0(this: *mut Self) {
        NoDestructor_HashtablezSampler_PlacementImpl::ctor(&raw mut (*this).impl_);
    }
}

impl NoDestructor_string {
    #[inline]
    pub unsafe fn ctor_0(this: *mut Self) { NoDestructor_string_PlacementImpl::ctor(&raw mut (*this).impl_); }

    #[inline]
    pub unsafe fn ctor_i8_array_ref_0(this: *mut Self, args: *const [i8; 28]) {
        NoDestructor_string_PlacementImpl::ctor_i8_array_ref(&raw mut (*this).impl_, args);
    }
}

impl NoDestructor_HashtablezSampler {
    // Pretend to be a smart pointer to T with deep constness.
    // Never returns a null pointer.
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut HashtablezSampler { Self::get(this) }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut HashtablezSampler {
        NoDestructor_HashtablezSampler_PlacementImpl::get(&raw mut (*this).impl_)
    }
}

impl NoDestructor_string {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *const string {
        NoDestructor_string_PlacementImpl::get(&raw const (*this).impl_)
    }
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct NoDestructor_HashtablezSampler_PlacementImpl {
    pub space_: [u8; 704],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct NoDestructor_string_PlacementImpl {
    pub space_: [u8; 24],
}

impl NoDestructor_HashtablezSampler_PlacementImpl {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).space_ as *mut HashtablezSampler;
        HashtablezSampler::ctor(p_1);
        p_1;
    }
}

impl NoDestructor_string_PlacementImpl {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).space_ as *mut string;
        string::ctor(p_1);
        p_1;
    }

    #[inline]
    pub unsafe fn ctor_i8_array_ref(this: *mut Self, args: *const [i8; 28]) {
        let p_1 = &raw mut (*this).space_ as *mut string;
        string::ctor_0(p_1, args as *const i8, rt::zeroed!(allocator_i8));
        p_1;
    }

    #[inline]
    pub unsafe fn get(this: *const Self) -> *const string {
        launder_const_string(&raw const (*this).space_ as *const string)
    }
}

impl NoDestructor_HashtablezSampler_PlacementImpl {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut HashtablezSampler {
        launder_HashtablezSampler(&raw mut (*this).space_ as *mut HashtablezSampler)
    }
}
