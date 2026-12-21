// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/snapshot-data.cc, src/snapshot/snapshot-data.h

use std::ptr;
use crate::lib::algorithm::fill_n;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::memory::{read_little_endian_value, write_little_endian_value};
use crate::src::base::numerics::safe_conversions::checked_cast_u32_usize;
use crate::src::base::vector::Vector;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::common::globals::UINT32_SIZE;
use crate::src::snapshot::serializer::Serializer;
use crate::src::utils::allocation::{delete_array, new_array};
use crate::src::utils::memcopy::copy_bytes;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializedData {
    pub vptr: Ptr<rt::Table>,
    pub data: Ptr<u8>,
    pub size: u32,
    pub owns_data: bool,
}

impl SerializedData {
    #[inline]
    pub unsafe fn with_data(data: Ptr<u8>, size: i32) -> Self {
        Self { vptr: Ptr::new(rt::table!(SERIALIZED_DATA_VTABLE)), data, size: size as u32, owns_data: false }
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(SERIALIZED_DATA_VTABLE)), data: Ptr::null(), size: 0, owns_data: false }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let this = Self {
            vptr: Ptr::new(rt::table!(SERIALIZED_DATA_VTABLE)),
            data: other.data,
            size: other.size,
            owns_data: other.owns_data,
        };
        // Ensure |other| will not attempt to destroy our data in destructor.
        other.m().owns_data = false;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SERIALIZED_DATA_VTABLE));
        if self.owns_data {
            delete_array(self.data);
        }
    }

    #[inline]
    pub unsafe fn get_magic_number(&self) -> u32 { self.get_header_value(Self::MAGIC_NUMBER_OFFSET) }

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
    pub unsafe fn set_header_value(&self, offset: u32, value: u32) {
        write_little_endian_value((self.data.raw() as usize).wrapping_add(offset as usize), value);
    }

    #[inline]
    pub unsafe fn get_header_value(&self, offset: u32) -> u32 {
        read_little_endian_value((self.data.raw() as usize).wrapping_add(offset as usize))
    }

    #[inline]
    pub unsafe fn set_magic_number(&self) { self.set_header_value(Self::MAGIC_NUMBER_OFFSET, Self::MAGIC_NUMBER); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializedDataVtable {
    pub destroy: unsafe fn(*mut SerializedData),
    pub delete: unsafe fn(*mut SerializedData),
}

pub static SERIALIZED_DATA_VTABLE: rt::Const<(rt::VTable<SerializedDataVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SerializedDataVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

/// Wrapper around reservation sizes and the serialization payload.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotData {
    pub base: SerializedData,
}

rt::derives!(SnapshotData, base: SerializedData);

impl SnapshotData {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SnapshotDataVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { SerializedData::destroy(self); }

    /// Used when consuming.
    #[inline]
    pub unsafe fn new(snapshot: Vector<u8>) -> Self {
        let mut this = Self { base: SerializedData::with_data(snapshot.begin(), snapshot.length()) };
        this.vptr = Ptr::new(rt::table!(SNAPSHOT_DATA_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn raw_data(&self) -> Vector<u8> { Vector::with_data(self.data, self.size as usize) }

    /// The header has no entries other than those of SerializedData.
    pub const HEADER_SIZE: u32 = SerializedData::TRUSTED_PAYLOAD_LENGTH_OFFSET + UINT32_SIZE as u32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotDataVtable {
    pub destroy: unsafe fn(*mut SnapshotData),
    pub delete: unsafe fn(*mut SnapshotData),
    pub payload: unsafe fn(*const SnapshotData) -> Vector<u8>,
}

impl rt::Destroy for SnapshotData {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotData) { SnapshotData::destroy(&*this) }
}

pub static SNAPSHOT_DATA_VTABLE: rt::Const<(rt::VTable<SnapshotDataVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SnapshotDataVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        payload: |p0| unsafe { (*p0).payload() },
    },
},));

impl SerializedData {
    pub unsafe fn allocate_data(&self, size: u32) {
        rt::dcheck!(!self.owns_data);
        self.m().data = new_array::<u8>(size as usize);
        self.m().size = size;
        self.m().owns_data = true;
    }

    /// Allocates a header of |header_size| bytes, of which only the magic number
    /// and payload lengths are set, followed by the trusted section, which starts
    /// with the external references, and then the untrusted section.
    pub unsafe fn allocate_with_payload(
        &self,
        header_size: u32,
        untrusted_payload: Ptr<vector<u8, allocator<u8>>>,
        external_references_payload: Ptr<vector<u8, allocator<u8>>>,
        trusted_payload: Ptr<vector<u8, allocator<u8>>>,
    ) {
        let trusted_length = external_references_payload.size().wrapping_add(trusted_payload.size());
        let payload_length = trusted_length.wrapping_add(untrusted_payload.size());
        self.allocate_data(checked_cast_u32_usize((header_size as usize).wrapping_add(payload_length)));
        fill_n(self.data, header_size, Ptr::to(&mut 0));
        self.set_magic_number();
        self.set_header_value(Self::PAYLOAD_LENGTH_OFFSET, checked_cast_u32_usize(payload_length));
        self.set_header_value(Self::TRUSTED_PAYLOAD_LENGTH_OFFSET, checked_cast_u32_usize(trusted_length));
        let mut end = self.data.offset(header_size as isize);
        let end = end.p();
        let append = move |bytes: Ptr<vector<u8, allocator<u8>>>| {
            if bytes.empty() {
                return;
            }
            copy_bytes(*end, bytes.data(), bytes.size());
            *end.m() = (*end).add(bytes.size());
        };
        append(external_references_payload);
        append(trusted_payload);
        append(untrusted_payload);
        // DCHECK_EQ(end, data + size);
    }
}

impl SnapshotData {
    /// Used when producing.
    pub unsafe fn construct(&self, serializer: Ptr<Serializer>) {
        let made = SerializedData::new();
        rt::copy_bytes(
            self.p().cast::<u8>(),
            made.p().cast::<u8>(),
            offset_of!(SerializedData, owns_data) + size_of::<bool>(),
        );
        self.m().vptr = Ptr::new(rt::table!(SNAPSHOT_DATA_VTABLE));
        let empty = vector::<u8, allocator<u8>>::new();
        let trusted = serializer.trusted_serializer();
        self.allocate_with_payload(
            Self::HEADER_SIZE,
            serializer.payload(),
            if !trusted.is_null() { trusted.external_references_payload() } else { empty.p() },
            if !trusted.is_null() { trusted.payload() } else { empty.p() },
        );
    }

    pub unsafe fn payload(&self) -> Vector<u8> {
        let payload = self.data.offset(Self::HEADER_SIZE as isize);
        let length = self.get_header_value(SerializedData::PAYLOAD_LENGTH_OFFSET);
        rt::dcheck!(self.data.offset(self.size as isize) == payload.offset(length as isize));
        Vector::with_data(payload, length as usize)
    }

    pub unsafe fn untrusted_payload(&self) -> Vector<u8> {
        let trusted_length = self.get_header_value(SerializedData::TRUSTED_PAYLOAD_LENGTH_OFFSET);
        let payload = self.data.offset(Self::HEADER_SIZE as isize).offset(trusted_length as isize);
        let length = self.get_header_value(SerializedData::PAYLOAD_LENGTH_OFFSET).wrapping_sub(trusted_length);
        rt::dcheck!(self.data.offset(self.size as isize) == payload.offset(length as isize));
        Vector::with_data(payload, length as usize)
    }

    pub unsafe fn trusted_payload(&self) -> Vector<u8> {
        let payload = self.data.offset(Self::HEADER_SIZE as isize);
        let length = self.get_header_value(SerializedData::TRUSTED_PAYLOAD_LENGTH_OFFSET);
        Vector::with_data(payload, length as usize)
    }
}
