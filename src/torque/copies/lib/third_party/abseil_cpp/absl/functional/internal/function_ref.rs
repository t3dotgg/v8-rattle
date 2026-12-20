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

use crate::lib::third_party::abseil_cpp::absl::functional::internal::function_ref::VoidPtr;
use crate::src::torque::copies::lib::__functional::invoke::{invoke_67a2, invoke_9d79};
use crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey_b7f8, HashKey_hash_Item_Item_0_8,
};

//
// InvokeObject and InvokeFunction provide static "Invoke" functions that can be
// used as Invokers for objects or functions respectively.
//
// static_cast<R> handles the case the return type is void.
pub unsafe fn InvokeObject_8056(ptr: VoidPtr, args: usize) -> usize { invoke_9d79(ptr.obj as *mut HashKey_b7f8, args) }

pub unsafe fn InvokeObject_8056_plain(p0: usize, p1: usize) -> usize { InvokeObject_8056(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_9ebc(ptr: VoidPtr, args: usize) -> usize {
    invoke_67a2(ptr.obj as *mut HashKey_hash_Item_Item_0_8, args)
}

pub unsafe fn InvokeObject_9ebc_plain(p0: usize, p1: usize) -> usize { InvokeObject_9ebc(rt::same_bytes(p0), p1) }
