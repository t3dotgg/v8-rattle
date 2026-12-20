// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/decoder.h
// What libv8.so has in another form than src/wasm/decoder.rs, or alone.

use super::*;

impl Decoder {
    #[inline(never)]
    pub unsafe fn verrorf(this: *mut Self, offset: u32, format: *const i8, va_: rt::Varargs) {
        // Only report the first error.
        if !Self::ok(this) {
            return;
        }
        rt::local!(buffer, array<i8, 256>);
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(&raw mut args as *mut rt::VaList, va_);
        let len = vsn_print_f(
            <span<i8>>::from_array_mut::<array<i8, 256>, 256>(buffer),
            format,
            &raw mut args as *mut __va_list_tag,
        );
        check_lt!(0, len, c"0 < len");
        WasmError::assign_move(
            &raw mut (*this).error,
            &mut rt::scoped(WasmError::with_offset(
                offset,
                &mut rt::scoped(string::with_s_and_n(
                    array::<i8, 256>::data_mut(buffer),
                    len as usize,
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ))
            .0,
        );
        Self::dyn_on_first_error(this);
    }
}
