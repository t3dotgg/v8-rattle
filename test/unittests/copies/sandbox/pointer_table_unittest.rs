// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/pointer-table-unittest.cc

use crate::src::sandbox::cppheap_pointer_table::{CppHeapPointerTable, CppHeapPointerTableEntry, CppHeapPointerTableSpace};
use crate::src::sandbox::external_pointer_table::{ExternalPointerTable, ExternalPointerTableEntry};
use crate::test_::unittests::sandbox::pointer_table_unittest::SpaceScope;

impl rt::Destroy for SpaceScope<CppHeapPointerTable, CppHeapPointerTableSpace> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpaceScope<CppHeapPointerTable, CppHeapPointerTableSpace>) {
        SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::destroy::<CppHeapPointerTableEntry>(this)
    }
}

impl rt::Destroy for SpaceScope<ExternalPointerTable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpaceScope<ExternalPointerTable>) {
        <SpaceScope<ExternalPointerTable>>::destroy::<ExternalPointerTableEntry>(this)
    }
}
