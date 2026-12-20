// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/data-view-ops.h

use crate::src::base::logging::V8_Fatal;

pub type DataViewOp = u8;
pub const kGetBigInt64: DataViewOp = 0;
pub const kSetBigInt64: DataViewOp = 1;
pub const kGetBigUint64: DataViewOp = 2;
pub const kSetBigUint64: DataViewOp = 3;
pub const kGetFloat32: DataViewOp = 4;
pub const kSetFloat32: DataViewOp = 5;
pub const kGetFloat64: DataViewOp = 6;
pub const kSetFloat64: DataViewOp = 7;
pub const kGetInt8: DataViewOp = 8;
pub const kSetInt8: DataViewOp = 9;
pub const kGetInt16: DataViewOp = 10;
pub const kSetInt16: DataViewOp = 11;
pub const kGetInt32: DataViewOp = 12;
pub const kSetInt32: DataViewOp = 13;
pub const kGetUint8: DataViewOp = 14;
pub const kSetUint8: DataViewOp = 15;
pub const kGetUint16: DataViewOp = 16;
pub const kSetUint16: DataViewOp = 17;
pub const kGetUint32: DataViewOp = 18;
pub const kSetUint32: DataViewOp = 19;
pub const kByteLength: DataViewOp = 20;

#[inline]
pub unsafe fn ToString(op: DataViewOp) -> *const i8 {
    match op {
        kGetBigInt64 => c"DataView.prototype.getBigInt64".as_ptr(),
        kSetBigInt64 => c"DataView.prototype.setBigInt64".as_ptr(),
        kGetBigUint64 => c"DataView.prototype.getBigUint64".as_ptr(),
        kSetBigUint64 => c"DataView.prototype.setBigUint64".as_ptr(),
        kGetFloat32 => c"DataView.prototype.getFloat32".as_ptr(),
        kSetFloat32 => c"DataView.prototype.setFloat32".as_ptr(),
        kGetFloat64 => c"DataView.prototype.getFloat64".as_ptr(),
        kSetFloat64 => c"DataView.prototype.setFloat64".as_ptr(),
        kGetInt8 => c"DataView.prototype.getInt8".as_ptr(),
        kSetInt8 => c"DataView.prototype.setInt8".as_ptr(),
        kGetInt16 => c"DataView.prototype.getInt16".as_ptr(),
        kSetInt16 => c"DataView.prototype.setInt16".as_ptr(),
        kGetInt32 => c"DataView.prototype.getInt32".as_ptr(),
        kSetInt32 => c"DataView.prototype.setInt32".as_ptr(),
        kGetUint8 => c"DataView.prototype.getUint8".as_ptr(),
        kSetUint8 => c"DataView.prototype.setUint8".as_ptr(),
        kGetUint16 => c"DataView.prototype.getUint16".as_ptr(),
        kSetUint16 => c"DataView.prototype.setUint16".as_ptr(),
        kGetUint32 => c"DataView.prototype.getUint32".as_ptr(),
        kSetUint32 => c"DataView.prototype.setUint32".as_ptr(),
        kByteLength => c"get DataView.prototype.byteLength".as_ptr(),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}
