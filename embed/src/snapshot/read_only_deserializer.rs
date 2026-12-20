// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/read-only-deserializer.cc, src/snapshot/read-only-deserializer.h
// What libv8.so has in another form than src/snapshot/read_only_deserializer.rs, or alone.

use super::*;

pub unsafe extern "C" fn no_external_references_callback_c() { no_external_references_callback() }

impl ObjectPostProcessor {
    #[inline]
    pub unsafe fn get_any_external_reference_at(this: *const Self, index: i32, is_api_reference: bool) -> usize {
        if is_api_reference {
            let refs = Isolate::api_external_references((*this).isolate);
            let address: usize = if refs.is_null() {
                rt::fn_address(no_external_references_callback_c as unsafe extern "C" fn())
            } else {
                *refs.offset(index as isize) as usize
            };
            return address;
        }
        // Note we allow `address` to be NULL_ADDRESS since some of our tests
        // rely on this (e.g. when testing an incompletely initialized ER table).
        ExternalReferenceTable::address(Isolate::external_reference_table_unsafe((*this).isolate), index as u32)
    }
}
