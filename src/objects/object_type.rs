// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/object-type.cc

use crate::src::base::logging::unreachable;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub unsafe fn check_object_type(raw_value: usize, raw_type: usize, raw_location: usize) -> usize { unreachable!() }
