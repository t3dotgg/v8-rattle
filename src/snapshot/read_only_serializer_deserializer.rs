// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/read-only-serializer-deserializer.h

use std::ptr;
use crate::src::base::build_config::PAGE_SIZE_BITS;
use crate::src::base::macros::round_up;
use crate::src::common::globals::{BITS_PER_BYTE, UINT32_SIZE, UINT8_SIZE};

// Common functionality for RO serialization and deserialization.

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Bytecode {
    /// AllocatePage parameters:
    ///   Uint30 page_index
    ///   Uint30 area_size_in_bytes
    AllocatePage,
    /// AllocatePageAt parameters:
    ///   Uint30 page_index
    ///   Uint30 area_size_in_bytes
    ///   Uint32 compressed_page_address
    AllocatePageAt,
    ///
    /// Segment parameters:
    ///   Uint30 page_index
    ///   Uint30 offset
    ///   Uint30 size_in_bytes
    ///   ... segment byte stream
    Segment,
    ///
    /// RelocateSegment parameters:
    ///   ... relocation byte stream
    RelocateSegment,
    ///
    /// ReadOnlyRootsTable parameters:
    ///   IF_STATIC_ROOTS(... ro roots table slots)
    ReadOnlyRootsTable,
    FinalizeReadOnlySpace,
}

impl Bytecode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::FinalizeReadOnlySpace as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// Like std::vector<bool> but with a known underlying encoding.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitSet {
    pub size_in_bits: usize,
    pub data: *mut u8,
    pub owns_data: bool,
}

impl BitSet {
    #[inline]
    pub unsafe fn new(size_in_bits: usize) -> Self {
        let mut this = Self { size_in_bits, data: ptr::null_mut(), owns_data: false };
        let n = Self::size_in_bytes(&raw const this);
        let p = rt::operator_new_array(rt::array_size::<u8>(n, 0)) as *mut u8;
        p.write_bytes(0, n);
        this.data = p;
        this.owns_data = true;
        this
    }

    #[inline]
    pub unsafe fn with_data(data: *mut u8, size_in_bits: usize) -> Self {
        Self { size_in_bits, data, owns_data: false }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).owns_data {
            if !(*this).data.is_null() {
                rt::operator_delete_array((*this).data as *mut rt::c_void);
            }
        }
    }

    #[inline]
    // DCHECK(0 <= i && i < static_cast<int>(size_in_bits));
    pub unsafe fn contains(this: *const Self, i: i32) -> bool {
        (*(*this).data.offset(Self::chunk_index(i) as isize) as u32 & Self::bit_mask(i)) != 0
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, i: i32) {
        rt::dcheck!(0 <= i && i < (*this).size_in_bits as i32);
        *(*this).data.offset(Self::chunk_index(i) as isize) |= Self::bit_mask(i) as u8;
    }

    #[inline]
    pub unsafe fn size_in_bits(this: *const Self) -> usize { (*this).size_in_bits }

    #[inline]
    pub unsafe fn size_in_bytes(this: *const Self) -> usize {
        round_up::<8>((*this).size_in_bits) / BITS_PER_BYTE as usize
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { (*this).data }

    pub const BITS_PER_CHUNK: i32 = UINT8_SIZE * BITS_PER_BYTE;

    #[inline]
    pub unsafe fn chunk_index(i: i32) -> i32 { i / Self::BITS_PER_CHUNK }

    #[inline]
    pub unsafe fn bit_index(i: i32) -> i32 { i % Self::BITS_PER_CHUNK }

    #[inline]
    pub unsafe fn bit_mask(i: i32) -> u32 { 1i32.wrapping_shl(Self::bit_index(i) as u32) as u32 }
}

impl rt::Destroy for BitSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitSet) { BitSet::destroy(this) }
}

/// Tagged slots need relocation after deserialization when V8_STATIC_ROOTS is
/// disabled.
///
/// Note this encoding works for all remaining build configs, in particular for
/// all supported TAGGED_SIZE values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodedTagged {
    pub bits: u32,
}

impl EncodedTagged {
    #[inline(always)]
    pub unsafe fn page_index(&self) -> u32 { rt::bits_get(&raw const self.bits, 0, 14) as u32 }

    #[inline(always)]
    pub unsafe fn set_page_index(&mut self, value: u32) { rt::bits_set(&raw mut self.bits, 0, 14, value as u32) }

    /// Shifted by TAGGED_SIZE_LOG2.
    #[inline(always)]
    pub unsafe fn offset(&self) -> u32 { rt::bits_get(&raw const self.bits, 14, 18) as u32 }

    #[inline(always)]
    pub unsafe fn set_offset(&mut self, value: u32) { rt::bits_set(&raw mut self.bits, 14, 18, value as u32) }
}

impl EncodedTagged {
    pub const OFFSET_BITS: i32 = PAGE_SIZE_BITS;

    pub const SIZE: i32 = UINT32_SIZE;

    /// Determines max number of RO pages.
    pub const PAGE_INDEX_BITS: i32 = Self::SIZE * 8 - Self::OFFSET_BITS;

    #[inline]
    pub unsafe fn new(page_index: u32, offset: u32) -> Self {
        let mut this = Self { bits: 0 };
        this.set_page_index(page_index);
        this.set_offset(offset);
        rt::dcheck!((page_index as usize) < 1 << Self::PAGE_INDEX_BITS);
        rt::dcheck!((offset as usize) < 1 << Self::OFFSET_BITS);
        this
    }

    #[inline]
    pub unsafe fn to_uint32(this: *const Self) -> u32 {
        const { assert!(Self::SIZE == UINT32_SIZE) };
        *(this as *const u32)
    }

    #[inline]
    pub unsafe fn from_address(address: usize) -> Self { *(address as *mut Self) }
}

const _: () = assert!(EncodedTagged::SIZE as usize == size_of::<EncodedTagged>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodedExternalReference {
    pub bits: u32,
}

impl EncodedExternalReference {
    #[inline(always)]
    pub unsafe fn tag(&self) -> u32 { rt::bits_get(&raw const self.bits, 0, 8) as u32 }

    #[inline(always)]
    pub unsafe fn set_tag(&mut self, value: u32) { rt::bits_set(&raw mut self.bits, 0, 8, value as u32) }

    #[inline(always)]
    pub unsafe fn is_api_reference(&self) -> u32 { rt::bits_get(&raw const self.bits, 8, 1) as u32 }

    #[inline(always)]
    pub unsafe fn set_is_api_reference(&mut self, value: u32) { rt::bits_set(&raw mut self.bits, 8, 1, value as u32) }

    #[inline(always)]
    pub unsafe fn index(&self) -> u32 { rt::bits_get(&raw const self.bits, 9, 23) as u32 }

    #[inline(always)]
    pub unsafe fn set_index(&mut self, value: u32) { rt::bits_set(&raw mut self.bits, 9, 23, value as u32) }
}

impl EncodedExternalReference {
    #[inline]
    pub unsafe fn to_uint32(this: *const Self) -> u32 { *(this as *const u32) }

    #[inline]
    pub unsafe fn from_uint32(mut v: u32) -> Self { *(&raw mut v as *mut Self) }

    /// This ctor is needed to convert parameter types. We can't use bool/uint32_t
    /// as underlying member types since that messes with field packing on
    /// windows.
    #[inline]
    pub unsafe fn new(tag: u16, is_api_reference: bool, index: u32) -> Self {
        let mut this = Self { bits: 0 };
        this.set_tag(tag as u32);
        this.set_is_api_reference(is_api_reference as u32);
        this.set_index(index);
        // DCHECK(is_uint23(index));
        // DCHECK(is_uint8(tag));
        this
    }
}
