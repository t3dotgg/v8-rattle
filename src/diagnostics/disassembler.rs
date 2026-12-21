// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/disassembler.cc, src/diagnostics/disassembler.h

use crate::lib::ostream::ostream;
use crate::src::codegen::code_reference::CodeReference;
use crate::src::execution::isolate::Isolate;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Disassembler {
    pub _empty: u8,
}

impl Disassembler {
    pub unsafe fn decode(
        isolate: Ptr<Isolate>,
        os: Ptr<ostream>,
        begin: Ptr<u8>,
        end: Ptr<u8>,
        code: CodeReference,
        current_pc: usize,
        range_limit: usize,
    ) -> i32 {
        0
    }
}
