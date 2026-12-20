// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/sha-256.cc, src/utils/sha-256.h

use crate::imports::SHA256;

const _: () = assert!(kSizeOfSha256Digest == 32);

/// Convenience method. Returns digest address.
pub unsafe fn SHA256_hash(data: *const rt::c_void, len: usize, digest: *mut u8) -> *const u8 {
    SHA256(data as *const u8, len, digest)
}

pub const kSizeOfSha256Digest: usize = 32;

pub const kSizeOfFormattedSha256Digest: usize = kSizeOfSha256Digest * 2 + 1;
