// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/x64/disasm-x64.cc
// What libv8.so has in another form than src/diagnostics/x64/disasm_x64.rs, or alone.

use super::*;

impl DisassemblerX64 {
    pub unsafe fn append_to_buffer(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let buf = vector_of::<array<i8, 128>, i8>(&raw mut (*this).tmp_buffer).add((*this).tmp_buffer_pos as usize);
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(&raw mut args as *mut rt::VaList, va_);
        let result = vsn_print_f(<span<i8>>::from_r(buf), format, &raw mut args as *mut __va_list_tag);
        (*this).tmp_buffer_pos = (*this).tmp_buffer_pos.wrapping_add(result as u32);
    }
}
