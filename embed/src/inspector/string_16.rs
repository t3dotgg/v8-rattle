// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/string-16.cc, src/inspector/string-16.h
// What libv8.so has in another form than src/inspector/string_16.rs, or alone.

use super::*;

impl String16 {
    /// Instantiates a String16 in native endianness from UTF16 LE.
    /// On Big endian architectures, byte order needs to be flipped.
    pub unsafe fn from_utf16_le(ret: *mut Self, string_start: *const u16, length: usize) {
        // No need to do anything on little endian machines.
        Self::construct_with_size(ret, string_start, length);
    }

    /// Convenience methods.
    pub unsafe fn utf8(ret: *mut crate::lib::string::string, this: *const Self) {
        utf16_to_utf8(ret, u16string::data(&raw const (*this).m_impl), u16string::size(&raw const (*this).m_impl));
    }
}
