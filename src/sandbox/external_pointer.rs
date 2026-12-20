// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/external-pointer-inl.h, src/sandbox/external-pointer.h

use crate::include::v8_internal::{ExternalPointerTag, TagRange, kNullAddress};
use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::codegen::external_reference::{ExternalReference, ExternalReference_Type};
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::sandbox::isolate::IsolateForSandbox;

impl internal_ExternalPointerMember_b9afb {
    #[inline]
    pub unsafe fn Init_24<const TAG: u16>(
        this: *mut Self,
        host_address: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        InitExternalPointerField::<TAG>(host_address, &raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }

    #[inline]
    pub unsafe fn load<const N: u16>(this: *const Self, isolate: IsolateForSandbox) -> usize {
        internal_ReadExternalPointerField_usize_IsolateForSandbox_209_9c1b7::<N>(
            &raw const (*this).storage_ as *const i8 as usize,
            isolate,
        )
    }

    #[inline]
    pub unsafe fn storage_address(this: *const Self) -> usize { &raw const (*this).storage_ as *const i8 as usize }
}

impl internal_ExternalPointerMember_231d9 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField::<58>(
            host_address,
            &raw mut (*this).storage_ as *mut i8 as usize,
            isolate,
            Self::RedirectValue(isolate, value),
        );
    }

    #[inline]
    pub unsafe fn load(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let value = Self::load_raw(this, isolate);
        if value == kNullAddress {
            return kNullAddress;
        }
        ExternalReference::UnwrapRedirection(value)
    }

    #[inline]
    pub unsafe fn store(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        Self::store_raw(this, isolate, Self::RedirectValue(isolate, value));
    }

    #[inline]
    pub unsafe fn load_raw(this: *const Self, isolate: IsolateForSandbox) -> usize {
        internal_ReadExternalPointerField_usize_IsolateForSandbox_209_c5885::<58>(
            &raw const (*this).storage_ as *const i8 as usize,
            isolate,
        )
    }

    #[inline]
    pub unsafe fn store_raw(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        WriteExternalPointerField::<58>(&raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }

    #[inline]
    pub unsafe fn RemoveCallbackRedirectionForSerialization(this: *mut Self, isolate: IsolateForSandbox) {
        Self::store_raw(this, isolate, Self::load(this, isolate));
    }

    #[inline]
    pub unsafe fn RestoreCallbackRedirectionAfterDeserialization(this: *mut Self, isolate: IsolateForSandbox) {
        Self::store(this, isolate, Self::load_raw(this, isolate));
    }

    #[inline]
    pub unsafe fn RedirectValue(isolate: IsolateForSandbox, value: usize) -> usize {
        if value == kNullAddress {
            return kNullAddress;
        }
        ExternalReference::Redirect(value, Self::kRedirectionType)
    }

    pub const kRedirectionType: ExternalReference_Type = ExternalReference::DIRECT_API_CALL;

    #[inline]
    pub unsafe fn storage_address(this: *mut Self) -> usize { &raw mut (*this).storage_ as *mut i8 as usize }
}

impl internal_ExternalPointerMember_b9afb {
    #[inline]
    pub unsafe fn store_1(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        WriteExternalPointerField::<1>(&raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }

    #[inline]
    pub unsafe fn load_encoded(this: *const Self) -> u32 {
        base_bit_cast_T_144_2b5b3::<[i8; 4], u32>(&raw const (*this).storage_)
    }

    #[inline]
    pub unsafe fn Init(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        Self::Init_24::<1>(this, host_address, isolate, value);
    }

    #[inline]
    pub unsafe fn store(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        Self::store_1(this, isolate, value);
    }
}

/// Creates and initializes an entry in the external pointer table and writes the
/// handle for that entry to the field.
#[inline(always)]
pub unsafe fn InitExternalPointerField<const TAG: u16>(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table = IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, TagRange::new(TAG));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(&raw mut isolate, TagRange::new(TAG), host_address),
        value,
        TAG,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomicImpl::<i32>::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_ExternalPointerTag(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    tag: ExternalPointerTag,
    value: usize,
) -> u32 {
    let table = IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, TagRange::new(tag));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(&raw mut isolate, TagRange::new(tag), host_address),
        value,
        tag,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomicImpl::<i32>::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn Relaxed_ReadExternalPointerHandle(field_address: usize) -> u32 {
    // Handles may be written to objects from other threads so the handle needs
    // to be loaded atomically. We assume that the access to the table cannot
    // be reordered before the load of the handle due to the data dependency
    // between the two accesses and therefore use relaxed memory ordering, but
    // technically we should use memory_order_consume here.
    let location = field_address as *mut u32;
    AsAtomicImpl::<i32>::Relaxed_Load_u32(location)
}

/// If pointer compression is enabled: reads the ExternalPointerHandle from the
/// field and loads the corresponding external pointer from the external pointer
/// table. If pointer compression is disabled: loads the external pointer from
/// the field.
///
/// This can be used for both regular and lazily-initialized external pointer
/// fields since lazily-initialized field will initially contain
/// kNullExternalPointerHandle, which is guaranteed to result in kNullAddress
/// being returned from the external pointer table.
#[inline(always)]
pub unsafe fn internal_ReadExternalPointerField_usize_IsolateForSandbox_209_c5885<const N: u16>(
    field_address: usize,
    mut isolate: IsolateForSandbox,
) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, TagRange { first: N, last: N }),
        handle,
        TagRange { first: N, last: N },
    )
}

#[inline(always)]
pub unsafe fn internal_ReadExternalPointerField_usize_IsolateForSandbox_209_9c1b7<const N: u16>(
    field_address: usize,
    mut isolate: IsolateForSandbox,
) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, TagRange { first: N, last: N }),
        handle,
        TagRange { first: N, last: N },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_ExternalPointerTagRange(
    field_address: usize,
    mut isolate: IsolateForSandbox,
    tag_range: TagRange,
) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, tag_range),
        handle,
        tag_range,
    )
}

/// If pointer compression is enabled: reads the ExternalPointerHandle from the
/// field and stores the external pointer to the corresponding entry in the
/// external pointer table. If pointer compression is disabled: stores the
/// external pointer to the field.
#[inline(always)]
pub unsafe fn WriteExternalPointerField<const TAG: u16>(
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Set(
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, TagRange::new(TAG)),
        handle,
        value,
        TAG,
    );
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct internal_ExternalPointerMember_b9afb {
    pub storage_: [i8; size_of::<u32>()],
}

/// Specialization of ExternalPointerMember for tags that need callback
/// redirection on the simulator.
///
/// Currently only supports a single tag instead of a tag range, since different
/// tags need different redirection types.
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct internal_ExternalPointerMember_231d9 {
    pub storage_: [i8; size_of::<u32>()],
}
