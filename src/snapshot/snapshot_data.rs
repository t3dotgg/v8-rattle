// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/snapshot-data.cc, src/snapshot/snapshot-data.h

use crate::lib::algorithm::fill_n;
use crate::lib::vector::VectorWasmType;
use crate::src::base::memory::{read_little_endian_value, write_little_endian_value};
use crate::src::base::numerics::safe_conversions::checked_cast_u32_usize;
use crate::src::base::vector::ConstVector;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::common::globals::UINT32_SIZE;
use crate::src::snapshot::serializer::Serializer;
use crate::src::snapshot::trusted_section_serializer::TrustedSectionSerializer;
use crate::src::utils::allocation::{delete_array, new_array};
use crate::src::utils::memcopy::copy_bytes;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializedData {
    pub vptr: *const rt::Table,
    pub data: *mut u8,
    pub size: u32,
    pub owns_data: bool,
}

impl SerializedData {
    #[inline]
    pub unsafe fn with_data(data: *mut u8, size: i32) -> Self {
        Self {
            vptr: &raw const SERIALIZED_DATA_VTABLE.0.0.slots as *const rt::Table,
            data,
            size: size as u32,
            owns_data: false,
        }
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const SERIALIZED_DATA_VTABLE.0.0.slots as *const rt::Table,
            data: std::ptr::null_mut::<u8>(),
            size: 0,
            owns_data: false,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let this = Self {
            vptr: &raw const SERIALIZED_DATA_VTABLE.0.0.slots as *const rt::Table,
            data: (*other).data,
            size: (*other).size,
            owns_data: (*other).owns_data,
        };
        // Ensure |other| will not attempt to destroy our data in destructor.
        (*other).owns_data = false;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const SERIALIZED_DATA_VTABLE.0.0.slots as *const rt::Table;
        if (*this).owns_data {
            delete_array::<u8>((*this).data);
        }
    }

    #[inline]
    pub unsafe fn get_magic_number(this: *const Self) -> u32 { Self::get_header_value(this, Self::MAGIC_NUMBER_OFFSET) }

    /// The header starts with uint32_t-sized entries:
    /// [0] magic number and (internal) external reference count
    /// [1] payload length, including the trusted section
    /// [2] trusted section length
    /// ... further header entries of subclasses, then the serialized payload
    pub const MAGIC_NUMBER_OFFSET: u32 = 0;

    pub const PAYLOAD_LENGTH_OFFSET: u32 = Self::MAGIC_NUMBER_OFFSET + UINT32_SIZE as u32;

    pub const TRUSTED_PAYLOAD_LENGTH_OFFSET: u32 = Self::PAYLOAD_LENGTH_OFFSET + UINT32_SIZE as u32;

    pub const MAGIC_NUMBER: u32 = 0xC0DE0000 ^ ExternalReferenceTable::SIZE as u32;
}

pub static MAGIC_NUMBER_STATIC: rt::Const<u32> = rt::Const::new(SerializedData::MAGIC_NUMBER);

impl SerializedData {
    #[inline]
    pub unsafe fn set_header_value(this: *mut Self, offset: u32, value: u32) {
        write_little_endian_value::<u32>(((*this).data as usize).wrapping_add(offset as usize), value);
    }

    #[inline]
    pub unsafe fn get_header_value(this: *const Self, offset: u32) -> u32 {
        read_little_endian_value::<u32>(((*this).data as usize).wrapping_add(offset as usize))
    }

    #[inline]
    pub unsafe fn set_magic_number(this: *mut Self) {
        Self::set_header_value(this, Self::MAGIC_NUMBER_OFFSET, Self::MAGIC_NUMBER);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializedDataVtable {
    pub destroy: unsafe fn(*mut SerializedData),
    pub delete: unsafe fn(*mut SerializedData),
}

pub static SERIALIZED_DATA_VTABLE: rt::Const<(rt::VTable<SerializedDataVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SerializedDataVtable {
        destroy: SerializedData::destroy,
        delete: |p0| unsafe {
            SerializedData::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

/// Wrapper around reservation sizes and the serialization payload.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotData {
    pub base: SerializedData,
}

impl SnapshotData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SerializedData::destroy(this as *mut SerializedData); }

    /// Used when consuming.
    #[inline]
    pub unsafe fn new(snapshot: ConstVector<u8>) -> Self {
        let mut this = Self { base: SerializedData::with_data(snapshot.begin() as *mut u8, snapshot.length()) };
        this.base.vptr = &raw const SNAPSHOT_DATA_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn raw_data(this: *const Self) -> ConstVector<u8> {
        ConstVector::<u8>::with_data((*this).base.data, (*this).base.size as usize)
    }

    /// The header has no entries other than those of SerializedData.
    pub const HEADER_SIZE: u32 = SerializedData::TRUSTED_PAYLOAD_LENGTH_OFFSET + UINT32_SIZE as u32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotDataVtable {
    pub destroy: unsafe fn(*mut SnapshotData),
    pub delete: unsafe fn(*mut SnapshotData),
    pub payload: unsafe fn(*const SnapshotData) -> ConstVector<u8>,
}

impl rt::Destroy for SnapshotData {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotData) { SnapshotData::destroy(this) }
}

pub static SNAPSHOT_DATA_VTABLE: rt::Const<(rt::VTable<SnapshotDataVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SnapshotDataVtable {
        destroy: SnapshotData::destroy,
        delete: |p0| unsafe {
            SnapshotData::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        payload: SnapshotData::payload,
    },
},));

impl SerializedData {
    pub unsafe fn allocate_data(this: *mut Self, size: u32) {
        (*this).data = new_array::<u8>(size as usize);
        (*this).size = size;
        (*this).owns_data = true;
    }

    /// Allocates a header of |header_size| bytes, of which only the magic number
    /// and payload lengths are set, followed by the trusted section, which starts
    /// with the external references, and then the untrusted section.
    pub unsafe fn allocate_with_payload(
        this: *mut Self,
        header_size: u32,
        untrusted_payload: *const VectorWasmType,
        external_references_payload: *const VectorWasmType,
        trusted_payload: *const VectorWasmType,
    ) {
        let trusted_length =
            VectorWasmType::size(external_references_payload).wrapping_add(VectorWasmType::size(trusted_payload));
        let payload_length = trusted_length.wrapping_add(VectorWasmType::size(untrusted_payload));
        Self::allocate_data(this, checked_cast_u32_usize((header_size as usize).wrapping_add(payload_length)));
        fill_n::<*mut u8, u32, i32>((*this).data, header_size, &0);
        Self::set_magic_number(this);
        Self::set_header_value(this, Self::PAYLOAD_LENGTH_OFFSET, checked_cast_u32_usize(payload_length));
        Self::set_header_value(this, Self::TRUSTED_PAYLOAD_LENGTH_OFFSET, checked_cast_u32_usize(trusted_length));
        let mut end = (*this).data.offset(header_size as isize);
        let append = AllocateWithPayloadClosure { end: &raw mut end };
        AllocateWithPayloadClosure::call(&raw const append, external_references_payload);
        AllocateWithPayloadClosure::call(&raw const append, trusted_payload);
        AllocateWithPayloadClosure::call(&raw const append, untrusted_payload);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateWithPayloadClosure {
    pub end: *mut *mut u8,
}

impl AllocateWithPayloadClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, bytes: *const VectorWasmType) {
        if VectorWasmType::empty(bytes) {
            return;
        }
        copy_bytes::<u8>(*(*this).end, VectorWasmType::data_const(bytes), VectorWasmType::size(bytes));
        *(*this).end = (*(*this).end).add(VectorWasmType::size(bytes));
    }
}

impl SnapshotData {
    /// Used when producing.
    pub unsafe fn construct(this: *mut Self, serializer: *const Serializer) {
        let made = SerializedData::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(SerializedData, owns_data) + size_of::<bool>(),
        );
        (*this).base.vptr = &raw const SNAPSHOT_DATA_VTABLE.0.0.slots as *const rt::Table;
        let empty = VectorWasmType::new();
        let trusted = Serializer::trusted_serializer_const(serializer);
        SerializedData::allocate_with_payload(
            this as *mut SerializedData,
            Self::HEADER_SIZE,
            Serializer::payload(serializer),
            if !trusted.is_null() {
                TrustedSectionSerializer::external_references_payload(trusted)
            } else {
                &raw const empty
            },
            if !trusted.is_null() { Serializer::payload(trusted as *const Serializer) } else { &raw const empty },
        );
    }

    pub unsafe fn payload(this: *const Self) -> ConstVector<u8> {
        let payload = (*this).base.data.offset(Self::HEADER_SIZE as isize) as *const u8;
        let length =
            SerializedData::get_header_value(this as *const SerializedData, SerializedData::PAYLOAD_LENGTH_OFFSET);
        ConstVector::with_data(payload, length as usize)
    }

    pub unsafe fn untrusted_payload(this: *const Self) -> ConstVector<u8> {
        let trusted_length = SerializedData::get_header_value(
            this as *const SerializedData,
            SerializedData::TRUSTED_PAYLOAD_LENGTH_OFFSET,
        );
        let payload = (*this).base.data.offset(Self::HEADER_SIZE as isize).offset(trusted_length as isize) as *const u8;
        let length =
            SerializedData::get_header_value(this as *const SerializedData, SerializedData::PAYLOAD_LENGTH_OFFSET)
                .wrapping_sub(trusted_length);
        ConstVector::with_data(payload, length as usize)
    }

    pub unsafe fn trusted_payload(this: *const Self) -> ConstVector<u8> {
        let payload = (*this).base.data.offset(Self::HEADER_SIZE as isize) as *const u8;
        let length = SerializedData::get_header_value(
            this as *const SerializedData,
            SerializedData::TRUSTED_PAYLOAD_LENGTH_OFFSET,
        );
        ConstVector::with_data(payload, length as usize)
    }
}
