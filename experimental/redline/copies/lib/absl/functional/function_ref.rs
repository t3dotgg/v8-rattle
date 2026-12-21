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
// -----------------------------------------------------------------------------
// File: function_ref.h
// -----------------------------------------------------------------------------
//
// This header file defines the `absl::FunctionRef` type for holding a
// non-owning reference to an object of any invocable type. This function
// reference is typically most useful as a type-erased argument type for
// accepting function types that neither take ownership nor copy the type; using
// the reference type in this case avoids a copy and an allocation. Best
// practices of other non-owning reference-like objects (such as
// `absl::string_view`) apply here.
//
//  An `absl::FunctionRef` is similar in usage to a `std::function` but has the
//  following differences:
//
//  * It doesn't own the underlying object.
//  * It doesn't have a null or empty state.
//  * It never performs deep copies or allocations.
//  * It's much faster and cheaper to construct.
//  * It's trivially copyable and destructable.
//
// Generally, `absl::FunctionRef` should not be used as a return value, data
// member, or to initialize a `std::function`. Such usages will often lead to
// problematic lifetime issues. Once you convert something to an
// `absl::FunctionRef` you cannot make a deep copy later.
//
// This class is suitable for use wherever a "const std::function<>&"
// would be used without making a copy. ForEach functions and other versions of
// the visitor pattern are a good example of when this class should be used.
//
// This class is trivial to copy and should be passed by value.
//
// From third_party/abseil-cpp/absl/functional/function_ref.h

use crate::experimental::redline::copies::lib::absl::functional::internal::function_ref::{
    invoke_object_plain, invoke_object_plain_2, invoke_object_plain_3, invoke_object_plain_4,
};
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::absl::functional::internal::function_ref::VoidPtr;
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKeyBinding, HashKeyNode, HashKeyScope,
};
use rt::{Place as _, Ptr, Text as _};

impl FunctionRef<unsafe fn(usize, usize) -> usize> {
    /// Internal constructor to supersede the copying constructor
    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_3(p1: in_place_t, f: Ptr<HashKeyBinding>) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain) };
        this.ptr.obj = f.cast();
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_4(p1: in_place_t, f: Ptr<HashKeyNode>) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_2) };
        this.ptr.obj = f.cast();
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_14(p1: in_place_t, f: Ptr<HashKeyBinding>) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_3) };
        this.ptr.obj = f.cast();
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_15(p1: in_place_t, f: Ptr<HashKeyScope>) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_4) };
        this.ptr.obj = f.cast();
        this
    }

    /// Constructs a FunctionRef from any invocable type.
    #[inline]
    pub unsafe fn from_hash_eq_hash_3(f: Ptr<HashKeyBinding>) -> Self {
        Self::new_in_place_t_hash_eq_hash_14(IN_PLACE, f)
    }
}
