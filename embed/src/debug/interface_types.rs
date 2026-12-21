// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/interface-types.h
// What libv8.so has in another form than src/debug/interface_types.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleDelegateVtable {
    pub trace: unsafe extern "C" fn(*const ConsoleDelegate, *mut Visitor),
    pub debug: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub error: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub info: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub log: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub warn: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub dir: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub dir_xml: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub table: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub trace_2: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub group: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub group_collapsed: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub group_end: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub clear: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub count: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub count_reset: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub assert_: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub profile: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub profile_end: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub time: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub time_log: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub time_end: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub time_stamp: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub destroy: unsafe fn(*mut ConsoleDelegate),
    pub delete: unsafe fn(*mut ConsoleDelegate),
}

unsafe extern "C" fn console_delegate_vtable_trace(p0: *const ConsoleDelegate, p1: *mut Visitor) {
    (*p0).trace(Ptr::new(p1))
}

pub static CONSOLE_DELEGATE_VTABLE: rt::Const<(rt::VTable<ConsoleDelegateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConsoleDelegateVtable {
        trace: console_delegate_vtable_trace,
        debug: |p0, p1, p2| unsafe { (*p0).debug(Ptr::new(p1), Ptr::new(p2)) },
        error: |p0, p1, p2| unsafe { (*p0).error(Ptr::new(p1), Ptr::new(p2)) },
        info: |p0, p1, p2| unsafe { (*p0).info(Ptr::new(p1), Ptr::new(p2)) },
        log: |p0, p1, p2| unsafe { (*p0).log(Ptr::new(p1), Ptr::new(p2)) },
        warn: |p0, p1, p2| unsafe { (*p0).warn(Ptr::new(p1), Ptr::new(p2)) },
        dir: |p0, p1, p2| unsafe { (*p0).dir(Ptr::new(p1), Ptr::new(p2)) },
        dir_xml: |p0, p1, p2| unsafe { (*p0).dir_xml(Ptr::new(p1), Ptr::new(p2)) },
        table: |p0, p1, p2| unsafe { (*p0).table(Ptr::new(p1), Ptr::new(p2)) },
        trace_2: |p0, p1, p2| unsafe { (*p0).trace_console_call_arguments(Ptr::new(p1), Ptr::new(p2)) },
        group: |p0, p1, p2| unsafe { (*p0).group(Ptr::new(p1), Ptr::new(p2)) },
        group_collapsed: |p0, p1, p2| unsafe { (*p0).group_collapsed(Ptr::new(p1), Ptr::new(p2)) },
        group_end: |p0, p1, p2| unsafe { (*p0).group_end(Ptr::new(p1), Ptr::new(p2)) },
        clear: |p0, p1, p2| unsafe { (*p0).clear(Ptr::new(p1), Ptr::new(p2)) },
        count: |p0, p1, p2| unsafe { (*p0).count(Ptr::new(p1), Ptr::new(p2)) },
        count_reset: |p0, p1, p2| unsafe { (*p0).count_reset(Ptr::new(p1), Ptr::new(p2)) },
        assert_: |p0, p1, p2| unsafe { (*p0).assert(Ptr::new(p1), Ptr::new(p2)) },
        profile: |p0, p1, p2| unsafe { (*p0).profile(Ptr::new(p1), Ptr::new(p2)) },
        profile_end: |p0, p1, p2| unsafe { (*p0).profile_end(Ptr::new(p1), Ptr::new(p2)) },
        time: |p0, p1, p2| unsafe { (*p0).time(Ptr::new(p1), Ptr::new(p2)) },
        time_log: |p0, p1, p2| unsafe { (*p0).time_log(Ptr::new(p1), Ptr::new(p2)) },
        time_end: |p0, p1, p2| unsafe { (*p0).time_end(Ptr::new(p1), Ptr::new(p2)) },
        time_stamp: |p0, p1, p2| unsafe { (*p0).time_stamp(Ptr::new(p1), Ptr::new(p2)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));
