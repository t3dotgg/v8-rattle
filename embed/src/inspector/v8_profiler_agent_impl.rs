// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-profiler-agent-impl.cc, src/inspector/v8-profiler-agent-impl.h
// What libv8.so has in another form than src/inspector/v8_profiler_agent_impl.rs, or alone.

use super::*;
use crate::include::v8_inspector::{StringBufferVtable, StringView, V8InspectorClientVtable};
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImplVtable;

pub unsafe fn resource_name_to_url(ret: Ptr<String16>, inspector: Ptr<V8InspectorImpl>, v8_name: Local<String>) {
    rt::object!(String16, name = to_protocol_string(inspector.isolate(), v8_name));
    if inspector.is_null() {
        *ret.m() = String16::new_move(name);
        return;
    }
    let object = inspector.client();
    rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, url = rt::same_bytes(((*object.cast::<Ptr<V8InspectorClientVtable>>()).resource_name_to_url)(object.raw(), Ptr::to(&mut to_string_view(name)).raw())));
    if url.to_bool() {
        let object_2 = url.arrow();
        to_string16(
            ret,
            Ptr::to(&mut rt::same_bytes::<_, StringView>(((*object_2.cast::<Ptr<StringBufferVtable>>()).string)(
                object_2.raw(),
            ))),
        );
    } else {
        *ret.m() = String16::new_copy(name);
    }
}

pub unsafe fn current_debug_location(
    inspector: Ptr<V8InspectorImpl>,
) -> unique_ptr<Location, default_delete<Location>> {
    rt::scoped!(unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>, stack_trace = V8StackTraceImpl::capture(inspector.debugger(), 1));
    if !stack_trace.to_bool() || {
        let object = stack_trace.arrow();
        ((*object.cast::<Ptr<V8StackTraceImplVtable>>()).is_empty)(object.raw())
    } {
        return unique_ptr::from_ptrrtcvoid(Ptr::null());
    }
    rt::scoped!(LocationBuilder<0>, t = Location::create());
    rt::temp!(t_2, String16);
    t.set_script_id({
        let object = stack_trace.arrow();
        String16::from_integer(t_2.p(), ((*object.cast::<Ptr<V8StackTraceImplVtable>>()).top_script_id)(object.raw()));
        t_2.live()
    })
    .set_line_number({
        let object = stack_trace.arrow();
        ((*object.cast::<Ptr<V8StackTraceImplVtable>>()).top_line_number)(object.raw())
    })
    .set_column_number({
        let object = stack_trace.arrow();
        ((*object.cast::<Ptr<V8StackTraceImplVtable>>()).top_column_number)(object.raw())
    })
    .build()
}
