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
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::functional::internal::function_ref::{
    InvokeObject_Lambda_ref_void_3473_plain, InvokeObject_Lambda_ref_void_519c_plain,
    InvokeObject_Lambda_ref_void_854c_plain, VoidPtr,
};
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::AssertHashEqConsistentImpl_Lambda;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::StatusRep_ToString_Lambda;
use crate::third_party::abseil_cpp::absl::status::status_builder::StatusBuilder_SetCode_Lambda;

// FunctionRef
//
// An `absl::FunctionRef` is a lightweight wrapper to any invocable object with
// a compatible signature. Generally, an `absl::FunctionRef` should only be used
// as an argument type and should be preferred as an argument over a const
// reference to a `std::function`. `absl::FunctionRef` itself does not allocate,
// although the wrapped invocable may.
//
// Example:
//
//   // The following function takes a function callback by const reference
//   bool Visitor(const std::function<void(my_proto&,
//                                         absl::string_view)>& callback);
//
//   // Assuming that the function is not stored or otherwise copied, it can be
//   // replaced by an `absl::FunctionRef`:
//   bool Visitor(absl::FunctionRef<void(my_proto&, absl::string_view)>
//                  callback);
#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_FunctionRef_fn_280ac {
    pub ptr_: VoidPtr,
    pub invoker_: Option<unsafe fn(usize, usize) -> usize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_FunctionRef_fn_22b1b {
    pub ptr_: VoidPtr,
    pub invoker_: Option<unsafe fn(usize, *const ctrl_t, *mut rt::c_void)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_FunctionRef_fn_99a9d {
    pub ptr_: VoidPtr,
    pub invoker_: Option<unsafe fn(usize, string_view, *const Cord)>,
}

impl absl_FunctionRef_fn_22b1b {
    // Internal constructor to supersede the copying constructor
    #[inline]
    pub unsafe fn new_Lambda_ref(p1: in_place_t, f: *const AssertHashEqConsistentImpl_Lambda) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_3473_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }
}

impl absl_FunctionRef_fn_99a9d {
    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_5a3da(
        p1: in_place_t,
        f: *mut StatusRep_ToString_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_854c_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_77b52(
        p1: in_place_t,
        f: *mut StatusBuilder_SetCode_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_519c_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }
}

impl absl_FunctionRef_fn_22b1b {
    // Constructs a FunctionRef from any invocable type.
    #[inline]
    pub unsafe fn new_Lambda_ref_void(f: *const AssertHashEqConsistentImpl_Lambda) -> Self {
        Self::new_Lambda_ref(in_place, f)
    }
}

impl absl_FunctionRef_fn_99a9d {
    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_15257(f: *mut StatusRep_ToString_Lambda) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_5a3da(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_44822(f: *mut StatusBuilder_SetCode_Lambda) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_77b52(in_place, f)
    }
}

impl absl_FunctionRef_fn_280ac {
    // Call the underlying object.
    #[inline]
    pub unsafe fn call(self, args: usize) -> usize { rt::known(self.invoker_)(rt::same_bytes(self.ptr_), args) }
}

impl absl_FunctionRef_fn_22b1b {
    #[inline]
    pub unsafe fn call(self, args: *const ctrl_t, args_2: *mut rt::c_void) {
        rt::known(self.invoker_)(rt::same_bytes(self.ptr_), args, args_2);
    }
}

impl absl_FunctionRef_fn_99a9d {
    #[inline]
    pub unsafe fn call(self, args: string_view, args_2: *const Cord) {
        rt::known(self.invoker_)(rt::same_bytes(self.ptr_), args, args_2);
    }
}
