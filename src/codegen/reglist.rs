// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/reglist.h

use crate::src::codegen::reglist_base::{RegListBase_Register, RegListBase_XMMRegister};

pub const kEmptyRegList: RegListBase_Register = RegListBase_Register { regs_: 0 };

pub const kAllocatableGeneralRegisters: RegListBase_Register = RegListBase_Register { regs_: 39887 };

pub const kEmptyDoubleRegList: RegListBase_XMMRegister = RegListBase_XMMRegister { regs_: 0 };

pub const kAllocatableDoubleRegisters: RegListBase_XMMRegister = RegListBase_XMMRegister { regs_: 32767 };
