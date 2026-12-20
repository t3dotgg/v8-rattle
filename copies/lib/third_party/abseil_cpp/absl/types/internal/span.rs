//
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
// From third_party/abseil-cpp/absl/types/internal/span.h

use crate::lib::third_party::abseil_cpp::absl::types::source_location::SourceLocation;
use crate::third_party::abseil_cpp::absl::container::inlined_vector::InlinedVector_SourceLocation_1;

/// Wrappers for access to container data pointers.
#[inline]
pub unsafe fn GetDataImpl_e531(c: *const InlinedVector_SourceLocation_1, p2: i8) -> *const SourceLocation {
    InlinedVector_SourceLocation_1::absl_data_const_377fc(c)
}

#[inline]
pub unsafe fn GetData_da58(c: *const InlinedVector_SourceLocation_1) -> *const SourceLocation { GetDataImpl_e531(c, 0) }
