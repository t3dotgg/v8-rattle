// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/read-only-serializer-deserializer.h

use crate::src::base::build_config::kPageSizeBits;
use crate::src::common::globals::{kBitsPerByte, kUInt32Size};
use crate::src::copies::base::macros::RoundUp_8_usize;

// Common functionality for RO serialization and deserialization.

pub type Bytecode = u32;
/// kAllocatePage parameters:
///   Uint30 page_index
///   Uint30 area_size_in_bytes
pub const kAllocatePage: Bytecode = 0;
/// kAllocatePageAt parameters:
///   Uint30 page_index
///   Uint30 area_size_in_bytes
///   Uint32 compressed_page_address
pub const kAllocatePageAt: Bytecode = 1;
///
/// kSegment parameters:
///   Uint30 page_index
///   Uint30 offset
///   Uint30 size_in_bytes
///   ... segment byte stream
pub const kSegment: Bytecode = 2;
///
/// kRelocateSegment parameters:
///   ... relocation byte stream
pub const kRelocateSegment: Bytecode = 3;
///
/// kReadOnlyRootsTable parameters:
///   IF_STATIC_ROOTS(... ro roots table slots)
pub const kReadOnlyRootsTable: Bytecode = 4;
///
pub const kFinalizeReadOnlySpace: Bytecode = 5;

/// Like std::vector<bool> but with a known underlying encoding.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitSet {
    pub size_in_bits_: usize,
    pub data_: *mut u8,
    pub owns_data_: bool,
}

impl BitSet {
    #[inline]
    pub unsafe fn new(size_in_bits: usize) -> Self {
        let mut this = Self { size_in_bits_: size_in_bits, data_: std::ptr::null_mut::<u8>(), owns_data_: false };
        let n_1 = Self::size_in_bytes(&raw const this);
        let p_2 = rt::operator_new(rt::array_size::<u8>(n_1, 0)) as *mut u8;
        p_2.write_bytes(0, n_1);
        this.data_ = p_2;
        this.owns_data_ = true;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).owns_data_ {
            if !(*this).data_.is_null() {
                rt::operator_delete((*this).data_ as *mut rt::c_void);
            }
        }
    }

    #[inline]
    pub unsafe fn size_in_bytes(this: *const Self) -> usize {
        RoundUp_8_usize((*this).size_in_bits_) / kBitsPerByte as usize
    }
}

/// Tagged slots need relocation after deserialization when V8_STATIC_ROOTS is
/// disabled.
///
/// Note this encoding works for all remaining build configs, in particular for
/// all supported kTaggedSize values.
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

    /// Shifted by kTaggedSizeLog2.
    #[inline(always)]
    pub unsafe fn offset(&self) -> u32 { rt::bits_get(&raw const self.bits, 14, 18) as u32 }

    #[inline(always)]
    pub unsafe fn set_offset(&mut self, value: u32) { rt::bits_set(&raw mut self.bits, 14, 18, value as u32) }
}

impl EncodedTagged {
    pub const kOffsetBits: i32 = kPageSizeBits;

    pub const kSize: i32 = kUInt32Size;

    /// Determines max number of RO pages.
    pub const kPageIndexBits: i32 = Self::kSize * 8 - Self::kOffsetBits;
}

const _: () = assert!(EncodedTagged::kSize as usize == size_of::<EncodedTagged>());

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
    pub unsafe fn ToUint32(this: *const Self) -> u32 { *(this as *const u32) }

    #[inline]
    pub unsafe fn FromUint32(mut v: u32) -> Self { *(&raw mut v as *mut Self) }

    /// This ctor is needed to convert parameter types. We can't use bool/uint32_t
    /// as underlying member types since that messes with field packing on
    /// windows.
    #[inline]
    pub unsafe fn new(tag: u16, is_api_reference: bool, index: u32) -> Self {
        let mut this = Self { bits: 0 };
        this.set_tag(tag as u32);
        this.set_is_api_reference(is_api_reference as u32);
        this.set_index(index);
        this
    }
}
