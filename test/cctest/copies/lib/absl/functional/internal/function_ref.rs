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

use crate::lib::absl::functional::internal::function_ref::{invoke_object_ref_void_ptr, invoke_object_ref_void_ptr_2};
use crate::src::heap::local_heap::ExecuteWhileParkedClosure;
use crate::test_::cctest::cctest::StartThreadForTaskAndJoinClosure;
use crate::test_::cctest::test_api::ContextSwitchClosure;

pub unsafe fn invoke_object_plain_execute_while_parked_closure(p0: usize) {
    invoke_object_ref_void_ptr::<ExecuteWhileParkedClosure<StartThreadForTaskAndJoinClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_context_switch_closure(p0: usize) {
    invoke_object_ref_void_ptr_2::<ContextSwitchClosure>(rt::same_bytes(p0))
}
