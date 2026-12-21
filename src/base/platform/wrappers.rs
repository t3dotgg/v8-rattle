// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/wrappers.h

use crate::imports;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn fopen(filename: Ptr<i8>, mode: Ptr<i8>) -> Ptr<IOFILE> {
    Ptr::new(imports::fopen(filename.raw(), mode.raw()))
}

#[inline]
pub unsafe fn fclose(stream: Ptr<IOFILE>) -> i32 { imports::fclose(stream.raw()) }
