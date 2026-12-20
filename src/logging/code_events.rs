// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/code-events.h

use crate::lib::algorithm::find_ptr___wrap_iter_2;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorLogEventListener;
use crate::src::base::flags::FlagsPropertyHandlerFlags;
use crate::src::base::platform::mutex::{LockGuard, RecursiveMutex};
use crate::src::base::vector::ConstVector;
use crate::src::common::globals::DeoptimizeKind;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::name::Name;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::wasm::wasm_code_manager::WasmCode;

// Note that 'Native' cases for functions and scripts are mapped onto
// original tags when writing to the log.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogEventListener {
    pub vptr: *const rt::Table,
}

impl LogEventListener {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const LOG_EVENT_LISTENER_VTABLE.0.0.slots as *const rt::Table } }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LogEventListenerEvent {
    CodeCreation,
    CodeDisableOpt,
    CodeMove,
    CodeDeopt,
    CodeDelete,
    CodeMovingGC,
    SharedFuncMove,
    SnapshotCodeName,
    Tick,
    Length,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CodeTag {
    Builtin,
    Callback,
    Eval,
    Function,
    Handler,
    BytecodeHandler,
    RegExp,
    Script,
    Stub,
    NativeFunction,
    NativeScript,
    Length,
}

impl CodeTag {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn code_tag(number: u8) -> Self {
        if !matches!(number, 0..=11) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl LogEventListener {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn is_listening_to_code_events(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn allows_code_compaction(this: *mut Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogEventListenerVtable {
    pub destroy: unsafe fn(*mut LogEventListener),
    pub delete: unsafe fn(*mut LogEventListener),
    pub code_create_event: unsafe fn(*mut LogEventListener, u8, usize, *const i8),
    pub code_create_event_2: unsafe fn(*mut LogEventListener, u8, usize, usize),
    pub code_create_event_3: unsafe fn(*mut LogEventListener, u8, usize, usize, usize),
    pub code_create_event_4: unsafe fn(*mut LogEventListener, u8, usize, usize, usize, i32, i32),
    pub code_create_event_5: unsafe fn(
        *mut LogEventListener,
        u8,
        *const WasmCode,
        ConstVector<i8>,
        basic_string_view<i8, CharTraitsI8>,
        i32,
        i32,
    ),
    pub callback_event: unsafe fn(*mut LogEventListener, usize, usize),
    pub getter_callback_event: unsafe fn(*mut LogEventListener, usize, usize),
    pub setter_callback_event: unsafe fn(*mut LogEventListener, usize, usize),
    pub regexp_code_create_event: unsafe fn(*mut LogEventListener, usize, usize, u32),
    pub code_move_event: unsafe fn(*mut LogEventListener, usize, usize),
    pub bytecode_move_event: unsafe fn(*mut LogEventListener, usize, usize),
    pub shared_function_info_move_event: unsafe fn(*mut LogEventListener, usize, usize),
    pub native_context_move_event: unsafe fn(*mut LogEventListener, usize, usize),
    pub code_moving_gc_event: unsafe fn(*mut LogEventListener),
    pub code_disable_opt_event: unsafe fn(*mut LogEventListener, usize, usize),
    pub code_deopt_event: unsafe fn(*mut LogEventListener, usize, u8, usize, i32),
    pub code_dependency_change_event: unsafe fn(*mut LogEventListener, usize, usize, *const i8),
    pub weak_code_clear_event: unsafe fn(*mut LogEventListener),
    pub is_listening_to_code_events: unsafe fn(*mut LogEventListener) -> bool,
    pub allows_code_compaction: unsafe fn(*mut LogEventListener) -> bool,
}

pub static LOG_EVENT_LISTENER_VTABLE: rt::Const<(rt::VTable<LogEventListenerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogEventListenerVtable {
        destroy: LogEventListener::destroy,
        delete: |p0| unsafe {
            LogEventListener::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        code_create_event: |p0, p1, p2, p3| rt::pure_virtual(),
        code_create_event_2: |p0, p1, p2, p3| rt::pure_virtual(),
        code_create_event_3: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
        code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
        callback_event: |p0, p1, p2| rt::pure_virtual(),
        getter_callback_event: |p0, p1, p2| rt::pure_virtual(),
        setter_callback_event: |p0, p1, p2| rt::pure_virtual(),
        regexp_code_create_event: |p0, p1, p2, p3| rt::pure_virtual(),
        code_move_event: |p0, p1, p2| rt::pure_virtual(),
        bytecode_move_event: |p0, p1, p2| rt::pure_virtual(),
        shared_function_info_move_event: |p0, p1, p2| rt::pure_virtual(),
        native_context_move_event: |p0, p1, p2| rt::pure_virtual(),
        code_moving_gc_event: |p0| rt::pure_virtual(),
        code_disable_opt_event: |p0, p1, p2| rt::pure_virtual(),
        code_deopt_event: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        code_dependency_change_event: |p0, p1, p2, p3| rt::pure_virtual(),
        weak_code_clear_event: |p0| rt::pure_virtual(),
        is_listening_to_code_events: LogEventListener::is_listening_to_code_events,
        allows_code_compaction: LogEventListener::allows_code_compaction,
    },
},));

/// Dispatches events to a set of registered listeners.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Logger {
    pub listeners: VectorLogEventListener,
    pub mutex: RecursiveMutex,
}

impl Logger {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RecursiveMutex::destroy(&raw mut (*this).mutex);
        VectorLogEventListener::destroy(&raw mut (*this).listeners);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).listeners = VectorLogEventListener::new();
        RecursiveMutex::construct(&raw mut (*this).mutex);
    }

    #[inline]
    pub unsafe fn add_listener(this: *mut Self, listener: *mut LogEventListener) -> bool {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        let position = find_ptr___wrap_iter_2::<*mut *mut LogEventListener, *mut LogEventListener, *mut LogEventListener>(
            VectorLogEventListener::begin(&raw mut (*this).listeners),
            VectorLogEventListener::end(&raw mut (*this).listeners),
            &raw const listener,
        );
        if !eq_wrap_iter::<*mut LogEventListener>(position, VectorLogEventListener::end(&raw mut (*this).listeners)) {
            return false;
        }
        // Add the listener to the end and update the element
        VectorLogEventListener::push_back(&raw mut (*this).listeners, listener);
        true
    }

    #[inline]
    pub unsafe fn remove_listener(this: *mut Self, listener: *mut LogEventListener) -> bool {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        let position = find_ptr___wrap_iter_2::<*mut *mut LogEventListener, *mut LogEventListener, *mut LogEventListener>(
            VectorLogEventListener::begin(&raw mut (*this).listeners),
            VectorLogEventListener::end(&raw mut (*this).listeners),
            &raw const listener,
        );
        if eq_wrap_iter::<*mut LogEventListener>(position, VectorLogEventListener::end(&raw mut (*this).listeners)) {
            return false;
        }
        VectorLogEventListener::erase_ptr___wrap_iter(
            &raw mut (*this).listeners,
            __wrap_iter::<*const *mut LogEventListener>::from_ptr(position),
        );
        true
    }

    #[inline]
    pub unsafe fn is_listening_to_code_events(this: *mut Self) -> bool {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        for listener in rt::values(
            VectorLogEventListener::begin(&raw mut (*this).listeners).__i,
            VectorLogEventListener::end(&raw mut (*this).listeners).__i,
        ) {
            if ((**(listener as *const *const LogEventListenerVtable)).is_listening_to_code_events)(listener) {
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn allows_code_compaction(this: *mut Self) -> bool {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        for listener in rt::values(
            VectorLogEventListener::begin(&raw mut (*this).listeners).__i,
            VectorLogEventListener::end(&raw mut (*this).listeners).__i,
        ) {
            if !((**(listener as *const *const LogEventListenerVtable)).allows_code_compaction)(listener) {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn code_create_event(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        comment: *const i8,
    ) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        for listener in rt::values(
            VectorLogEventListener::begin(&raw mut (*this).listeners).__i,
            VectorLogEventListener::end(&raw mut (*this).listeners).__i,
        ) {
            ((**(listener as *const *const LogEventListenerVtable)).code_create_event)(
                listener,
                tag as u8,
                rt::same_bytes(code),
                comment,
            );
        }
    }

    #[inline]
    pub unsafe fn code_create_event_name(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<Name>,
    ) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        for listener in rt::values(
            VectorLogEventListener::begin(&raw mut (*this).listeners).__i,
            VectorLogEventListener::end(&raw mut (*this).listeners).__i,
        ) {
            ((**(listener as *const *const LogEventListenerVtable)).code_create_event_2)(
                listener,
                tag as u8,
                rt::same_bytes(code),
                rt::same_bytes(name),
            );
        }
    }

    #[inline]
    pub unsafe fn code_create_event_shared_function_info(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        name: DirectHandle<Name>,
    ) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        for listener in rt::values(
            VectorLogEventListener::begin(&raw mut (*this).listeners).__i,
            VectorLogEventListener::end(&raw mut (*this).listeners).__i,
        ) {
            ((**(listener as *const *const LogEventListenerVtable)).code_create_event_3)(
                listener,
                tag as u8,
                rt::same_bytes(code),
                rt::same_bytes(shared),
                rt::same_bytes(name),
            );
        }
    }

    #[inline]
    pub unsafe fn code_create_event_shared_function_info_with_line(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        source: DirectHandle<Name>,
        line: i32,
        column: i32,
    ) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        for listener in rt::values(
            VectorLogEventListener::begin(&raw mut (*this).listeners).__i,
            VectorLogEventListener::end(&raw mut (*this).listeners).__i,
        ) {
            ((**(listener as *const *const LogEventListenerVtable)).code_create_event_4)(
                listener,
                tag as u8,
                rt::same_bytes(code),
                rt::same_bytes(shared),
                rt::same_bytes(source),
                line,
                column,
            );
        }
    }

    #[inline]
    pub unsafe fn code_create_event_wasm_code(
        this: *mut Self,
        tag: CodeTag,
        code: *const WasmCode,
        name: ConstVector<i8>,
        source_url: *const i8,
        code_offset: i32,
        script_id: i32,
    ) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        for listener in rt::values(
            VectorLogEventListener::begin(&raw mut (*this).listeners).__i,
            VectorLogEventListener::end(&raw mut (*this).listeners).__i,
        ) {
            ((**(listener as *const *const LogEventListenerVtable)).code_create_event_5)(
                listener,
                tag as u8,
                code,
                name,
                basic_string_view::<i8, CharTraitsI8>::from_s(source_url),
                code_offset,
                script_id,
            );
        }
    }

    #[inline]
    pub unsafe fn callback_event(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        for listener in rt::values(
            VectorLogEventListener::begin(&raw mut (*this).listeners).__i,
            VectorLogEventListener::end(&raw mut (*this).listeners).__i,
        ) {
            ((**(listener as *const *const LogEventListenerVtable)).callback_event)(
                listener,
                rt::same_bytes(name),
                entry_point,
            );
        }
    }

    #[inline]
    pub unsafe fn getter_callback_event(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        for listener in rt::values(
            VectorLogEventListener::begin(&raw mut (*this).listeners).__i,
            VectorLogEventListener::end(&raw mut (*this).listeners).__i,
        ) {
            ((**(listener as *const *const LogEventListenerVtable)).getter_callback_event)(
                listener,
                rt::same_bytes(name),
                entry_point,
            );
        }
    }

    #[inline]
    pub unsafe fn setter_callback_event(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        for listener in rt::values(
            VectorLogEventListener::begin(&raw mut (*this).listeners).__i,
            VectorLogEventListener::end(&raw mut (*this).listeners).__i,
        ) {
            ((**(listener as *const *const LogEventListenerVtable)).setter_callback_event)(
                listener,
                rt::same_bytes(name),
                entry_point,
            );
        }
    }

    #[inline]
    pub unsafe fn regexp_code_create_event(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        escaped_source: DirectHandle<String>,
        flags: FlagsPropertyHandlerFlags,
    ) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        for listener in rt::values(
            VectorLogEventListener::begin(&raw mut (*this).listeners).__i,
            VectorLogEventListener::end(&raw mut (*this).listeners).__i,
        ) {
            ((**(listener as *const *const LogEventListenerVtable)).regexp_code_create_event)(
                listener,
                rt::same_bytes(code),
                rt::same_bytes(escaped_source),
                rt::same_bytes(flags),
            );
        }
    }

    #[inline]
    pub unsafe fn code_move_event(this: *mut Self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        for listener in rt::values(
            VectorLogEventListener::begin(&raw mut (*this).listeners).__i,
            VectorLogEventListener::end(&raw mut (*this).listeners).__i,
        ) {
            ((**(listener as *const *const LogEventListenerVtable)).code_move_event)(
                listener,
                rt::same_bytes(from),
                rt::same_bytes(to),
            );
        }
    }

    #[inline]
    pub unsafe fn bytecode_move_event(this: *mut Self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        for listener in rt::values(
            VectorLogEventListener::begin(&raw mut (*this).listeners).__i,
            VectorLogEventListener::end(&raw mut (*this).listeners).__i,
        ) {
            ((**(listener as *const *const LogEventListenerVtable)).bytecode_move_event)(
                listener,
                rt::same_bytes(from),
                rt::same_bytes(to),
            );
        }
    }

    #[inline]
    pub unsafe fn native_context_move_event(this: *mut Self, from: usize, to: usize) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        for listener in rt::values(
            VectorLogEventListener::begin(&raw mut (*this).listeners).__i,
            VectorLogEventListener::end(&raw mut (*this).listeners).__i,
        ) {
            ((**(listener as *const *const LogEventListenerVtable)).native_context_move_event)(listener, from, to);
        }
    }

    #[inline]
    pub unsafe fn code_moving_gc_event(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        for listener in rt::values(
            VectorLogEventListener::begin(&raw mut (*this).listeners).__i,
            VectorLogEventListener::end(&raw mut (*this).listeners).__i,
        ) {
            ((**(listener as *const *const LogEventListenerVtable)).code_moving_gc_event)(listener);
        }
    }

    #[inline]
    pub unsafe fn code_disable_opt_event(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        for listener in rt::values(
            VectorLogEventListener::begin(&raw mut (*this).listeners).__i,
            VectorLogEventListener::end(&raw mut (*this).listeners).__i,
        ) {
            ((**(listener as *const *const LogEventListenerVtable)).code_disable_opt_event)(
                listener,
                rt::same_bytes(code),
                rt::same_bytes(shared),
            );
        }
    }

    #[inline]
    pub unsafe fn code_deopt_event(
        this: *mut Self,
        code: DirectHandle<Code>,
        kind: DeoptimizeKind,
        pc: usize,
        fp_to_sp_delta: i32,
    ) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        for listener in rt::values(
            VectorLogEventListener::begin(&raw mut (*this).listeners).__i,
            VectorLogEventListener::end(&raw mut (*this).listeners).__i,
        ) {
            ((**(listener as *const *const LogEventListenerVtable)).code_deopt_event)(
                listener,
                rt::same_bytes(code),
                kind as u8,
                pc,
                fp_to_sp_delta,
            );
        }
    }

    #[inline]
    pub unsafe fn code_dependency_change_event(
        this: *mut Self,
        code: Tagged<Code>,
        sfi: Tagged<SharedFunctionInfo>,
        reason: *const i8,
    ) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        for listener in rt::values(
            VectorLogEventListener::begin(&raw mut (*this).listeners).__i,
            VectorLogEventListener::end(&raw mut (*this).listeners).__i,
        ) {
            ((**(listener as *const *const LogEventListenerVtable)).code_dependency_change_event)(
                listener,
                rt::same_bytes(code),
                rt::same_bytes(sfi),
                reason,
            );
        }
    }

    #[inline]
    pub unsafe fn weak_code_clear_event(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).mutex));
        for listener in rt::values(
            VectorLogEventListener::begin(&raw mut (*this).listeners).__i,
            VectorLogEventListener::end(&raw mut (*this).listeners).__i,
        ) {
            ((**(listener as *const *const LogEventListenerVtable)).weak_code_clear_event)(listener);
        }
    }
}
