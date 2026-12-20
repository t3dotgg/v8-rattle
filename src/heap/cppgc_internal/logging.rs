// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/logging.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::{V8_Dcheck, V8_Fatal};

pub unsafe fn DCheckImpl(message: *const i8, loc: SourceLocation) { V8_Dcheck(message); }

pub unsafe fn FatalImpl(message: *const i8, loc: SourceLocation) -> ! {
    V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(message))
}
