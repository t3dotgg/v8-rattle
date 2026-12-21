// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/snapshot-utils.cc

use crate::imports::cr_z_adler32;
use crate::src::base::vector::Vector;
use rt::{Place as _, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub unsafe fn checksum(payload: Vector<u8>) -> u32 {
    // Priming the adler32 call so it can see what CPU features are available.
    cr_z_adler32(0, ptr::null(), 0);
    cr_z_adler32(0, payload.begin().raw(), payload.length() as u32) as u32
}
