// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/external-pointer-inl.h

use crate::src::base::atomic_utils::AsAtomic32;
use crate::src::copies::include::v8_internal::ExternalPointerTagRange;
use crate::src::sandbox::external_pointer::ExternalPointerMember_77_95;
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::sandbox::isolate::IsolateForSandbox;

impl ExternalPointerMember_77_95 {
    #[inline]
    pub unsafe fn Init_77(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField_77(host_address, &raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_77(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(77));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(77),
            host_address,
        ),
        value,
        77,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}
