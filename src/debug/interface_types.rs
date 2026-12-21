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
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().line_number = other.line_number;
        self.m().column_number = other.column_number;
        self.m().is_empty = other.is_empty;
        self.p()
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

rt::derives!(BreakLocation, base: Location);

impl BreakLocation {
    #[inline]
    pub unsafe fn construct(&self, line_number: i32, column_number: i32, type_: BreakLocationType) {
        Location::construct_with_line_number(self, line_number, column_number);
        self.m().type_ = type_;
    }

    #[inline]
    pub unsafe fn type_(self) -> BreakLocationType { self.type_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleCallArguments {
    pub isolate: Ptr<Isolate>,
    pub values: Ptr<usize>,
    pub length: i32,
}

impl ConsoleCallArguments {
    #[inline]
    pub unsafe fn length(&self) -> i32 { self.length }

    /// Accessor for the available arguments. Returns `undefined` if the index
    /// is out of bounds.
    #[inline(always)]
    pub unsafe fn index(&self, i: i32) -> Local<Value> {
        // values points to the first argument.
        if i < 0 || self.length <= i {
            return Local::from_local_primitive(undefined(self.get_isolate()));
        }
        rt::dcheck!(!self.values.is_null());
        Local::from_slot(self.values.offset(i as isize))
    }

    #[inline(always)]
    pub unsafe fn get_isolate(&self) -> Ptr<Isolate> { self.isolate }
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

rt::derives!(ConsoleDelegate, base: GarbageCollectedMixin);

impl ConsoleDelegate {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.vptr = Ptr::new(rt::table!(CONSOLE_DELEGATE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn debug(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn debug_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).debug)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn error(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn error_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).error)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn info(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn info_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).info)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn log(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn log_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).log)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn warn(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn warn_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).warn)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn dir(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn dir_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).dir)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn dir_xml(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn dir_xml_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).dir_xml)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn table(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn table_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).table)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn trace_console_call_arguments(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn trace_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).trace_2)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn group(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn group_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).group)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn group_collapsed(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn group_collapsed_by_pointer(
        p0: *mut Self,
        p1: *const ConsoleCallArguments,
        p2: *const ConsoleContext,
    ) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).group_collapsed)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn group_end(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn group_end_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).group_end)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn clear(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn clear_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).clear)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn count(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn count_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).count)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn count_reset(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn count_reset_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).count_reset)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn assert(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn assert_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).assert_)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn profile(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn profile_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).profile)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn profile_end(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn profile_end_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).profile_end)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn time(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn time_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).time)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn time_log(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn time_log_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).time_log)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn time_end(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn time_end_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).time_end)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn time_stamp(&self, args: Ptr<ConsoleCallArguments>, context: Ptr<ConsoleContext>) {}

    pub unsafe fn time_stamp_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((*Ptr::new(p0 as *mut Ptr<ConsoleDelegateVtable>)).time_stamp)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {}

    #[inline]
    pub unsafe fn destroy(&self) {}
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
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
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

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/debug/interface_types.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
