// Copyright 2021 the V8 project authors. All rights reserved. Use of this
// source code is governed by a BSD-style license that can be found in the
// LICENSE file.
//
// From test/unittests/compiler/atomic-load-store-codegen-unittest.cc

use crate::src::codegen::machine_type::MachineType;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use crate::test_::unittests::compiler::atomic_load_store_codegen_unittest::AtomicLoadStoreCodegenTest;
use crate::test_::unittests::test_utils::TestWithIsolate;

impl AtomicLoadStoreCodegenTest {
    #[inline]
    pub unsafe fn init_buffer_smi(this: *mut Self, buffer: *mut TaggedSmi, length: usize, type_: MachineType) {
        let buffer_size: usize = size_of::<TaggedSmi>().wrapping_mul(length);
        // Tagged field loads require values to be properly tagged because of
        // pointer decompression that may be happening during load.
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let smi_view = buffer.add(0);
        if type_.IsTaggedSigned() {
            for i in 0..length {
                *smi_view.add(i) = Smi::from_int(i.wrapping_add(buffer_size) as i32 ^ 0xABCDEF0);
            }
        } else {
            rt::memcpy(
                buffer.add(0) as *mut rt::c_void,
                Isolate::roots_table(isolate) as *const rt::c_void,
                buffer_size,
            );
            if !type_.IsTaggedPointer() {
                // Also add some Smis if we are checking any_tagged case.
                for i in 0..length / 2 {
                    *smi_view.add(i) = Smi::from_int(i.wrapping_add(buffer_size) as i32 ^ 0xABCDEF0);
                }
            }
        }
    }
}
