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

use crate::lib::absl::functional::internal::function_ref::{VoidPtr, invoke_object_hash_key};
use crate::src::base::hashing::hash;
use crate::src::torque::copies::lib::functional::invoke;
use crate::src::torque::earley_parser::Item;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::HashKeyUsizePair;

///
/// invoke_object and invoke_function provide static "Invoke" functions that can be
/// used as Invokers for objects or functions respectively.
///
/// static_cast<R> handles the case the return type is void.
pub unsafe fn invoke_object(ptr: VoidPtr, args: usize) -> usize { invoke(ptr.obj as *mut HashKeyUsizePair, args) }

pub unsafe fn invoke_object_plain_usize(p0: usize, p1: usize) -> usize { invoke_object(rt::same_bytes(p0), p1) }

pub unsafe fn invoke_object_plain_item(p0: usize, p1: usize) -> usize {
    invoke_object_hash_key::<hash<Item>, Item, false, 8, *const Item>(rt::same_bytes(p0), p1)
}
