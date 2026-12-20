// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/x64/register-x64.h

use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::x64::register_x64::Register;

/// Assign |source| value to |no_reg| and return the |source|'s previous value.
#[inline]
pub unsafe fn ReassignRegister_Register(source: *mut Register) -> Register {
    let result = *source;
    *source = RegisterBase::<Register>::internal_no_reg_c6fc0();
    result
}
