// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/snapshot-data.cc, src/snapshot/snapshot-data.h

use crate::lib::__vector::vector::vector_JsType;
use crate::src::base::memory::{ReadLittleEndianValue_usize, WriteLittleEndianValue_usize};
use crate::src::base::numerics::safe_conversions::checked_cast_u32_CheckOnFailure_usize;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::common::globals::kUInt32Size;
use crate::src::copies::lib::__algorithm::fill_n::fill_n_u8_ptr_u32_i32;
use crate::src::snapshot::serializer::Serializer;
use crate::src::snapshot::trusted_section_serializer::TrustedSectionSerializer;
use crate::src::utils::allocation::{NewArray, internal_DeleteArray_T_63_f1433};
use crate::src::utils::memcopy::CopyBytes;
use rt::offset_of;

impl SerializedData {
    pub unsafe fn AllocateData(this: *mut Self, size: u32) {
        (*this).data_ = NewArray::<u8>(size as usize);
        (*this).size_ = size;
        (*this).owns_data_ = true;
    }

    /// Allocates a header of |header_size| bytes, of which only the magic number
    /// and payload lengths are set, followed by the trusted section, which starts
    /// with the external references, and then the untrusted section.
    pub unsafe fn AllocateWithPayload(
        this: *mut Self,
        header_size: u32,
        untrusted_payload: *const vector_JsType,
        external_references_payload: *const vector_JsType,
        trusted_payload: *const vector_JsType,
    ) {
        let trusted_length =
            vector_JsType::size(external_references_payload).wrapping_add(vector_JsType::size(trusted_payload));
        let payload_length = trusted_length.wrapping_add(vector_JsType::size(untrusted_payload));
        Self::AllocateData(
            this,
            checked_cast_u32_CheckOnFailure_usize((header_size as usize).wrapping_add(payload_length)),
        );
        fill_n_u8_ptr_u32_i32((*this).data_, header_size, &0);
        Self::SetMagicNumber(this);
        Self::SetHeaderValue(this, Self::kPayloadLengthOffset, checked_cast_u32_CheckOnFailure_usize(payload_length));
        Self::SetHeaderValue(
            this,
            Self::kTrustedPayloadLengthOffset,
            checked_cast_u32_CheckOnFailure_usize(trusted_length),
        );
        let mut end = (*this).data_.offset(header_size as isize);
        let append = SerializedData_AllocateWithPayload_Lambda { end: &raw mut end };
        SerializedData_AllocateWithPayload_Lambda::call(&raw const append, external_references_payload);
        SerializedData_AllocateWithPayload_Lambda::call(&raw const append, trusted_payload);
        SerializedData_AllocateWithPayload_Lambda::call(&raw const append, untrusted_payload);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializedData_AllocateWithPayload_Lambda {
    pub end: *mut *mut u8,
}

impl SerializedData_AllocateWithPayload_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, bytes: *const vector_JsType) {
        if vector_JsType::empty(bytes) {
            return;
        }
        CopyBytes::<u8>(*(*this).end, vector_JsType::data_const(bytes), vector_JsType::size(bytes));
        *(*this).end = (*(*this).end).add(vector_JsType::size(bytes));
    }
}

impl SnapshotData {
    /// Used when producing.
    pub unsafe fn ctor(this: *mut Self, serializer: *const Serializer) {
        let made_1 = SerializedData::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(SerializedData, owns_data_) + size_of::<bool>(),
        );
        (*this).base.vptr = &raw const SnapshotData_VTABLE.0.0.slots as *const rt::Table;
        let empty = vector_JsType::new();
        let trusted = Serializer::trusted_serializer_const(serializer);
        SerializedData::AllocateWithPayload(
            this as *mut SerializedData,
            Self::kHeaderSize,
            Serializer::Payload(serializer),
            if !trusted.is_null() {
                TrustedSectionSerializer::ExternalReferencesPayload(trusted)
            } else {
                &raw const empty
            },
            if !trusted.is_null() { Serializer::Payload(trusted as *const Serializer) } else { &raw const empty },
        );
    }

    pub unsafe fn Payload(this: *const Self) -> base_Vector_d161b<u8> {
        let payload = (*this).base.data_.offset(Self::kHeaderSize as isize) as *const u8;
        let length =
            SerializedData::GetHeaderValue(this as *const SerializedData, SerializedData::kPayloadLengthOffset);
        base_Vector_d161b::<u8>::new_T_usize(payload, length as usize)
    }

    pub unsafe fn UntrustedPayload(this: *const Self) -> base_Vector_d161b<u8> {
        let trusted_length =
            SerializedData::GetHeaderValue(this as *const SerializedData, SerializedData::kTrustedPayloadLengthOffset);
        let payload =
            (*this).base.data_.offset(Self::kHeaderSize as isize).offset(trusted_length as isize) as *const u8;
        let length =
            SerializedData::GetHeaderValue(this as *const SerializedData, SerializedData::kPayloadLengthOffset)
                .wrapping_sub(trusted_length);
        base_Vector_d161b::<u8>::new_T_usize(payload, length as usize)
    }

    pub unsafe fn TrustedPayload(this: *const Self) -> base_Vector_d161b<u8> {
        let payload = (*this).base.data_.offset(Self::kHeaderSize as isize) as *const u8;
        let length =
            SerializedData::GetHeaderValue(this as *const SerializedData, SerializedData::kTrustedPayloadLengthOffset);
        base_Vector_d161b::<u8>::new_T_usize(payload, length as usize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializedData_vtable {
    pub destroy: unsafe fn(*mut SerializedData),
    pub delete: unsafe fn(*mut SerializedData),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializedData {
    pub vptr: *const rt::Table,
    pub data_: *mut u8,
    pub size_: u32,
    pub owns_data_: bool,
}

pub static SerializedData_VTABLE: rt::Const<(rt::VTable<SerializedData_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SerializedData_vtable {
        destroy: SerializedData::dtor,
        delete: |p0| unsafe {
            SerializedData::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl SerializedData {
    #[inline]
    pub unsafe fn new_u8_ptr(data: *mut u8, size: i32) -> Self {
        Self {
            vptr: &raw const SerializedData_VTABLE.0.0.slots as *const rt::Table,
            data_: data,
            size_: size as u32,
            owns_data_: false,
        }
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const SerializedData_VTABLE.0.0.slots as *const rt::Table,
            data_: std::ptr::null_mut::<u8>(),
            size_: 0,
            owns_data_: false,
        }
    }

    #[inline]
    pub unsafe fn new_SerializedData_ref(other: *mut Self) -> Self {
        let this = Self {
            vptr: &raw const SerializedData_VTABLE.0.0.slots as *const rt::Table,
            data_: (*other).data_,
            size_: (*other).size_,
            owns_data_: (*other).owns_data_,
        };
        // Ensure |other| will not attempt to destroy our data in destructor.
        (*other).owns_data_ = false;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const SerializedData_VTABLE.0.0.slots as *const rt::Table;
        if (*this).owns_data_ {
            internal_DeleteArray_T_63_f1433::<u8>((*this).data_);
        }
    }

    #[inline]
    pub unsafe fn GetMagicNumber(this: *const Self) -> u32 { Self::GetHeaderValue(this, Self::kMagicNumberOffset) }

    /// The header starts with uint32_t-sized entries:
    /// [0] magic number and (internal) external reference count
    /// [1] payload length, including the trusted section
    /// [2] trusted section length
    /// ... further header entries of subclasses, then the serialized payload
    pub const kMagicNumberOffset: u32 = 0;

    pub const kPayloadLengthOffset: u32 = Self::kMagicNumberOffset + kUInt32Size as u32;

    pub const kTrustedPayloadLengthOffset: u32 = Self::kPayloadLengthOffset + kUInt32Size as u32;

    pub const kMagicNumber: u32 = 0xC0DE0000 ^ ExternalReferenceTable::kSize as u32;
}

pub static SerializedData_kMagicNumber_: rt::Const<u32> = rt::Const::new(SerializedData::kMagicNumber);

impl SerializedData {
    #[inline]
    pub unsafe fn SetHeaderValue(this: *mut Self, offset: u32, value: u32) {
        WriteLittleEndianValue_usize::<u32>(((*this).data_ as usize).wrapping_add(offset as usize), value);
    }

    #[inline]
    pub unsafe fn GetHeaderValue(this: *const Self, offset: u32) -> u32 {
        ReadLittleEndianValue_usize::<u32>(((*this).data_ as usize).wrapping_add(offset as usize))
    }

    #[inline]
    pub unsafe fn SetMagicNumber(this: *mut Self) {
        Self::SetHeaderValue(this, Self::kMagicNumberOffset, Self::kMagicNumber);
    }
}

/// Wrapper around reservation sizes and the serialization payload.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotData {
    pub base: SerializedData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotData_vtable {
    pub destroy: unsafe fn(*mut SnapshotData),
    pub delete: unsafe fn(*mut SnapshotData),
    pub Payload: unsafe fn(*const SnapshotData) -> base_Vector_d161b<u8>,
}

impl rt::Destroy for SnapshotData {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotData) { SnapshotData::dtor(this) }
}

pub static SnapshotData_VTABLE: rt::Const<(rt::VTable<SnapshotData_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SnapshotData_vtable {
        destroy: SnapshotData::dtor,
        delete: |p0| unsafe {
            SnapshotData::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Payload: SnapshotData::Payload,
    },
},));

impl SnapshotData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SerializedData::dtor(this as *mut SerializedData); }

    /// Used when consuming.
    #[inline]
    pub unsafe fn new(snapshot: base_Vector_d161b<u8>) -> Self {
        let mut this = Self { base: SerializedData::new_u8_ptr(snapshot.begin() as *mut u8, snapshot.length()) };
        this.base.vptr = &raw const SnapshotData_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn RawData(this: *const Self) -> base_Vector_d161b<u8> {
        base_Vector_d161b::<u8>::new_T_usize((*this).base.data_, (*this).base.size_ as usize)
    }

    /// The header has no entries other than those of SerializedData.
    pub const kHeaderSize: u32 = SerializedData::kTrustedPayloadLengthOffset + kUInt32Size as u32;
}
