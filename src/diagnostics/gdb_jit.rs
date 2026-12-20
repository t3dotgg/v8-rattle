// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/gdb-jit.h

use crate::lib::string::{add_str_copy, add_string, add_string_string, string};
use crate::third_party::libc__::src::src::string::to_string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevVariableInfo {
    pub node_id: i32,
    pub spill_slot_index: i32,
    pub start_pc: i32,
}

#[inline]
pub unsafe fn get_maglev_graph_filename(ret: *mut string, func_name: *const string, opt_id: i32) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        add_string_string(
            t_4.p(),
            {
                add_string(
                    t_2.p(),
                    {
                        add_str_copy(t.p(), c"maglev-".as_ptr(), func_name);
                        t.live()
                    },
                    c"-".as_ptr(),
                );
                t_2.live()
            },
            {
                to_string(t_3.p(), opt_id);
                t_3.live()
            },
        );
        add_string(ret, t_4.live(), c".mgl".as_ptr());
    }
}
