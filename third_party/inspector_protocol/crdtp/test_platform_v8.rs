// Copyright 2019 The V8 Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/test_platform_v8.cc

use crate::lib::span::span;
use crate::lib::string::{BasicStringU16, basic_string};
use crate::lib::vector::VectorU16Allocator;
use crate::src::inspector::v8_string_conversions;

// This file is V8 specific. It's not rolled from the upstream project.

// This file is V8 specific. It's not rolled from the upstream project.

pub unsafe fn utf16_to_utf8(ret: *mut basic_string<i8>, in_: span<u16, *const u16>) {
    v8_string_conversions::utf16_to_utf8(ret, in_.data(), in_.size());
}

pub unsafe fn utf8_to_utf16(ret: *mut VectorU16Allocator, in_: span<u8, *const u8>) {
    rt::object!(BasicStringU16, utf16 = v8_string_conversions::utf8_to_utf16(in_.data() as *const i8, in_.size()));
    VectorU16Allocator::construct_with_first_first::<*const u16, *const u16>(
        ret,
        BasicStringU16::data_mut(utf16),
        (BasicStringU16::data_mut(utf16) as *const u16).add(BasicStringU16::size(utf16)),
    );
}
