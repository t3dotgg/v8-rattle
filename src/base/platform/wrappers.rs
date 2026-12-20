// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/wrappers.h

use crate::imports;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;

#[inline]
pub unsafe fn fopen(filename: *const i8, mode: *const i8) -> *mut IOFILE { imports::fopen(filename, mode) }

#[inline]
pub unsafe fn fclose(stream: *mut IOFILE) -> i32 { imports::fclose(stream) }
