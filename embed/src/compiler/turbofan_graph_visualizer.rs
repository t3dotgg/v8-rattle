// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turbofan-graph-visualizer.cc, src/compiler/turbofan-graph-visualizer.h
// What libv8.so has in another form than src/compiler/turbofan_graph_visualizer.rs, or alone.

use super::*;
use crate::include::v8_platform::PlatformVtable;

impl GraphC1Visualizer {
    pub unsafe fn print_compilation(&self, info: Ptr<OptimizedCompilationInfo>) {
        let _tag = rt::scoped(GraphC1VisualizerTag::new(self.p(), c"compilation".p()));
        rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, name = info.get_debug_name());
        if info.is_optimizing() {
            self.print_string_property(c"name".p(), name.get());
            self.print_indent();
            print_str(
                print_str(print_str(print_str(self.os, c"method \"".p()), name.get()), c":".p())
                    .shl_i32(info.optimization_id()),
                c"\"\n".p(),
            );
        } else {
            self.print_string_property(c"name".p(), name.get());
            self.print_string_property(c"method".p(), c"stub".p());
        }
        self.print_long_property(c"date".p(), {
            let object = V8::get_current_platform();
            ((*object.cast::<Ptr<PlatformVtable>>()).current_clock_time_milliseconds)(object.raw())
        });
    }
}
