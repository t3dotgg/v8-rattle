// Copyright 2018 The Abseil Authors.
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
// -----------------------------------------------------------------------------
// File: hash.h
// -----------------------------------------------------------------------------
//
// From third_party/abseil-cpp/absl/hash/internal/hash.h

use crate::experimental::redline::fast::ast::{Identifier, Node};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEq_Hash;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashWithSeed;

impl HashWithSeed {
    #[inline]
    pub unsafe fn hash_Hash_Identifier_ptr(
        self,
        hasher: HashEq_Hash<*const Node>,
        value: *mut Identifier,
        seed: usize,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hasher.hash_with_seed_Identifier_ptr(value, seed)
    }
}
