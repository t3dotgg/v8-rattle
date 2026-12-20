// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/snapshot-utils.cc

use crate::imports::Cr_z_adler32;
use crate::src::base::vector::base_Vector_d161b;

pub unsafe fn Checksum(payload: base_Vector_d161b<u8>) -> u32 {
    // Priming the adler32 call so it can see what CPU features are available.
    Cr_z_adler32(0, std::ptr::null::<u8>(), 0);
    Cr_z_adler32(0, payload.begin(), payload.length() as u32) as u32
}
