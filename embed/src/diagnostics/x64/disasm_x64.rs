// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/x64/disasm-x64.cc
// What libv8.so has in another form than src/diagnostics/x64/disasm_x64.rs, or alone.

use super::*;

impl DisassemblerX64 {
    pub unsafe fn append_to_buffer(&self, format: Ptr<i8>, va_: rt::Varargs) {
        let buf = vector_of_array(self.tmp_buffer.p()).add(self.tmp_buffer_pos as usize);
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(args.p().cast::<rt::VaList>(), va_);
        let result = vsnprintf(span::from_value(buf), format, args.p().cast());
        self.m().tmp_buffer_pos = self.tmp_buffer_pos.wrapping_add(result as u32);
    }
}
