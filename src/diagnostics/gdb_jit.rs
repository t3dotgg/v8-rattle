// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/gdb-jit.h

use crate::lib::string::{add_move_move, add_move_str, add_str, basic_string};
use crate::third_party::libc__::src::src::string::to_string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevVariableInfo {
    pub node_id: i32,
    pub spill_slot_index: i32,
    pub start_pc: i32,
}

#[inline]
pub unsafe fn get_maglev_graph_filename(ret: *mut basic_string<i8>, func_name: *const basic_string<i8>, opt_id: i32) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        add_move_move(
            t_4.p(),
            {
                add_move_str(
                    t_2.p(),
                    {
                        add_str(t.p(), c"maglev-".as_ptr(), func_name);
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
        add_move_str(ret, t_4.live(), c".mgl".as_ptr());
    }
}
