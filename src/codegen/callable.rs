// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/callable.h

use crate::src::codegen::interface_descriptors::CallInterfaceDescriptor;
use crate::src::handles::handles::Handle;
use crate::src::objects::code::Code;

/// Associates a body of code with an interface descriptor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Callable {
    pub code_: Handle<Code>,
    pub descriptor_: CallInterfaceDescriptor,
}

impl Callable {
    #[inline]
    pub unsafe fn new(code: Handle<Code>, descriptor: CallInterfaceDescriptor) -> Self {
        Self { code_: code, descriptor_: descriptor }
    }

    #[inline]
    pub unsafe fn code(self) -> Handle<Code> { self.code_ }

    #[inline]
    pub unsafe fn descriptor(self) -> CallInterfaceDescriptor { self.descriptor_ }
}
