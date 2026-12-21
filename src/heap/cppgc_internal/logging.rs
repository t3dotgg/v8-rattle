// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/logging.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::{v8_dcheck, v8_fatal};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn d_check_impl(message: Ptr<i8>, loc: SourceLocation) { v8_dcheck(message); }

pub unsafe fn fatal_impl(message: Ptr<i8>, loc: SourceLocation) -> ! {
    v8_fatal(c"Check failed: %s.".p(), rt::va!(message))
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/logging.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
