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

use crate::experimental::redline::copies::lib::__functional::invoke::{invoke_51d5, invoke_5602, invoke_78ce, invoke_94c7};
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey_Hash_Node_ptr_1_0, HashKey_Hash_Scope_ptr_1_0, container_internal_HashKey_Hash_Binding_ptr_1_0_28521,
    container_internal_HashKey_Hash_Binding_ptr_1_0_6cfcb,
};
use crate::lib::third_party::abseil_cpp::absl::functional::internal::function_ref::VoidPtr;

pub unsafe fn InvokeObject_e8f0_plain(p0: usize, p1: usize) -> usize { InvokeObject_e8f0(rt::same_bytes(p0), p1) }

//
// InvokeObject and InvokeFunction provide static "Invoke" functions that can be
// used as Invokers for objects or functions respectively.
//
// static_cast<R> handles the case the return type is void.
pub unsafe fn InvokeObject_e8f0(ptr: VoidPtr, args: usize) -> usize {
    invoke_51d5(ptr.obj as *mut container_internal_HashKey_Hash_Binding_ptr_1_0_28521, args)
}

pub unsafe fn InvokeObject_ed6f_plain(p0: usize, p1: usize) -> usize { InvokeObject_ed6f(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ed6f(ptr: VoidPtr, args: usize) -> usize {
    invoke_94c7(ptr.obj as *mut HashKey_Hash_Node_ptr_1_0, args)
}

pub unsafe fn InvokeObject_ef67_plain(p0: usize, p1: usize) -> usize { InvokeObject_ef67(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ef67(ptr: VoidPtr, args: usize) -> usize {
    invoke_78ce(ptr.obj as *mut container_internal_HashKey_Hash_Binding_ptr_1_0_6cfcb, args)
}

pub unsafe fn InvokeObject_62d5_plain(p0: usize, p1: usize) -> usize { InvokeObject_62d5(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_62d5(ptr: VoidPtr, args: usize) -> usize {
    invoke_5602(ptr.obj as *mut HashKey_Hash_Scope_ptr_1_0, args)
}
