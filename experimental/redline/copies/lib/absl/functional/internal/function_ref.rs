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

use crate::experimental::redline::fast::ast::Node;
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::lib::absl::functional::internal::function_ref::invoke_object_hash_key;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqHash;

pub unsafe fn invoke_object_plain(p0: usize, p1: usize) -> usize {
    invoke_object_hash_key::<HashEqHash<*const Binding>, *mut Binding, true, 0, *mut Binding>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_2(p0: usize, p1: usize) -> usize {
    invoke_object_hash_key::<HashEqHash<*const Node>, *mut Node, true, 0, *mut Node>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_3(p0: usize, p1: usize) -> usize {
    invoke_object_hash_key::<HashEqHash<*mut Binding>, *mut Binding, true, 0, *mut Binding>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_4(p0: usize, p1: usize) -> usize {
    invoke_object_hash_key::<HashEqHash<*mut Scope>, *mut Scope, true, 0, *mut Scope>(rt::same_bytes(p0), p1)
}
