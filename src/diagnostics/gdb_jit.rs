// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/gdb-jit.h

use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734,
};
use crate::third_party::libc__::src::src::string::to_string_i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevVariableInfo {
    pub node_id: i32,
    pub spill_slot_index: i32,
    pub start_pc: i32,
}

#[inline]
pub unsafe fn GetMaglevGraphFilename(ret: *mut basic_string<i8>, func_name: *const basic_string<i8>, opt_id: i32) {
    {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
            t_1.p(),
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_2.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_3.p(), c"maglev-".as_ptr(), func_name);
                        t_3.live()
                    },
                    c"-".as_ptr(),
                );
                t_2.live()
            },
            {
                to_string_i32(t_4.p(), opt_id);
                t_4.live()
            },
        );
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c".mgl".as_ptr());
    }
}
