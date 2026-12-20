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
pub struct ProbedItemImpl32 {
    pub bits: u32,
}

impl ProbedItemImpl32 {
    #[inline(always)]
    pub unsafe fn h2(&self) -> u32 { rt::bits_get(&raw const self.bits, 0, 7) as u32 }

    #[inline(always)]
    pub unsafe fn set_h2(&mut self, value: u32) { rt::bits_set(&raw mut self.bits, 0, 7, value as u32) }

    #[inline(always)]
    pub unsafe fn source_offset(&self) -> u32 { rt::bits_get(&raw const self.bits, 7, 12) as u32 }

    #[inline(always)]
    pub unsafe fn set_source_offset(&mut self, value: u32) { rt::bits_set(&raw mut self.bits, 7, 12, value as u32) }

    #[inline(always)]
    pub unsafe fn h1(&self) -> u32 { rt::bits_get(&raw const self.bits, 19, 13) as u32 }

    #[inline(always)]
    pub unsafe fn set_h1(&mut self, value: u32) { rt::bits_set(&raw mut self.bits, 19, 13, value as u32) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProbedItemImpl122 {
    pub bits_0: u64,
    pub bits_8: u64,
}

impl ProbedItemImpl122 {
    #[inline(always)]
    pub unsafe fn h2(&self) -> usize { rt::bits_get(&raw const self.bits_0, 0, 7) as usize }

    #[inline(always)]
    pub unsafe fn set_h2(&mut self, value: usize) { rt::bits_set(&raw mut self.bits_0, 0, 7, value as u64) }

    #[inline(always)]
    pub unsafe fn source_offset(&self) -> usize { rt::bits_get(&raw const self.bits_0, 7, 57) as usize }

    #[inline(always)]
    pub unsafe fn set_source_offset(&mut self, value: usize) { rt::bits_set(&raw mut self.bits_0, 7, 57, value as u64) }

    #[inline(always)]
    pub unsafe fn h1(&self) -> usize { rt::bits_get(&raw const self.bits_8, 0, 58) as usize }

    #[inline(always)]
    pub unsafe fn set_h1(&mut self, value: usize) { rt::bits_set(&raw mut self.bits_8, 0, 58, value as u64) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProbedItemImpl64 {
    pub bits: u64,
}

impl ProbedItemImpl64 {
    #[inline(always)]
    pub unsafe fn h2(&self) -> usize { rt::bits_get(&raw const self.bits, 0, 7) as usize }

    #[inline(always)]
    pub unsafe fn set_h2(&mut self, value: usize) { rt::bits_set(&raw mut self.bits, 0, 7, value as u64) }

    #[inline(always)]
    pub unsafe fn source_offset(&self) -> usize { rt::bits_get(&raw const self.bits, 7, 28) as usize }

    #[inline(always)]
    pub unsafe fn set_source_offset(&mut self, value: usize) { rt::bits_set(&raw mut self.bits, 7, 28, value as u64) }

    #[inline(always)]
    pub unsafe fn h1(&self) -> usize { rt::bits_get(&raw const self.bits, 35, 29) as usize }

    #[inline(always)]
    pub unsafe fn set_h1(&mut self, value: usize) { rt::bits_set(&raw mut self.bits, 35, 29, value as u64) }
}

impl ProbedItemImpl32 {
    pub const H2_BITS: u32 = 7;

    pub const MAX_OLD_BITS: u32 = ((32 - Self::H2_BITS as usize) / 2) as u32;

    /// We always have one bit more for h1.
    pub const MAX_NEW_BITS: u32 = Self::MAX_OLD_BITS + 1;

    pub const MAX_NEW_CAPACITY: u32 = (1 << Self::MAX_NEW_BITS) - 1;

    #[inline]
    pub unsafe fn new(h2_arg: u8, source_offset_arg: usize, h1_arg: usize) -> Self {
        let mut this = Self { bits: 0 };
        this.set_h2(h2_arg as u32);
        this.set_source_offset(source_offset_arg as u32);
        this.set_h1(h1_arg as u32);
        this
    }
}

impl ProbedItemImpl64 {
    pub const H2_BITS: usize = 7;

    pub const MAX_OLD_BITS: usize = (64 - Self::H2_BITS) / 2;

    pub const MAX_NEW_BITS: usize = Self::MAX_OLD_BITS + 1;

    pub const MAX_NEW_CAPACITY: usize = (1 << Self::MAX_NEW_BITS) - 1;

    #[inline]
    pub unsafe fn new(h2_arg: u8, source_offset_arg: usize, h1_arg: usize) -> Self {
        let mut this = Self { bits: 0 };
        this.set_h2(h2_arg as usize);
        this.set_source_offset(source_offset_arg);
        this.set_h1(h1_arg);
        this
    }
}

impl ProbedItemImpl122 {
    #[inline]
    pub unsafe fn new(h2_arg: u8, source_offset_arg: usize, h1_arg: usize) -> Self {
        let mut this = Self { bits_0: 0, bits_8: 0 };
        this.set_h2(h2_arg as usize);
        this.set_source_offset(source_offset_arg);
        this.set_h1(h1_arg);
        this
    }
}

pub trait New: Sized {
    unsafe fn new(h2_arg: u8, source_offset_arg: usize, h1_arg: usize) -> Self;
}

impl New for ProbedItemImpl32 {
    #[inline(always)]
    unsafe fn new(h2_arg: u8, source_offset_arg: usize, h1_arg: usize) -> Self {
        ProbedItemImpl32::new(h2_arg, source_offset_arg, h1_arg)
    }
}

impl New for ProbedItemImpl122 {
    #[inline(always)]
    unsafe fn new(h2_arg: u8, source_offset_arg: usize, h1_arg: usize) -> Self {
        ProbedItemImpl122::new(h2_arg, source_offset_arg, h1_arg)
    }
}

impl New for ProbedItemImpl64 {
    #[inline(always)]
    unsafe fn new(h2_arg: u8, source_offset_arg: usize, h1_arg: usize) -> Self {
        ProbedItemImpl64::new(h2_arg, source_offset_arg, h1_arg)
    }
}

const _: () = assert!(size_of::<ProbedItemImpl32>() == 4);

const _: () = assert!(size_of::<ProbedItemImpl64>() == 8);

const _: () = assert!(size_of::<ProbedItemImpl122>() == 16);
