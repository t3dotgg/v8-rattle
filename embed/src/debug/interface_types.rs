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
    ConsoleDelegate::trace(p0, p1)
}

pub static CONSOLE_DELEGATE_VTABLE: rt::Const<(rt::VTable<ConsoleDelegateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConsoleDelegateVtable {
        trace: console_delegate_vtable_trace,
        debug: ConsoleDelegate::debug,
        error: ConsoleDelegate::error,
        info: ConsoleDelegate::info,
        log: ConsoleDelegate::log,
        warn: ConsoleDelegate::warn,
        dir: ConsoleDelegate::dir,
        dir_xml: ConsoleDelegate::dir_xml,
        table: ConsoleDelegate::table,
        trace_2: ConsoleDelegate::trace_console_call_arguments,
        group: ConsoleDelegate::group,
        group_collapsed: ConsoleDelegate::group_collapsed,
        group_end: ConsoleDelegate::group_end,
        clear: ConsoleDelegate::clear,
        count: ConsoleDelegate::count,
        count_reset: ConsoleDelegate::count_reset,
        assert_: ConsoleDelegate::assert,
        profile: ConsoleDelegate::profile,
        profile_end: ConsoleDelegate::profile_end,
        time: ConsoleDelegate::time,
        time_log: ConsoleDelegate::time_log,
        time_end: ConsoleDelegate::time_end,
        time_stamp: ConsoleDelegate::time_stamp,
        destroy: ConsoleDelegate::destroy,
        delete: |p0| unsafe {
            ConsoleDelegate::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));
