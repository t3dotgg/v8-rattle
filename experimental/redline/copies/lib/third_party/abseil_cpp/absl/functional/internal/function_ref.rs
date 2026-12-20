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
use crate::lib::third_party::abseil_cpp::absl::functional::internal::function_ref::functional_internal_InvokeObject_VoidPtr_usize_73_7a53b;

pub unsafe fn InvokeObject_e8f0_plain(p0: usize, p1: usize) -> usize {
    functional_internal_InvokeObject_VoidPtr_usize_73_7a53b::<*const Binding, Binding>(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_ed6f_plain(p0: usize, p1: usize) -> usize {
    functional_internal_InvokeObject_VoidPtr_usize_73_7a53b::<*const Node, Node>(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_ef67_plain(p0: usize, p1: usize) -> usize {
    functional_internal_InvokeObject_VoidPtr_usize_73_7a53b::<*mut Binding, Binding>(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_62d5_plain(p0: usize, p1: usize) -> usize {
    functional_internal_InvokeObject_VoidPtr_usize_73_7a53b::<*mut Scope, Scope>(rt::same_bytes(p0), p1)
}
