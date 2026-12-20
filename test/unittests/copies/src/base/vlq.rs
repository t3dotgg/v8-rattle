// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vlq.h

use crate::lib::vector::VectorWasmType;
use crate::src::base::vlq::{vlq_convert_to_unsigned, vlq_encode_unsigned};

/// Encodes value using variable-length encoding and stores it using the passed
/// process_byte function.
#[inline]
pub unsafe fn vlq_encode(process_byte: *mut VLQEncodeClosure, value: i32) {
    let bits = vlq_convert_to_unsigned(value);
    vlq_encode_unsigned::<VLQEncodeClosure>(process_byte, bits);
}

/// Wrapper of vlq_encode for std::vector backed storage containers.
#[inline]
pub unsafe fn vlq_encode_u8(data: *mut VectorWasmType, value: i32) {
    vlq_encode(&mut VLQEncodeClosure { data }, value);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQEncodeClosure {
    pub data: *mut VectorWasmType,
}

impl VLQEncodeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, value: u8) { VectorWasmType::push_back_3((*this).data, value); }
}
