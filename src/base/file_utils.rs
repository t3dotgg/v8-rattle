// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/file-utils.cc

use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, make_unique_with_n};
use crate::src::base::platform::platform::OS;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn relative_path(exec_path: Ptr<i8>, name: Ptr<i8>) -> UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8> {
    rt::dcheck!(!exec_path.is_null());
    let mut basename_start: usize = rt::strlen(exec_path);
    while basename_start > 0 && !OS::is_directory_separator(*exec_path.add(basename_start - 1)) {
        basename_start -= 1;
    }
    let name_length: usize = rt::strlen(name);
    let mut buffer = make_unique_with_n::<i8>(basename_start.wrapping_add(name_length).wrapping_add(1));
    let _buffer = rt::guard(buffer.p());
    if basename_start > 0 {
        rt::memcpy(buffer.get().cast::<rt::c_void>(), exec_path.cast::<rt::c_void>(), basename_start);
    }
    rt::memcpy(buffer.get().add(basename_start).cast::<rt::c_void>(), name.cast::<rt::c_void>(), name_length);
    core::mem::forget(_buffer);
    buffer
}
