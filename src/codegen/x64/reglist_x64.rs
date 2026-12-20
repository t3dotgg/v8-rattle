// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/x64/reglist-x64.h

use crate::src::codegen::reglist_base::RegListBase_Register;

pub const kCallerSaved: RegListBase_Register = RegListBase_Register { regs_: 4039 };
