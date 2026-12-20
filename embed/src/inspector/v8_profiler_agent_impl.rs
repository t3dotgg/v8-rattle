// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-profiler-agent-impl.cc, src/inspector/v8-profiler-agent-impl.h
// What libv8.so has in another form than src/inspector/v8_profiler_agent_impl.rs, or alone.

use super::*;
use crate::include::v8_inspector::{StringBufferVtable, V8InspectorClientVtable};
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImplVtable;

pub unsafe fn resource_name_to_url(ret: *mut String16, inspector: *mut V8InspectorImpl, v8_name: Local<String>) {
    rt::object!(String16, name = to_protocol_string(V8InspectorImpl::isolate(inspector), v8_name));
    if inspector.is_null() {
        *ret = String16::new_move(name);
        return;
    }
    let object = V8InspectorImpl::client(inspector);
    rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, url = rt::same_bytes(((**(object as *const *const V8InspectorClientVtable)).resource_name_to_url)(object, &to_string_view(name))));
    if url.to_bool() {
        let object_2 = url.arrow() as *const StringBuffer;
        to_string16(ret, &((**(object_2 as *const *const StringBufferVtable)).string)(object_2));
    } else {
        *ret = String16::new_copy(name);
    }
}

pub unsafe fn current_debug_location(
    inspector: *mut V8InspectorImpl,
) -> unique_ptr<Location, default_delete<Location>> {
    rt::scoped!(unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>, stack_trace = V8StackTraceImpl::capture(V8InspectorImpl::debugger(inspector), 1));
    if !stack_trace.to_bool() || {
        let object = stack_trace.arrow() as *const V8StackTraceImpl;
        ((**(object as *const *const V8StackTraceImplVtable)).is_empty)(object)
    } {
        return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    {
        rt::temp!(t, LocationBuilder<0>);
        rt::temp!(t_2, String16);
        *t.p() = Location::create();
        LocationBuilder::<6>::build(LocationBuilder::<6>::set_column_number(
            LocationBuilder::<2>::set_line_number(
                LocationBuilder::<0>::set_script_id(t.live(), {
                    String16::from_integer(t_2.p(), {
                        let object = stack_trace.arrow() as *const V8StackTraceImpl;
                        ((**(object as *const *const V8StackTraceImplVtable)).top_script_id)(object)
                    });
                    t_2.live()
                }),
                {
                    let object = stack_trace.arrow() as *const V8StackTraceImpl;
                    ((**(object as *const *const V8StackTraceImplVtable)).top_line_number)(object)
                },
            ),
            {
                let object = stack_trace.arrow() as *const V8StackTraceImpl;
                ((**(object as *const *const V8StackTraceImplVtable)).top_column_number)(object)
            },
        ))
    }
}
