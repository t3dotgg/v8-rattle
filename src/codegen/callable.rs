// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/callable.h

use crate::src::codegen::interface_descriptors::CallInterfaceDescriptor;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::code::Code;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Associates a body of code with an interface descriptor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Callable {
    pub code: Handle_2<Code>,
    pub descriptor: CallInterfaceDescriptor,
}

impl Callable {
    #[inline]
    pub unsafe fn new(code: Handle_2<Code>, descriptor: CallInterfaceDescriptor) -> Self { Self { code, descriptor } }

    #[inline]
    pub unsafe fn code(self) -> Handle_2<Code> { self.code }

    #[inline]
    pub unsafe fn descriptor(self) -> CallInterfaceDescriptor { self.descriptor }
}
