// Copyright 2022 Google LLC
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
// From third_party/fuzztest/src/fuzztest/domain_core.h
// What libv8.so has in another form than third_party/fuzztest/src/fuzztest/domain_core.rs, or alone.

use super::*;
use crate::lib::utility::in_place_t;

pub trait ConstructInPlaceT<Inner0>: Sized {
    unsafe fn construct(this: *mut Self, p1: in_place_t, inner: *mut Inner0);
}
