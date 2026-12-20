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

use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_280ac;
use crate::lib::third_party::abseil_cpp::absl::functional::internal::function_ref::VoidPtr;
use crate::src::torque::copies::lib::third_party::abseil_cpp::absl::functional::internal::function_ref::{
    InvokeObject_8056_plain, InvokeObject_9ebc_plain,
};
use crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey_b7f8, HashKey_hash_Item_Item_0_8,
};

impl absl_FunctionRef_fn_280ac {
    // Internal constructor to supersede the copying constructor
    #[inline]
    pub unsafe fn new_cd46(p1: in_place_t, f: *mut HashKey_b7f8) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8056_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_hash_Item_Item_0_8(p1: in_place_t, f: *mut HashKey_hash_Item_Item_0_8) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_9ebc_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    // Constructs a FunctionRef from any invocable type.
    #[inline]
    pub unsafe fn new_b848(f: *mut HashKey_b7f8) -> Self { Self::new_cd46(in_place, f) }

    #[inline]
    pub unsafe fn new_HashKey_hash_Item_Item_0_8_void(f: *mut HashKey_hash_Item_Item_0_8) -> Self {
        Self::new_HashKey_hash_Item_Item_0_8(in_place, f)
    }
}
