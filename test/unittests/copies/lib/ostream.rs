//===---------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ostream/basic_ostream.h

use crate::lib::ostream::{__put_character_sequence_2, ostream};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn print_i8(__os: Ptr<ostream>, mut __c: i8) -> Ptr<ostream> { __put_character_sequence_2(__os, __c.p(), 1) }
