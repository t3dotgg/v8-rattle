// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/sstream

use crate::lib::sstream::stringstream;
use rt::{Place as _, Ptr, Text as _};

// Class template basic_stringstream [stringstream]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringstreamVtable {
    pub destroy: unsafe extern "C" fn(*mut stringstream),
    pub delete: unsafe extern "C" fn(*mut stringstream),
}
