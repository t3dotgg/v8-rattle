// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/wrappers.h

use crate::imports::{fclose, fopen};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;

#[inline]
pub unsafe fn Fopen(filename: *const i8, mode: *const i8) -> *mut _IO_FILE { fopen(filename, mode) }

#[inline]
pub unsafe fn Fclose(stream: *mut _IO_FILE) -> i32 { fclose(stream) }
