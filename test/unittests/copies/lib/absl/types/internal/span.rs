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

use crate::lib::absl::types::span::Span;
use crate::lib::algorithm::equal_with_last2;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn equal_impl(a: Span<i32>, b: Span<i32>) -> bool {
    equal_with_last2(a.begin(), a.end(), b.begin(), b.end())
}
