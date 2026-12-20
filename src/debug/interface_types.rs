// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/interface-types.h

use std::ptr;
use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::{String, undefined};
use crate::include::v8_value::Value;

/// Defines location inside script.
/// Lines and columns are 0-based.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Location {
    pub line_number: i32,
    pub column_number: i32,
    pub is_empty: bool,
}

impl Location {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).line_number = (*other).line_number;
        (*this).column_number = (*other).column_number;
        (*this).is_empty = (*other).is_empty;
        this
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DebugAsyncActionType {
    DebugAwait,
    DebugPromiseThen,
    DebugPromiseCatch,
    DebugPromiseFinally,
    DebugWillHandle,
    DebugDidHandle,
    DebugStackTraceCaptured,
}

impl DebugAsyncActionType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::DebugStackTraceCaptured as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BreakLocationType {
    CallBreakLocation,
    ReturnBreakLocation,
    DebuggerStatementBreakLocation,
    CommonBreakLocation,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CoverageMode {
    /// Make use of existing information in feedback vectors on the heap.
    /// Only return a yes/no result. Optimization and GC are not affected.
    /// Collecting best effort coverage does not reset counters.
    BestEffort,
    /// Disable optimization and prevent feedback vectors from being garbage
    /// collected in order to preserve precise invocation counts. Collecting
    /// precise count coverage resets counters to get incremental updates.
    PreciseCount,
    /// We are only interested in a yes/no result for the function. Optimization
    /// and GC can be allowed once a function has been invoked. Collecting
    /// precise binary coverage resets counters for incremental updates.
    PreciseBinary,
    /// Similar to the precise coverage modes but provides coverage at a
    /// lower granularity. Design doc:
    /// https://docs.google.com/document/d/1wCydi2HEZRF0skDeLb6CH0abZnTyVo5Vz5u-jhwi7es
    BlockCount,
    BlockBinary,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocation {
    pub base: Location,
    pub type_: BreakLocationType,
}

impl BreakLocation {
    #[inline]
    pub unsafe fn construct(this: *mut Self, line_number: i32, column_number: i32, type_: BreakLocationType) {
        Location::construct_with_line_number(this as *mut Location, line_number, column_number);
        (*this).type_ = type_;
    }

    #[inline]
    pub unsafe fn type_(self) -> BreakLocationType { self.type_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleCallArguments {
    pub isolate: *mut Isolate,
    pub values: *mut usize,
    pub length: i32,
}

impl ConsoleCallArguments {
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length }

    /// Accessor for the available arguments. Returns `undefined` if the index
    /// is out of bounds.
    #[inline(always)]
    pub unsafe fn index(this: *const Self, i: i32) -> Local<Value> {
        // values points to the first argument.
        if i < 0 || (*this).length <= i {
            return Local::from_local_primitive(undefined(Self::get_isolate(this)));
        }
        rt::dcheck!(!(*this).values.is_null());
        Local::from_slot((*this).values.offset(i as isize))
    }

    #[inline(always)]
    pub unsafe fn get_isolate(this: *const Self) -> *mut Isolate { (*this).isolate }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleContext {
    pub id: i32,
    pub name: Local<String>,
}

impl ConsoleContext {
    #[inline]
    pub unsafe fn with_id(id: i32, name: Local<String>) -> Self { Self { id, name } }

    #[inline]
    pub unsafe fn new() -> Self { Self { id: 0, name: Local::new() } }

    #[inline]
    pub unsafe fn id(self) -> i32 { self.id }

    #[inline]
    pub unsafe fn name(self) -> Local<String> { self.name }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleDelegate {
    pub base: GarbageCollectedMixin,
}

impl ConsoleDelegate {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.base.vptr = rt::table!(CONSOLE_DELEGATE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn debug(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn debug_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).debug)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn error(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn error_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).error)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn info(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn info_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).info)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn log(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn log_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).log)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn warn(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn warn_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).warn)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn dir(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn dir_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).dir)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn dir_xml(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn dir_xml_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).dir_xml)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn table(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn table_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).table)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn trace_console_call_arguments(
        this: *mut Self,
        args: *const ConsoleCallArguments,
        context: *const ConsoleContext,
    ) {
    }

    pub unsafe fn trace_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).trace_2)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn group(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn group_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).group)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn group_collapsed(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn group_collapsed_by_pointer(
        p0: *mut Self,
        p1: *const ConsoleCallArguments,
        p2: *const ConsoleContext,
    ) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).group_collapsed)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn group_end(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn group_end_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).group_end)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn clear_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).clear)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn count(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn count_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).count)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn count_reset(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn count_reset_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).count_reset)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn assert(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn assert_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).assert_)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn profile(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn profile_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).profile)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn profile_end(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn profile_end_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).profile_end)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn time(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn time_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).time)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn time_log(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn time_log_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).time_log)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn time_end(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn time_end_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).time_end)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn time_stamp(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn time_stamp_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegateVtable)).time_stamp)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {}

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleDelegateVtable {
    pub trace: unsafe fn(*const ConsoleDelegate, *mut Visitor),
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

#[cfg(not(feature = "libv8.so"))]
pub static CONSOLE_DELEGATE_VTABLE: rt::Const<(rt::VTable<ConsoleDelegateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConsoleDelegateVtable {
        trace: ConsoleDelegate::trace,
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

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/debug/interface_types.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
