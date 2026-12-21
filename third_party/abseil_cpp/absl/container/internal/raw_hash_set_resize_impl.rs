// Copyright 2025 The Abseil Authors
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// This is a private implementation detail of resize algorithm of
// raw_hash_set. It is exposed in a separate file for testing purposes.
//
// From third_party/abseil-cpp/absl/container/internal/raw_hash_set_resize_impl.h

use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::New;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Encoding for probed elements used for smaller tables.
/// Data is encoded into single integer.
/// Storage format for 4 bytes:
/// - 7 bits for h2
/// - 12 bits for source_offset
/// - 13 bits for h1
/// Storage format for 8 bytes:
/// - 7 bits for h2
/// - 28 bits for source_offset
/// - 29 bits for h1
/// Storage format for 16 bytes:
/// - 7 bits for h2
/// - 57 bits for source_offset
/// - 58 bits for h1
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProbedItem4Bytes {
    pub bits: u32,
}

impl ProbedItem4Bytes {
    #[inline(always)]
    pub unsafe fn h2(&self) -> u32 { rt::bits_get(&raw const self.bits, 0, 7) as u32 }

    #[inline(always)]
    pub unsafe fn set_h2(&self, value: u32) { rt::bits_set((&raw const self.bits).cast_mut(), 0, 7, value as u32) }

    #[inline(always)]
    pub unsafe fn source_offset(&self) -> u32 { rt::bits_get(&raw const self.bits, 7, 12) as u32 }

    #[inline(always)]
    pub unsafe fn set_source_offset(&self, value: u32) {
        rt::bits_set((&raw const self.bits).cast_mut(), 7, 12, value as u32)
    }

    #[inline(always)]
    pub unsafe fn h1(&self) -> u32 { rt::bits_get(&raw const self.bits, 19, 13) as u32 }

    #[inline(always)]
    pub unsafe fn set_h1(&self, value: u32) { rt::bits_set((&raw const self.bits).cast_mut(), 19, 13, value as u32) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProbedItem16Bytes {
    pub bits_0: u64,
    pub bits_8: u64,
}

impl ProbedItem16Bytes {
    #[inline(always)]
    pub unsafe fn h2(&self) -> usize { rt::bits_get(&raw const self.bits_0, 0, 7) as usize }

    #[inline(always)]
    pub unsafe fn set_h2(&self, value: usize) { rt::bits_set((&raw const self.bits_0).cast_mut(), 0, 7, value as u64) }

    #[inline(always)]
    pub unsafe fn source_offset(&self) -> usize { rt::bits_get(&raw const self.bits_0, 7, 57) as usize }

    #[inline(always)]
    pub unsafe fn set_source_offset(&self, value: usize) {
        rt::bits_set((&raw const self.bits_0).cast_mut(), 7, 57, value as u64)
    }

    #[inline(always)]
    pub unsafe fn h1(&self) -> usize { rt::bits_get(&raw const self.bits_8, 0, 58) as usize }

    #[inline(always)]
    pub unsafe fn set_h1(&self, value: usize) { rt::bits_set((&raw const self.bits_8).cast_mut(), 0, 58, value as u64) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProbedItem8Bytes {
    pub bits: u64,
}

impl ProbedItem8Bytes {
    #[inline(always)]
    pub unsafe fn h2(&self) -> usize { rt::bits_get(&raw const self.bits, 0, 7) as usize }

    #[inline(always)]
    pub unsafe fn set_h2(&self, value: usize) { rt::bits_set((&raw const self.bits).cast_mut(), 0, 7, value as u64) }

    #[inline(always)]
    pub unsafe fn source_offset(&self) -> usize { rt::bits_get(&raw const self.bits, 7, 28) as usize }

    #[inline(always)]
    pub unsafe fn set_source_offset(&self, value: usize) {
        rt::bits_set((&raw const self.bits).cast_mut(), 7, 28, value as u64)
    }

    #[inline(always)]
    pub unsafe fn h1(&self) -> usize { rt::bits_get(&raw const self.bits, 35, 29) as usize }

    #[inline(always)]
    pub unsafe fn set_h1(&self, value: usize) { rt::bits_set((&raw const self.bits).cast_mut(), 35, 29, value as u64) }
}

impl ProbedItem4Bytes {
    pub const H2_BITS: u32 = 7;

    pub const MAX_OLD_BITS: u32 = ((32 - Self::H2_BITS as usize) / 2) as u32;

    /// We always have one bit more for h1.
    pub const MAX_NEW_BITS: u32 = Self::MAX_OLD_BITS + 1;

    pub const MAX_NEW_CAPACITY: u32 = (1 << Self::MAX_NEW_BITS) - 1;

    #[inline]
    pub unsafe fn new(h2_arg: u8, source_offset_arg: usize, h1_arg: usize) -> Self {
        let this = Self { bits: 0 };
        this.set_h2(h2_arg as u32);
        this.set_source_offset(source_offset_arg as u32);
        this.set_h1(h1_arg as u32);
        this
    }
}

impl ProbedItem8Bytes {
    pub const H2_BITS: usize = 7;

    pub const MAX_OLD_BITS: usize = (64 - Self::H2_BITS) / 2;

    pub const MAX_NEW_BITS: usize = Self::MAX_OLD_BITS + 1;

    pub const MAX_NEW_CAPACITY: usize = (1 << Self::MAX_NEW_BITS) - 1;

    #[inline]
    pub unsafe fn new(h2_arg: u8, source_offset_arg: usize, h1_arg: usize) -> Self {
        let this = Self { bits: 0 };
        this.set_h2(h2_arg as usize);
        this.set_source_offset(source_offset_arg);
        this.set_h1(h1_arg);
        this
    }
}

impl ProbedItem16Bytes {
    #[inline]
    pub unsafe fn new(h2_arg: u8, source_offset_arg: usize, h1_arg: usize) -> Self {
        let this = Self { bits_0: 0, bits_8: 0 };
        this.set_h2(h2_arg as usize);
        this.set_source_offset(source_offset_arg);
        this.set_h1(h1_arg);
        this
    }
}

rt::forward!(ProbedItem4Bytes as New: new(h2_arg: u8, source_offset_arg: usize, h1_arg: usize) -> Self = Self::new);
rt::forward!(ProbedItem16Bytes as New: new(h2_arg: u8, source_offset_arg: usize, h1_arg: usize) -> Self = Self::new);
rt::forward!(ProbedItem8Bytes as New: new(h2_arg: u8, source_offset_arg: usize, h1_arg: usize) -> Self = Self::new);

const _: () = assert!(size_of::<ProbedItem4Bytes>() == 4);

const _: () = assert!(size_of::<ProbedItem8Bytes>() == 8);

const _: () = assert!(size_of::<ProbedItem16Bytes>() == 16);
