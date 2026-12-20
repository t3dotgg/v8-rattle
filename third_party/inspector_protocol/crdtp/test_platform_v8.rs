// Copyright 2019 The V8 Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/test_platform_v8.cc

use crate::lib::string::string;
use crate::src::copies::lib::__vector::vector::__Cr_vector_u16_afb8d;
use crate::src::copies::lib::span::{span_const_u16, span_const_u8};
use crate::src::copies::lib::string::u16string;

pub unsafe fn UTF16ToUTF8(ret: *mut string, in_: span_const_u16) {
    crate::src::inspector::v8_string_conversions::UTF16ToUTF8(ret, in_.data(), in_.size());
}

pub unsafe fn UTF8ToUTF16(ret: *mut __Cr_vector_u16_afb8d, in_: span_const_u8) {
    rt::local!(utf16, u16string);
    crate::src::inspector::v8_string_conversions::UTF8ToUTF16(utf16, in_.data() as *const i8, in_.size());
    let _utf16 = rt::guard(utf16);
    __Cr_vector_u16_afb8d::ctor_const_u16_ptr_0(
        ret,
        u16string::data(utf16),
        (u16string::data(utf16) as *const u16).add(u16string::size(utf16)),
    );
}
