//
// The authors of this software are Rob Pike and Ken Thompson.
//              Copyright (c) 2002 by Lucent Technologies.
// Permission to use, copy, modify, and distribute this software for any
// purpose without fee is hereby granted, provided that this entire notice
// is included in all copies of any software which is or includes a copy
// or modification of this software and in all copies of the supporting
// documentation for such software.
// THIS SOFTWARE IS BEING PROVIDED "AS IS", WITHOUT ANY EXPRESS OR IMPLIED
// WARRANTY.  IN PARTICULAR, NEITHER THE AUTHORS NOR LUCENT TECHNOLOGIES MAKE ANY
// REPRESENTATION OR WARRANTY OF ANY KIND CONCERNING THE MERCHANTABILITY
// OF THIS SOFTWARE OR ITS FITNESS FOR ANY PARTICULAR PURPOSE.
//
// This file and rune.cc have been converted to compile as C++ code
// in name space re2.
//
// From third_party/re2/src/util/utf.h

use rt::{Place as _, Ptr, Text as _};

pub type Enum = u32;
pub const UT_FMAX: Enum = 4;
pub const RUNESYNC: Enum = 0x80;
pub const RUNESELF: Enum = 0x80;
pub const RUNEERROR: Enum = 0xFFFD;
pub const RUNEMAX: Enum = 0x10FFFF;
