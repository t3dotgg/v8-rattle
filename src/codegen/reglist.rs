// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/reglist.h

use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use rt::{Place as _, Text as _};
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub const EMPTY_REG_LIST: RegListBase<Register> = RegListBase::<Register> { regs: 0, _of: PhantomData };

pub const ALLOCATABLE_GENERAL_REGISTERS: RegListBase<Register> =
    RegListBase::<Register> { regs: 39887, _of: PhantomData };

pub const EMPTY_DOUBLE_REG_LIST: RegListBase<XMMRegister> = RegListBase::<XMMRegister> { regs: 0, _of: PhantomData };

pub const ALLOCATABLE_DOUBLE_REGISTERS: RegListBase<XMMRegister> =
    RegListBase::<XMMRegister> { regs: 32767, _of: PhantomData };
