// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turbofan-graph-visualizer.cc, src/compiler/turbofan-graph-visualizer.h
// What libv8.so has in another form than src/compiler/turbofan_graph_visualizer.rs, or alone.

use super::*;
use crate::include::v8_platform::PlatformVtable;

impl GraphC1Visualizer {
    pub unsafe fn print_compilation(this: *mut Self, info: *const OptimizedCompilationInfo) {
        let _tag = rt::scoped(GraphC1VisualizerTag::new(this, c"compilation".as_ptr()));
        rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, name = OptimizedCompilationInfo::get_debug_name(info));
        if OptimizedCompilationInfo::is_optimizing(info) {
            Self::print_string_property(this, c"name".as_ptr(), name.get());
            Self::print_indent(this);
            print_str(
                ostream::shl_i32(
                    print_str(print_str(print_str((*this).os, c"method \"".as_ptr()), name.get()), c":".as_ptr()),
                    OptimizedCompilationInfo::optimization_id(info),
                ),
                c"\"\n".as_ptr(),
            );
        } else {
            Self::print_string_property(this, c"name".as_ptr(), name.get());
            Self::print_string_property(this, c"method".as_ptr(), c"stub".as_ptr());
        }
        Self::print_long_property(this, c"date".as_ptr(), {
            let object = V8::get_current_platform();
            ((**(object as *const *const PlatformVtable)).current_clock_time_milliseconds)(object)
        });
    }
}
