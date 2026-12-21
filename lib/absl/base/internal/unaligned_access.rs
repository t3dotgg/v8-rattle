//
// Copyright 2017 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/base/internal/unaligned_access.h

use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn unaligned_load32(p: Ptr<rt::c_void>) -> u32 {
    let t: u32 = p.cast::<u32>().read_unaligned();
    t
}

#[inline]
pub unsafe fn unaligned_load64(p: Ptr<rt::c_void>) -> usize {
    let t: usize = p.cast::<usize>().read_unaligned();
    t
}

#[inline]
pub unsafe fn unaligned_store64(p: Ptr<rt::c_void>, v: usize) { p.cast::<usize>().write_unaligned(v); }
