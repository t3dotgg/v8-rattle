// Copyright 2021 the V8 project authors. All rights reserved. Use of this
// source code is governed by a BSD-style license that can be found in the
// LICENSE file.
//
// From test/unittests/compiler/atomic-load-store-codegen-unittest.cc

use crate::src::codegen::machine_type::MachineType;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use crate::test_::unittests::compiler::atomic_load_store_codegen_unittest::AtomicLoadStoreCodegenTest;
use crate::test_::unittests::test_utils::TestWithIsolate;
use rt::{Place as _, Ptr, Text as _};

impl AtomicLoadStoreCodegenTest {
    #[inline]
    pub unsafe fn init_buffer_smi(&self, buffer: Ptr<TaggedSmi>, length: usize, type_: MachineType) {
        let buffer_size: usize = size_of::<TaggedSmi>().wrapping_mul(length);
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happening during load.
        let isolate = TestWithIsolate::i_isolate(self);
        let smi_view = buffer.add(0);
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i).m() = Smi::from_int(i.wrapping_add(buffer_size) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(buffer.add(0).cast::<rt::c_void>(), isolate.roots_table().cast::<rt::c_void>(), buffer_size);
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking any_tagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i).m() = Smi::from_int(i.wrapping_add(buffer_size) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }
}
