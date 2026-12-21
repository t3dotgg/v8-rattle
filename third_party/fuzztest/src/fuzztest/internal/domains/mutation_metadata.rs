// Copyright 2024 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/domains/mutation_metadata.h

use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::TablesOfRecentCompares;
use rt::{Place as _, Ptr, Text as _};

/// A struct holding metadata for domain mutation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutationMetadata {
    pub cmp_tables: Ptr<TablesOfRecentCompares>,
}

impl MutationMetadata {
    #[inline]
    pub unsafe fn new() -> Self { Self { cmp_tables: Ptr::null() } }
}
