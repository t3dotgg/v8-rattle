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

use crate::lib::absl::functional::internal::function_ref::invoke_object_with_arg;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKeyBinding, HashKeyNode, HashKeyScope,
};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn invoke_object_plain(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBinding>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_2(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyNode>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_3(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyBinding>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_4(p0: usize, p1: usize) -> usize {
    invoke_object_with_arg::<_, _, HashKeyScope>(rt::same_bytes(p0), p1)
}
