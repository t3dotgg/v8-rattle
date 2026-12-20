// Copyright 2019 The V8 Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/test_platform_v8.cc

use crate::lib::__vector::vector::vector_u16;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::{basic_string, u16string};

// This file is V8 specific. It's not rolled from the upstream project.

// This file is V8 specific. It's not rolled from the upstream project.

pub unsafe fn UTF16ToUTF8(ret: *mut basic_string<i8>, in_: __Cr_span_af3c9<u16, *const u16>) {
    crate::src::inspector::v8_string_conversions::UTF16ToUTF8(ret, in_.data(), in_.size());
}

pub unsafe fn UTF8ToUTF16(ret: *mut vector_u16, in_: __Cr_span_af3c9<u8, *const u8>) {
    rt::local!(utf16, u16string);
    crate::src::inspector::v8_string_conversions::UTF8ToUTF16(utf16, in_.data() as *const i8, in_.size());
    let _utf16 = rt::guard(utf16);
    vector_u16::__Cr_ctor_T_T_211_ffbdf(
        ret,
        u16string::__Cr_data_74563(utf16),
        (u16string::__Cr_data_74563(utf16) as *const u16).add(u16string::__Cr_size_const_46945(utf16)),
    );
}
