// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/reglist.h

use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};

pub const kEmptyRegList: RegListBase<Register> = RegListBase::<Register> { regs_: 0, _of: std::marker::PhantomData };

pub const kAllocatableGeneralRegisters: RegListBase<Register> =
    RegListBase::<Register> { regs_: 39887, _of: std::marker::PhantomData };

pub const kEmptyDoubleRegList: RegListBase<XMMRegister> =
    RegListBase::<XMMRegister> { regs_: 0, _of: std::marker::PhantomData };

pub const kAllocatableDoubleRegisters: RegListBase<XMMRegister> =
    RegListBase::<XMMRegister> { regs_: 32767, _of: std::marker::PhantomData };
