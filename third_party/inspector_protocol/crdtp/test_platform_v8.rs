// Copyright 2019 The V8 Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/test_platform_v8.cc

use crate::lib::memory::allocator;
use crate::lib::span::span;
use crate::lib::string::{string, u16string};
use crate::lib::vector::vector;
use crate::src::inspector::v8_string_conversions;
use rt::{Place as _, Ptr, Text as _};

// This file is V8 specific. It's not rolled from the upstream project.

// This file is V8 specific. It's not rolled from the upstream project.

pub unsafe fn utf16_to_utf8(ret: Ptr<string>, in_: span<u16>) {
    v8_string_conversions::utf16_to_utf8(ret, in_.data(), in_.size());
}

pub unsafe fn utf8_to_utf16(ret: Ptr<vector<u16, allocator<u16>>>, in_: span<u8>) {
    rt::object!(u16string, utf16 = v8_string_conversions::utf8_to_utf16(in_.data().cast(), in_.size()));
    *ret.m() = vector::with_first_first(utf16.data_mut(), utf16.data_mut().add(utf16.size()));
}
