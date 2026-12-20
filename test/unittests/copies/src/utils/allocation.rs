// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/allocation.h

pub unsafe fn DeleteArray_const_u16(array: *const u16) {
    if !(array as *mut u16).is_null() {
        rt::operator_delete(array as *mut rt::c_void);
    }
}
