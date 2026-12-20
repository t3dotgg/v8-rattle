// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/file-utils.cc

use crate::lib::__memory::unique_ptr::{make_unique_usize, unique_ptr_i8_array};
use crate::src::base::platform::platform::OS;

pub unsafe fn RelativePath(exec_path: *const i8, name: *const i8) -> unique_ptr_i8_array {
    let mut basename_start: usize = rt::strlen(exec_path);
    while basename_start > 0 && !OS::isDirectorySeparator(*exec_path.add(basename_start.wrapping_sub(1))) {
        basename_start = basename_start.wrapping_sub(1);
    }
    let name_length: usize = rt::strlen(name);
    let mut buffer = make_unique_usize::<i8>(basename_start.wrapping_add(name_length).wrapping_add(1));
    let _buffer = rt::guard(&raw mut buffer);
    if basename_start > 0 {
        rt::memcpy(buffer.get() as *mut rt::c_void, exec_path as *const rt::c_void, basename_start);
    }
    rt::memcpy(buffer.get().add(basename_start) as *mut rt::c_void, name as *const rt::c_void, name_length);
    core::mem::forget(_buffer);
    buffer
}
