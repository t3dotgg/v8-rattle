// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/decoder.h
// What libv8.so has in another form than src/wasm/decoder.rs, or alone.

use super::*;

impl Decoder {
    #[inline(never)]
    pub unsafe fn verrorf(&self, offset: u32, format: Ptr<i8>, va_: rt::Varargs) {
        // Only report the first error.
        if !self.ok() {
            return;
        }
        rt::local!(buffer, array<i8, 256>);
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(args.p().cast::<rt::VaList>(), va_);
        let len = vsnprintf(span::from_array_mut(buffer), format, args.p().cast());
        check_lt!(0, len, c"0 < len");
        self.error.assign_move(Ptr::to(
            &mut rt::scoped(WasmError::with_offset(
                offset,
                Ptr::to(
                    &mut rt::scoped(string::with_value_and_n(
                        buffer.data_mut(),
                        len as usize,
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            ))
            .0,
        ));
        self.dyn_on_first_error();
    }
}
