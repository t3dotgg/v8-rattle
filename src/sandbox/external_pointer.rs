// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/external-pointer-inl.h, src/sandbox/external-pointer.h

use crate::include::v8_internal::{
    CppHeapPointerTagRange, EXTERNAL_STRING_RESOURCE_DATA_TAG, ExternalPointerTag, FUNCTION_TEMPLATE_INFO_CALLBACK_TAG,
    NULL_ADDRESS,
};
use crate::src::base::atomic_utils::{AsAtomic32, AsAtomicImplCastHelper};
use crate::src::base::logging::check;
use crate::src::base::macros::bit_cast;
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::sandbox::isolate::IsolateForSandbox;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{include::v8_internal::EXTERNAL_POINTER_NULL_TAG};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerMember {
    pub storage: rt::Room<u32>,
}

impl ExternalPointerMember {
    #[inline]
    pub unsafe fn init(&self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        self.init_as::<{ EXTERNAL_STRING_RESOURCE_DATA_TAG }>(host_address, isolate, value);
    }

    #[inline]
    pub unsafe fn store(&self, isolate: IsolateForSandbox, value: usize) {
        self.store_first_shared_external_pointer_tag(isolate, value);
    }

    #[inline]
    pub unsafe fn store_first_shared_external_pointer_tag(&self, isolate: IsolateForSandbox, value: usize) {
        write_external_pointer_field::<{ EXTERNAL_STRING_RESOURCE_DATA_TAG }>(
            self.storage.p().cast::<i8>().raw() as usize,
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn load_encoded(&self) -> u32 { bit_cast::<_, [i8; 4]>(self.storage.p().cast()) }

    #[inline]
    pub unsafe fn storage_address(&self) -> usize { self.storage.p().cast::<i8>().raw() as usize }

    #[inline]
    pub unsafe fn init_as<const TAG: u16>(&self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        init_external_pointer_field::<TAG>(host_address, self.storage.p().cast::<i8>().raw() as usize, isolate, value);
    }

    #[inline]
    pub unsafe fn load<const N: u16>(&self, isolate: IsolateForSandbox) -> usize {
        read_external_pointer_field::<N>(self.storage.p().cast::<i8>().raw() as usize, isolate)
    }
}

/// Specialization of ExternalPointerMember for tags that need callback
/// redirection on the simulator.
///
/// Currently only supports a single tag instead of a tag range, since different
/// tags need different redirection types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerMember_2 {
    pub storage: rt::Room<u32>,
}

impl ExternalPointerMember_2 {
    pub const REDIRECTION_TYPE: ExternalReferenceType = ExternalReferenceType::DIRECT_API_CALL;

    #[inline]
    pub unsafe fn storage_address(&self) -> usize { self.storage.p().cast::<i8>().raw() as usize }

    #[inline]
    pub unsafe fn init(&self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        init_external_pointer_field::<{ FUNCTION_TEMPLATE_INFO_CALLBACK_TAG }>(
            host_address,
            self.storage.p().cast::<i8>().raw() as usize,
            isolate,
            Self::redirect_value(isolate, value),
        );
    }

    #[inline]
    pub unsafe fn load(&self, isolate: IsolateForSandbox) -> usize {
        let value = self.load_raw(isolate);
        if !true {
            return value;
        }
        if value == NULL_ADDRESS {
            return NULL_ADDRESS;
        }
        ExternalReference::unwrap_redirection(value)
    }

    #[inline]
    pub unsafe fn store(&self, isolate: IsolateForSandbox, value: usize) {
        self.store_raw(isolate, Self::redirect_value(isolate, value));
    }

    #[inline]
    pub unsafe fn load_raw(&self, isolate: IsolateForSandbox) -> usize {
        read_external_pointer_field_2::<58>(self.storage.p().cast::<i8>().raw() as usize, isolate)
    }

    #[inline]
    pub unsafe fn store_raw(&self, isolate: IsolateForSandbox, value: usize) {
        write_external_pointer_field::<{ FUNCTION_TEMPLATE_INFO_CALLBACK_TAG }>(
            self.storage.p().cast::<i8>().raw() as usize,
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn remove_callback_redirection_for_serialization(&self, isolate: IsolateForSandbox) {
        check!(true, c"REDIRECT_CALLBACKS_BOOL");
        self.store_raw(isolate, self.load(isolate));
    }

    #[inline]
    pub unsafe fn restore_callback_redirection_after_deserialization(&self, isolate: IsolateForSandbox) {
        check!(true, c"REDIRECT_CALLBACKS_BOOL");
        self.store(isolate, self.load_raw(isolate));
    }

    #[inline]
    pub unsafe fn redirect_value(isolate: IsolateForSandbox, value: usize) -> usize {
        if !true {
            return value;
        }
        if value == NULL_ADDRESS {
            return NULL_ADDRESS;
        }
        ExternalReference::redirect(value, Self::REDIRECTION_TYPE)
    }
}

/// Creates and initializes an entry in the external pointer table and writes the
/// handle for that entry to the field.
#[inline(always)]
pub unsafe fn init_external_pointer_field<const TAG: u16>(
    host_address: usize,
    field_address: usize,
    isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table = isolate.get_external_pointer_table_for(CppHeapPointerTagRange::new(TAG));
    let handle = table.allocate_and_initialize_entry(
        isolate.get_external_pointer_table_space_for(CppHeapPointerTagRange::new(TAG), host_address),
        value,
        TAG,
    );
    // Use a release_store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = Ptr::new(field_address as *mut u32);
    AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn init_external_pointer_field_external_pointer_tag(
    host_address: usize,
    field_address: usize,
    isolate: IsolateForSandbox,
    tag: ExternalPointerTag,
    value: usize,
) -> u32 {
    rt::dcheck!(tag != EXTERNAL_POINTER_NULL_TAG);
    let table = isolate.get_external_pointer_table_for(CppHeapPointerTagRange::new(tag));
    let handle = table.allocate_and_initialize_entry(
        isolate.get_external_pointer_table_space_for(CppHeapPointerTagRange::new(tag), host_address),
        value,
        tag,
    );
    // Use a release_store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = Ptr::new(field_address as *mut u32);
    AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn relaxed_read_external_pointer_handle(field_address: usize) -> u32 {
    // Handles may be written to objects from other threads so the handle needs
    // to be loaded atomically. We assume that the access to the table cannot
    // be reordered before the load of the handle due to the data dependency
    // between the two accesses and therefore use relaxed memory ordering, but
    // technically we should use memory_order_consume here.
    let location = Ptr::new(field_address as *mut u32);
    AsAtomic32::relaxed_load_u32(location)
}

/// If pointer compression is enabled: reads the ExternalPointerHandle from the
/// field and loads the corresponding external pointer from the external pointer
/// table. If pointer compression is disabled: loads the external pointer from
/// the field.
///
/// This can be used for both regular and lazily-initialized external pointer
/// fields since lazily-initialized field will initially contain
/// NULL_EXTERNAL_POINTER_HANDLE, which is guaranteed to result in NULL_ADDRESS
/// being returned from the external pointer table.
#[inline(always)]
pub unsafe fn read_external_pointer_field_2<const N: u16>(field_address: usize, isolate: IsolateForSandbox) -> usize {
    let handle = relaxed_read_external_pointer_handle(field_address);
    isolate
        .get_external_pointer_table_for(CppHeapPointerTagRange { first: N, last: N })
        .get(handle, CppHeapPointerTagRange { first: N, last: N })
}

#[inline(always)]
pub unsafe fn read_external_pointer_field<const N: u16>(field_address: usize, isolate: IsolateForSandbox) -> usize {
    let handle = relaxed_read_external_pointer_handle(field_address);
    isolate
        .get_external_pointer_table_for(CppHeapPointerTagRange { first: N, last: N })
        .get(handle, CppHeapPointerTagRange { first: N, last: N })
}

#[inline(always)]
pub unsafe fn read_external_pointer_field_with_tag_range(
    field_address: usize,
    isolate: IsolateForSandbox,
    tag_range: CppHeapPointerTagRange,
) -> usize {
    rt::dcheck!(tag_range.first != EXTERNAL_POINTER_NULL_TAG);
    let handle = relaxed_read_external_pointer_handle(field_address);
    isolate.get_external_pointer_table_for(tag_range).get(handle, tag_range)
}

/// If pointer compression is enabled: reads the ExternalPointerHandle from the
/// field and stores the external pointer to the corresponding entry in the
/// external pointer table. If pointer compression is disabled: stores the
/// external pointer to the field.
#[inline(always)]
pub unsafe fn write_external_pointer_field<const TAG: u16>(
    field_address: usize,
    isolate: IsolateForSandbox,
    value: usize,
) {
    let handle = relaxed_read_external_pointer_handle(field_address);
    isolate.get_external_pointer_table_for(CppHeapPointerTagRange::new(TAG)).set(handle, value, TAG);
}
