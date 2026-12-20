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
// This file is for Abseil internal use only.
// See //absl/numeric/bits.h for supported functions related to endian-ness.
//
// From third_party/abseil-cpp/absl/base/internal/endian.h

use crate::lib::third_party::abseil_cpp::absl::base::internal::unaligned_access::{UnalignedLoad64, UnalignedStore64};

#[inline]
pub unsafe fn gbswap_64(x: usize) -> usize { x.swap_bytes() }

#[inline]
pub unsafe fn gbswap_32(x: u32) -> u32 { x.swap_bytes() }

#[inline]
pub unsafe fn FromHost64(x: usize) -> usize { x }

#[inline]
pub unsafe fn ToHost64(x: usize) -> usize { x }

#[inline]
pub unsafe fn ToHost(x: usize) -> usize { ToHost64(x) }

#[inline]
pub unsafe fn Load64(p: *const rt::c_void) -> usize { ToHost64(UnalignedLoad64(p)) }

#[inline]
pub unsafe fn Store64(p: *mut rt::c_void, v: usize) { UnalignedStore64(p, FromHost64(v)); }
