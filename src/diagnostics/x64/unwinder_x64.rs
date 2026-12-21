// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/x64/unwinder-x64.cc

use crate::include::v8_unwinder::RegisterState;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn get_callee_saved_registers_from_entry_frame(fp: Ptr<rt::c_void>, register_state: Ptr<RegisterState>) {}
