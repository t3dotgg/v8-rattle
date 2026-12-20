// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/x64/reglist-x64.h

use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::x64::register_x64::Register;

pub const kCallerSaved: RegListBase<Register> = RegListBase::<Register> { regs_: 4039, _of: std::marker::PhantomData };
