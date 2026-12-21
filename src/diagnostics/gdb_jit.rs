// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/gdb-jit.h

use crate::lib::string::{add_str_copy, add_string, add_string_string, string};
use crate::third_party::libc__::src::src::string::to_string;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevVariableInfo {
    pub node_id: i32,
    pub spill_slot_index: i32,
    pub start_pc: i32,
}

#[inline]
pub unsafe fn get_maglev_graph_filename(ret: Ptr<string>, func_name: Ptr<string>, opt_id: i32) {
    rt::object!(string, t = add_str_copy(c"maglev-".p(), func_name));
    rt::object!(string, t_2 = add_string(t, c"-".p()));
    rt::temp!(t_3, string);
    rt::object!(
        string,
        t_4 = add_string_string(t_2, {
            to_string(t_3.p().raw(), opt_id);
            t_3.live()
        })
    );
    add_string(ret, t_4, c".mgl".p());
}
