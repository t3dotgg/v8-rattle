// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/interface-types.h

use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::{Primitive, String_, Undefined};
use crate::include::v8_value::Value;

/// *
/// Defines location inside script.
/// Lines and columns are 0-based.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Location {
    pub line_number_: i32,
    pub column_number_: i32,
    pub is_empty_: bool,
}

impl Location {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).line_number_ = (*p1).line_number_;
        (*this).column_number_ = (*p1).column_number_;
        (*this).is_empty_ = (*p1).is_empty_;
        this
    }
}

pub type DebugAsyncActionType = u32;
pub const kDebugAwait: DebugAsyncActionType = 0;
pub const kDebugPromiseThen: DebugAsyncActionType = 1;
pub const kDebugPromiseCatch: DebugAsyncActionType = 2;
pub const kDebugPromiseFinally: DebugAsyncActionType = 3;
pub const kDebugWillHandle: DebugAsyncActionType = 4;
pub const kDebugDidHandle: DebugAsyncActionType = 5;
pub const kDebugStackTraceCaptured: DebugAsyncActionType = 6;

pub type BreakLocationType = u32;
pub const kCallBreakLocation: BreakLocationType = 0;
pub const kReturnBreakLocation: BreakLocationType = 1;
pub const kDebuggerStatementBreakLocation: BreakLocationType = 2;
pub const kCommonBreakLocation: BreakLocationType = 3;

pub type CoverageMode = i32;
pub mod coverage_mode {
    /// Make use of existing information in feedback vectors on the heap.
    /// Only return a yes/no result. Optimization and GC are not affected.
    /// Collecting best effort coverage does not reset counters.
    pub const kBestEffort: i32 = 0;
    /// Disable optimization and prevent feedback vectors from being garbage
    /// collected in order to preserve precise invocation counts. Collecting
    /// precise count coverage resets counters to get incremental updates.
    pub const kPreciseCount: i32 = 1;
    /// We are only interested in a yes/no result for the function. Optimization
    /// and GC can be allowed once a function has been invoked. Collecting
    /// precise binary coverage resets counters for incremental updates.
    pub const kPreciseBinary: i32 = 2;
    /// Similar to the precise coverage modes but provides coverage at a
    /// lower granularity. Design doc:
    /// https://docs.google.com/document/d/1wCydi2HEZRF0skDeLb6CH0abZnTyVo5Vz5u-jhwi7es
    pub const kBlockCount: i32 = 3;
    pub const kBlockBinary: i32 = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocation {
    pub base: Location,
    pub type_: BreakLocationType,
}

impl BreakLocation {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, line_number: i32, column_number: i32, type_: BreakLocationType) {
        Location::ctor_i32(this as *mut Location, line_number, column_number);
        (*this).type_ = type_;
    }

    #[inline]
    pub unsafe fn type_(self) -> BreakLocationType { self.type_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleCallArguments {
    pub isolate_: *mut Isolate,
    pub values_: *mut usize,
    pub length_: i32,
}

impl ConsoleCallArguments {
    #[inline]
    pub unsafe fn Length(this: *const Self) -> i32 { (*this).length_ }

    /// *
    /// Accessor for the available arguments. Returns `undefined` if the index
    /// is out of bounds.
    #[inline(always)]
    pub unsafe fn op_index(this: *const Self, i: i32) -> Local<Value> {
        // values_ points to the first argument.
        if i < 0 || (*this).length_ <= i {
            return Local::<Value>::new_T_373::<Primitive>(Undefined(Self::GetIsolate(this)));
        }
        Local::<Value>::FromSlot((*this).values_.offset(i as isize))
    }

    #[inline(always)]
    pub unsafe fn GetIsolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleContext {
    pub id_: i32,
    pub name_: Local<String_>,
}

impl ConsoleContext {
    #[inline]
    pub unsafe fn new_i32(id: i32, name: Local<String_>) -> Self { Self { id_: id, name_: name } }

    #[inline]
    pub unsafe fn new() -> Self { Self { id_: 0, name_: Local::<String_>::new() } }

    #[inline]
    pub unsafe fn id(self) -> i32 { self.id_ }

    #[inline]
    pub unsafe fn name(self) -> Local<String_> { self.name_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleDelegate_vtable {
    pub Trace: unsafe fn(*const ConsoleDelegate, *mut Visitor),
    pub Debug: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub Error: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub Info: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub Log: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub Warn: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub Dir: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub DirXml: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub Table: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub Trace_2: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub Group: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub GroupCollapsed: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub GroupEnd: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub Clear: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub Count: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub CountReset: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub Assert: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub Profile: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub ProfileEnd: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub Time: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub TimeLog: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub TimeEnd: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub TimeStamp: unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
    pub destroy: unsafe fn(*mut ConsoleDelegate),
    pub delete: unsafe fn(*mut ConsoleDelegate),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleDelegate {
    pub base: GarbageCollectedMixin,
}

pub static ConsoleDelegate_VTABLE: rt::Const<(rt::VTable<ConsoleDelegate_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConsoleDelegate_vtable {
        Trace: ConsoleDelegate::Trace,
        Debug: ConsoleDelegate::Debug,
        Error: ConsoleDelegate::Error,
        Info: ConsoleDelegate::Info,
        Log: ConsoleDelegate::Log,
        Warn: ConsoleDelegate::Warn,
        Dir: ConsoleDelegate::Dir,
        DirXml: ConsoleDelegate::DirXml,
        Table: ConsoleDelegate::Table,
        Trace_2: ConsoleDelegate::Trace_ConsoleCallArguments_ref,
        Group: ConsoleDelegate::Group,
        GroupCollapsed: ConsoleDelegate::GroupCollapsed,
        GroupEnd: ConsoleDelegate::GroupEnd,
        Clear: ConsoleDelegate::Clear,
        Count: ConsoleDelegate::Count,
        CountReset: ConsoleDelegate::CountReset,
        Assert: ConsoleDelegate::Assert,
        Profile: ConsoleDelegate::Profile,
        ProfileEnd: ConsoleDelegate::ProfileEnd,
        Time: ConsoleDelegate::Time,
        TimeLog: ConsoleDelegate::TimeLog,
        TimeEnd: ConsoleDelegate::TimeEnd,
        TimeStamp: ConsoleDelegate::TimeStamp,
        destroy: ConsoleDelegate::dtor,
        delete: |p0| unsafe {
            ConsoleDelegate::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ConsoleDelegate {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.base.vptr = &raw const ConsoleDelegate_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Debug(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn Debug_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).Debug)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn Error(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn Error_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).Error)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn Info(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn Info_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).Info)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn Log(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn Log_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).Log)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn Warn(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn Warn_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).Warn)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn Dir(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn Dir_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).Dir)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn DirXml(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn DirXml_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).DirXml)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn Table(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn Table_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).Table)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn Trace_ConsoleCallArguments_ref(
        this: *mut Self,
        args: *const ConsoleCallArguments,
        context: *const ConsoleContext,
    ) {
    }

    pub unsafe fn Trace_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).Trace_2)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn Group(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn Group_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).Group)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn GroupCollapsed(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn GroupCollapsed_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).GroupCollapsed)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn GroupEnd(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn GroupEnd_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).GroupEnd)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn Clear(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn Clear_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).Clear)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn Count(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn Count_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).Count)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn CountReset(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn CountReset_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).CountReset)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn Assert(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn Assert_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).Assert)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn Profile(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn Profile_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).Profile)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn ProfileEnd(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn ProfileEnd_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).ProfileEnd)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn Time(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn Time_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).Time)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn TimeLog(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn TimeLog_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).TimeLog)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn TimeEnd(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn TimeEnd_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).TimeEnd)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn TimeStamp(this: *mut Self, args: *const ConsoleCallArguments, context: *const ConsoleContext) {}

    pub unsafe fn TimeStamp_by_pointer(p0: *mut Self, p1: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        ((**(p0 as *const *const ConsoleDelegate_vtable)).TimeStamp)(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {}

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}
