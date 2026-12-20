// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/code-events.h

use crate::lib::algorithm::find_wrap_iter;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::base::platform::mutex::{RecursiveMutex, RecursiveMutexGuard};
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
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(LOG_EVENT_LISTENER_VTABLE) } }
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
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Length as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl LogEventListener {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn code_create_event(this: *mut Self, tag: CodeTag, code: DirectHandle<AbstractCode>, name: *const i8) {
        ((**(this as *const *const LogEventListenerVtable)).code_create_event)(
            this,
            tag as u8,
            rt::same_bytes(code),
            name,
        )
    }

    #[inline(always)]
    pub unsafe fn code_create_event_name(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<Name>,
    ) {
        ((**(this as *const *const LogEventListenerVtable)).code_create_event_2)(
            this,
            tag as u8,
            rt::same_bytes(code),
            rt::same_bytes(name),
        )
    }

    #[inline(always)]
    pub unsafe fn code_create_event_shared_function_info(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<Name>,
    ) {
        ((**(this as *const *const LogEventListenerVtable)).code_create_event_3)(
            this,
            tag as u8,
            rt::same_bytes(code),
            rt::same_bytes(shared),
            rt::same_bytes(script_name),
        )
    }

    #[inline(always)]
    pub unsafe fn code_create_event_shared_function_info_with_line(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<Name>,
        line: i32,
        column: i32,
    ) {
        ((**(this as *const *const LogEventListenerVtable)).code_create_event_4)(
            this,
            tag as u8,
            rt::same_bytes(code),
            rt::same_bytes(shared),
            rt::same_bytes(script_name),
            line,
            column,
        )
    }

    #[inline(always)]
    pub unsafe fn code_create_event_wasm_code(
        this: *mut Self,
        tag: CodeTag,
        code: *const WasmCode,
        name: ConstVector<i8>,
        source_url: string_view,
        code_offset: i32,
        script_id: i32,
    ) {
        ((**(this as *const *const LogEventListenerVtable)).code_create_event_5)(
            this,
            tag as u8,
            code,
            name,
            source_url,
            code_offset,
            script_id,
        )
    }

    #[inline(always)]
    pub unsafe fn callback_event(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {
        ((**(this as *const *const LogEventListenerVtable)).callback_event)(this, rt::same_bytes(name), entry_point)
    }

    #[inline(always)]
    pub unsafe fn getter_callback_event(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {
        ((**(this as *const *const LogEventListenerVtable)).getter_callback_event)(
            this,
            rt::same_bytes(name),
            entry_point,
        )
    }

    #[inline(always)]
    pub unsafe fn setter_callback_event(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {
        ((**(this as *const *const LogEventListenerVtable)).setter_callback_event)(
            this,
            rt::same_bytes(name),
            entry_point,
        )
    }

    #[inline(always)]
    pub unsafe fn regexp_code_create_event(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        escaped_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
    ) {
        ((**(this as *const *const LogEventListenerVtable)).regexp_code_create_event)(
            this,
            rt::same_bytes(code),
            rt::same_bytes(escaped_source),
            rt::same_bytes(flags),
        )
    }

    /// Not handlified as this happens during GC. No allocation allowed.
    #[inline(always)]
    pub unsafe fn code_move_event(this: *mut Self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        ((**(this as *const *const LogEventListenerVtable)).code_move_event)(
            this,
            rt::same_bytes(from),
            rt::same_bytes(to),
        )
    }

    #[inline(always)]
    pub unsafe fn bytecode_move_event(this: *mut Self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {
        ((**(this as *const *const LogEventListenerVtable)).bytecode_move_event)(
            this,
            rt::same_bytes(from),
            rt::same_bytes(to),
        )
    }

    #[inline(always)]
    pub unsafe fn native_context_move_event(this: *mut Self, from: usize, to: usize) {
        ((**(this as *const *const LogEventListenerVtable)).native_context_move_event)(this, from, to)
    }

    #[inline(always)]
    pub unsafe fn code_moving_gc_event(this: *mut Self) {
        ((**(this as *const *const LogEventListenerVtable)).code_moving_gc_event)(this)
    }

    #[inline(always)]
    pub unsafe fn code_disable_opt_event(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
        ((**(this as *const *const LogEventListenerVtable)).code_disable_opt_event)(
            this,
            rt::same_bytes(code),
            rt::same_bytes(shared),
        )
    }

    #[inline(always)]
    pub unsafe fn code_deopt_event(
        this: *mut Self,
        code: DirectHandle<Code>,
        kind: DeoptimizeKind,
        pc: usize,
        fp_to_sp_delta: i32,
    ) {
        ((**(this as *const *const LogEventListenerVtable)).code_deopt_event)(
            this,
            rt::same_bytes(code),
            kind as u8,
            pc,
            fp_to_sp_delta,
        )
    }

    /// These events can happen when 1. an assumption made by optimized code fails
    /// or 2. a weakly embedded object dies. The latter happens during GC, possibly
    /// on a background thread without a LocalHeap. Therefore this event is not
    /// handlified and no allocation is allowed.
    #[inline(always)]
    pub unsafe fn code_dependency_change_event(
        this: *mut Self,
        code: Tagged<Code>,
        shared: Tagged<SharedFunctionInfo>,
        reason: *const i8,
    ) {
        ((**(this as *const *const LogEventListenerVtable)).code_dependency_change_event)(
            this,
            rt::same_bytes(code),
            rt::same_bytes(shared),
            reason,
        )
    }

    /// Called during GC shortly after any weak references to code objects are
    /// cleared.
    #[inline(always)]
    pub unsafe fn weak_code_clear_event(this: *mut Self) {
        ((**(this as *const *const LogEventListenerVtable)).weak_code_clear_event)(this)
    }

    #[inline(always)]
    pub unsafe fn dyn_is_listening_to_code_events(this: *mut Self) -> bool {
        ((**(this as *const *const LogEventListenerVtable)).is_listening_to_code_events)(this)
    }

    #[inline]
    pub unsafe fn is_listening_to_code_events(this: *mut Self) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_allows_code_compaction(this: *mut Self) -> bool {
        ((**(this as *const *const LogEventListenerVtable)).allows_code_compaction)(this)
    }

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
    pub code_create_event_5:
        unsafe fn(*mut LogEventListener, u8, *const WasmCode, ConstVector<i8>, string_view, i32, i32),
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
    pub listeners: vector<*mut LogEventListener, allocator<*mut LogEventListener>>,
    pub mutex: RecursiveMutex,
}

impl Logger {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RecursiveMutex::destroy(&raw mut (*this).mutex);
        vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::destroy(&raw mut (*this).listeners);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).listeners = vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::new();
        RecursiveMutex::construct(&raw mut (*this).mutex);
    }

    #[inline]
    pub unsafe fn add_listener(this: *mut Self, listener: *mut LogEventListener) -> bool {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        let position = find_wrap_iter::<*mut *mut LogEventListener, *mut LogEventListener>(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners),
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners),
            &raw const listener,
        );
        if !eq_wrap_iter::<*mut LogEventListener>(
            position,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners),
        ) {
            return false;
        }
        // Add the listener to the end and update the element
        vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::push_back_copy(
            &raw mut (*this).listeners,
            listener,
        );
        true
    }

    #[inline]
    pub unsafe fn remove_listener(this: *mut Self, listener: *mut LogEventListener) -> bool {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        let position = find_wrap_iter::<*mut *mut LogEventListener, *mut LogEventListener>(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners),
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners),
            &raw const listener,
        );
        if eq_wrap_iter::<*mut LogEventListener>(
            position,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners),
        ) {
            return false;
        }
        vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::erase_ptr(
            &raw mut (*this).listeners,
            __wrap_iter::<*const *mut LogEventListener>::from_ptr(position),
        );
        true
    }

    #[inline]
    pub unsafe fn is_listening_to_code_events(this: *mut Self) -> bool {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        for listener in rt::values(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners)
                .__i,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners).__i,
        ) {
            if LogEventListener::dyn_is_listening_to_code_events(listener) {
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn allows_code_compaction(this: *mut Self) -> bool {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        for listener in rt::values(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners)
                .__i,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners).__i,
        ) {
            if !LogEventListener::dyn_allows_code_compaction(listener) {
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
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        for listener in rt::values(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners)
                .__i,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners).__i,
        ) {
            LogEventListener::code_create_event(listener, tag, code, comment);
        }
    }

    #[inline]
    pub unsafe fn code_create_event_name(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<Name>,
    ) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        for listener in rt::values(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners)
                .__i,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners).__i,
        ) {
            LogEventListener::code_create_event_name(listener, tag, code, name);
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
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        for listener in rt::values(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners)
                .__i,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners).__i,
        ) {
            LogEventListener::code_create_event_shared_function_info(listener, tag, code, shared, name);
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
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        for listener in rt::values(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners)
                .__i,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners).__i,
        ) {
            LogEventListener::code_create_event_shared_function_info_with_line(
                listener, tag, code, shared, source, line, column,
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
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        for listener in rt::values(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners)
                .__i,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners).__i,
        ) {
            LogEventListener::code_create_event_wasm_code(
                listener,
                tag,
                code,
                name,
                string_view::from_s(source_url),
                code_offset,
                script_id,
            );
        }
    }

    #[inline]
    pub unsafe fn callback_event(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        for listener in rt::values(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners)
                .__i,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners).__i,
        ) {
            LogEventListener::callback_event(listener, name, entry_point);
        }
    }

    #[inline]
    pub unsafe fn getter_callback_event(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        for listener in rt::values(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners)
                .__i,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners).__i,
        ) {
            LogEventListener::getter_callback_event(listener, name, entry_point);
        }
    }

    #[inline]
    pub unsafe fn setter_callback_event(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        for listener in rt::values(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners)
                .__i,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners).__i,
        ) {
            LogEventListener::setter_callback_event(listener, name, entry_point);
        }
    }

    #[inline]
    pub unsafe fn regexp_code_create_event(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        escaped_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
    ) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        for listener in rt::values(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners)
                .__i,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners).__i,
        ) {
            LogEventListener::regexp_code_create_event(listener, code, escaped_source, flags);
        }
    }

    #[inline]
    pub unsafe fn code_move_event(this: *mut Self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        for listener in rt::values(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners)
                .__i,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners).__i,
        ) {
            LogEventListener::code_move_event(listener, from, to);
        }
    }

    #[inline]
    pub unsafe fn bytecode_move_event(this: *mut Self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        for listener in rt::values(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners)
                .__i,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners).__i,
        ) {
            LogEventListener::bytecode_move_event(listener, from, to);
        }
    }

    #[inline]
    pub unsafe fn native_context_move_event(this: *mut Self, from: usize, to: usize) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        for listener in rt::values(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners)
                .__i,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners).__i,
        ) {
            LogEventListener::native_context_move_event(listener, from, to);
        }
    }

    #[inline]
    pub unsafe fn code_moving_gc_event(this: *mut Self) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        for listener in rt::values(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners)
                .__i,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners).__i,
        ) {
            LogEventListener::code_moving_gc_event(listener);
        }
    }

    #[inline]
    pub unsafe fn code_disable_opt_event(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        for listener in rt::values(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners)
                .__i,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners).__i,
        ) {
            LogEventListener::code_disable_opt_event(listener, code, shared);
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
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        for listener in rt::values(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners)
                .__i,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners).__i,
        ) {
            LogEventListener::code_deopt_event(listener, code, kind, pc, fp_to_sp_delta);
        }
    }

    #[inline]
    pub unsafe fn code_dependency_change_event(
        this: *mut Self,
        code: Tagged<Code>,
        sfi: Tagged<SharedFunctionInfo>,
        reason: *const i8,
    ) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        for listener in rt::values(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners)
                .__i,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners).__i,
        ) {
            LogEventListener::code_dependency_change_event(listener, code, sfi, reason);
        }
    }

    #[inline]
    pub unsafe fn weak_code_clear_event(this: *mut Self) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).mutex));
        for listener in rt::values(
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::begin_mut(&raw mut (*this).listeners)
                .__i,
            vector::<*mut LogEventListener, allocator<*mut LogEventListener>>::end_mut(&raw mut (*this).listeners).__i,
        ) {
            LogEventListener::weak_code_clear_event(listener);
        }
    }
}
