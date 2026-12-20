// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/data-view-ops.h

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DataViewOp {
    GetBigInt64,
    SetBigInt64,
    GetBigUint64,
    SetBigUint64,
    GetFloat32,
    SetFloat32,
    GetFloat64,
    SetFloat64,
    GetInt8,
    SetInt8,
    GetInt16,
    SetInt16,
    GetInt32,
    SetInt32,
    GetUint8,
    SetUint8,
    GetUint16,
    SetUint16,
    GetUint32,
    SetUint32,
    ByteLength,
}

impl DataViewOp {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::ByteLength as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn to_string(op: DataViewOp) -> *const i8 {
    match op {
        DataViewOp::GetBigInt64 => c"DataView.prototype.getBigInt64".as_ptr(),
        DataViewOp::SetBigInt64 => c"DataView.prototype.setBigInt64".as_ptr(),
        DataViewOp::GetBigUint64 => c"DataView.prototype.getBigUint64".as_ptr(),
        DataViewOp::SetBigUint64 => c"DataView.prototype.setBigUint64".as_ptr(),
        DataViewOp::GetFloat32 => c"DataView.prototype.getFloat32".as_ptr(),
        DataViewOp::SetFloat32 => c"DataView.prototype.setFloat32".as_ptr(),
        DataViewOp::GetFloat64 => c"DataView.prototype.getFloat64".as_ptr(),
        DataViewOp::SetFloat64 => c"DataView.prototype.setFloat64".as_ptr(),
        DataViewOp::GetInt8 => c"DataView.prototype.getInt8".as_ptr(),
        DataViewOp::SetInt8 => c"DataView.prototype.setInt8".as_ptr(),
        DataViewOp::GetInt16 => c"DataView.prototype.getInt16".as_ptr(),
        DataViewOp::SetInt16 => c"DataView.prototype.setInt16".as_ptr(),
        DataViewOp::GetInt32 => c"DataView.prototype.getInt32".as_ptr(),
        DataViewOp::SetInt32 => c"DataView.prototype.setInt32".as_ptr(),
        DataViewOp::GetUint8 => c"DataView.prototype.getUint8".as_ptr(),
        DataViewOp::SetUint8 => c"DataView.prototype.setUint8".as_ptr(),
        DataViewOp::GetUint16 => c"DataView.prototype.getUint16".as_ptr(),
        DataViewOp::SetUint16 => c"DataView.prototype.setUint16".as_ptr(),
        DataViewOp::GetUint32 => c"DataView.prototype.getUint32".as_ptr(),
        DataViewOp::SetUint32 => c"DataView.prototype.setUint32".as_ptr(),
        DataViewOp::ByteLength => c"get DataView.prototype.byteLength".as_ptr(),
    }
}
