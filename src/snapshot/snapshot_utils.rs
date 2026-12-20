// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/snapshot-utils.cc

use crate::imports::cr_z_adler32;
use crate::src::base::vector::ConstVector;

pub unsafe fn checksum(payload: ConstVector<u8>) -> u32 {
    // Priming the adler32 call so it can see what CPU features are available.
    cr_z_adler32(0, std::ptr::null::<u8>(), 0);
    cr_z_adler32(0, payload.begin(), payload.length() as u32) as u32
}
