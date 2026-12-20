// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/sha-256.cc, src/utils/sha-256.h

use crate::imports::sha256;

pub const SIZE_OF_SHA256_DIGEST: usize = 32;

pub const SIZE_OF_FORMATTED_SHA256_DIGEST: usize = SIZE_OF_SHA256_DIGEST * 2 + 1;

const _: () = assert!(SIZE_OF_SHA256_DIGEST == 32);

/// Convenience method. Returns digest address.
pub unsafe fn sha256_hash(data: *const rt::c_void, len: usize, digest: *mut u8) -> *const u8 {
    sha256(data as *const u8, len, digest)
}
