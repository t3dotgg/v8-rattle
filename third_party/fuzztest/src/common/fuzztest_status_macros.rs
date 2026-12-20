// Copyright 2026 The FuzzTest Authors.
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
// From third_party/fuzztest/src/common/fuzztest_status_macros.h

// If `status_expr` (an expression of type `absl::Status`) is not OK then return
// it from the current function. Otherwise, do nothing.
macro_rules! fuzztest_return_if_not_ok {
    ($ctx:expr, $ret:expr) => {
        {
            let mut status_value = rt::room!(crate::third_party::abseil_cpp::absl::status::status::Status);
            crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::TraversalContext::status(&raw mut status_value, $ctx as *const crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !crate::third_party::abseil_cpp::absl::status::status::Status::ok(&raw const status_value) {
                crate::third_party::abseil_cpp::absl::status::statusor::StatusOr::construct_from_status_status($ret, &raw const status_value);
                return;
            }
        }
    };
}
pub(crate) use fuzztest_return_if_not_ok;

macro_rules! fuzztest_return_if_not_ok_2 {
    ($ctx:expr, $ret:expr) => {
        {
            let mut status_value = rt::room!(crate::third_party::abseil_cpp::absl::status::status::Status);
            crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::TraversalContext::status(&raw mut status_value, $ctx as *const crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::TraversalContext<Derived>);
            let _status_value = rt::guard(&raw mut status_value);
            if !crate::third_party::abseil_cpp::absl::status::status::Status::ok(&raw const status_value) {
                crate::third_party::abseil_cpp::absl::status::statusor::StatusOr::construct_from_status_status($ret, &raw const status_value);
                return;
            }
        }
    };
}
pub(crate) use fuzztest_return_if_not_ok_2;
