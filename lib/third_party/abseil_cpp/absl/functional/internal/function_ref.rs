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
// From third_party/abseil-cpp/absl/functional/internal/function_ref.h

use crate::lib::__functional::invoke::{
    __Cr_invoke_Lambda_ref_string_view_Cord_ref_Lambda_ref_string_view_ref_Cord_ref_28_a6725,
    __Cr_invoke_Lambda_ref_string_view_Cord_ref_Lambda_ref_string_view_ref_Cord_ref_28_be3a1, invoke_Lambda_ref_81d3,
};
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::AssertHashEqConsistentImpl_Lambda;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::StatusRep_ToString_Lambda;
use crate::third_party::abseil_cpp::absl::status::status_builder::StatusBuilder_SetCode_Lambda;

// Like a void* that can handle function pointers as well. The standard does not
// allow function pointers to round-trip through void*, but void(*)() is fine.
//
// Note: It's important that this class remains trivial and is the same size as
// a pointer, since this allows the compiler to perform tail-call optimizations
// when the underlying function is a callable object with a matching signature.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VoidPtr {
    pub obj: *const rt::c_void,
}

impl VoidPtr {
    #[inline(always)]
    pub unsafe fn fun(&self) -> *mut Option<unsafe extern "C" fn()> {
        &raw const *self as *mut Option<unsafe extern "C" fn()>
    }
}

pub unsafe fn InvokeObject_Lambda_ref_void_854c_plain(p0: usize, p1: string_view, p2: *const Cord) {
    InvokeObject_Lambda_ref_void_854c(rt::same_bytes(p0), p1, p2)
}

//
// InvokeObject and InvokeFunction provide static "Invoke" functions that can be
// used as Invokers for objects or functions respectively.
//
// static_cast<R> handles the case the return type is void.
pub unsafe fn InvokeObject_Lambda_ref_void_854c(ptr: VoidPtr, args: string_view, args_3: *const Cord) {
    __Cr_invoke_Lambda_ref_string_view_Cord_ref_Lambda_ref_string_view_ref_Cord_ref_28_a6725(
        ptr.obj as *mut StatusRep_ToString_Lambda,
        args,
        args_3,
    );
}

pub unsafe fn InvokeObject_Lambda_ref_void_519c_plain(p0: usize, p1: string_view, p2: *const Cord) {
    InvokeObject_Lambda_ref_void_519c(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn InvokeObject_Lambda_ref_void_519c(ptr: VoidPtr, args: string_view, args_3: *const Cord) {
    __Cr_invoke_Lambda_ref_string_view_Cord_ref_Lambda_ref_string_view_ref_Cord_ref_28_be3a1(
        ptr.obj as *mut StatusBuilder_SetCode_Lambda,
        args,
        args_3,
    );
}

pub unsafe fn InvokeObject_Lambda_ref_void_3473_plain(p0: usize, p1: *const ctrl_t, p2: *mut rt::c_void) {
    InvokeObject_Lambda_ref_void_3473(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn InvokeObject_Lambda_ref_void_3473(ptr: VoidPtr, args: *const ctrl_t, args_3: *mut rt::c_void) {
    invoke_Lambda_ref_81d3(ptr.obj as *const AssertHashEqConsistentImpl_Lambda, args, args_3);
}
