// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/code-events.h

use std::ptr;
use crate::lib::algorithm::find_wrap_iter;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::base::platform::mutex::{RecursiveMutex, RecursiveMutexGuard};
use crate::src::base::vector::Vector;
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
use rt::{Place as _, Ptr, Text as _};

// Note that 'Native' cases for functions and scripts are mapped onto
// original tags when writing to the log.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogEventListener {
    pub vptr: Ptr<rt::Table>,
}

impl LogEventListener {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(LOG_EVENT_LISTENER_VTABLE)) } }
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
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn code_create_event(&self, tag: CodeTag, code: DirectHandle<AbstractCode>, name: Ptr<i8>) {
        ((*self.p().cast::<Ptr<LogEventListenerVtable>>()).code_create_event)(
            self.p().raw(),
            tag as u8,
            rt::same_bytes(code),
            name.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn code_create_event_name(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<Name>,
    ) {
        ((*self.p().cast::<Ptr<LogEventListenerVtable>>()).code_create_event_2)(
            self.p().raw(),
            tag as u8,
            rt::same_bytes(code),
            rt::same_bytes(name),
        )
    }

    #[inline(always)]
    pub unsafe fn code_create_event_shared_function_info(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<Name>,
    ) {
        ((*self.p().cast::<Ptr<LogEventListenerVtable>>()).code_create_event_3)(
            self.p().raw(),
            tag as u8,
            rt::same_bytes(code),
            rt::same_bytes(shared),
            rt::same_bytes(script_name),
        )
    }

    #[inline(always)]
    pub unsafe fn code_create_event_shared_function_info_with_line(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<Name>,
        line: i32,
        column: i32,
    ) {
        ((*self.p().cast::<Ptr<LogEventListenerVtable>>()).code_create_event_4)(
            self.p().raw(),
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
        &self,
        tag: CodeTag,
        code: Ptr<WasmCode>,
        name: Vector<i8>,
        source_url: string_view,
        code_offset: i32,
        script_id: i32,
    ) {
        ((*self.p().cast::<Ptr<LogEventListenerVtable>>()).code_create_event_5)(
            self.p().raw(),
            tag as u8,
            code.raw(),
            name,
            source_url,
            code_offset,
            script_id,
        )
    }

    #[inline(always)]
    pub unsafe fn callback_event(&self, name: DirectHandle<Name>, entry_point: usize) {
        ((*self.p().cast::<Ptr<LogEventListenerVtable>>()).callback_event)(
            self.p().raw(),
            rt::same_bytes(name),
            entry_point,
        )
    }

    #[inline(always)]
    pub unsafe fn getter_callback_event(&self, name: DirectHandle<Name>, entry_point: usize) {
        ((*self.p().cast::<Ptr<LogEventListenerVtable>>()).getter_callback_event)(
            self.p().raw(),
            rt::same_bytes(name),
            entry_point,
        )
    }

    #[inline(always)]
    pub unsafe fn setter_callback_event(&self, name: DirectHandle<Name>, entry_point: usize) {
        ((*self.p().cast::<Ptr<LogEventListenerVtable>>()).setter_callback_event)(
            self.p().raw(),
            rt::same_bytes(name),
            entry_point,
        )
    }

    #[inline(always)]
    pub unsafe fn regexp_code_create_event(
        &self,
        code: DirectHandle<AbstractCode>,
        escaped_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
    ) {
        ((*self.p().cast::<Ptr<LogEventListenerVtable>>()).regexp_code_create_event)(
            self.p().raw(),
            rt::same_bytes(code),
            rt::same_bytes(escaped_source),
            rt::same_bytes(flags),
        )
    }

    /// Not handlified as this happens during GC. No allocation allowed.
    #[inline(always)]
    pub unsafe fn code_move_event(&self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        ((*self.p().cast::<Ptr<LogEventListenerVtable>>()).code_move_event)(
            self.p().raw(),
            rt::same_bytes(from),
            rt::same_bytes(to),
        )
    }

    #[inline(always)]
    pub unsafe fn bytecode_move_event(&self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {
        ((*self.p().cast::<Ptr<LogEventListenerVtable>>()).bytecode_move_event)(
            self.p().raw(),
            rt::same_bytes(from),
            rt::same_bytes(to),
        )
    }

    #[inline(always)]
    pub unsafe fn native_context_move_event(&self, from: usize, to: usize) {
        ((*self.p().cast::<Ptr<LogEventListenerVtable>>()).native_context_move_event)(self.p().raw(), from, to)
    }

    #[inline(always)]
    pub unsafe fn code_moving_gc_event(&self) {
        ((*self.p().cast::<Ptr<LogEventListenerVtable>>()).code_moving_gc_event)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn code_disable_opt_event(
        &self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
        ((*self.p().cast::<Ptr<LogEventListenerVtable>>()).code_disable_opt_event)(
            self.p().raw(),
            rt::same_bytes(code),
            rt::same_bytes(shared),
        )
    }

    #[inline(always)]
    pub unsafe fn code_deopt_event(
        &self,
        code: DirectHandle<Code>,
        kind: DeoptimizeKind,
        pc: usize,
        fp_to_sp_delta: i32,
    ) {
        ((*self.p().cast::<Ptr<LogEventListenerVtable>>()).code_deopt_event)(
            self.p().raw(),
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
        &self,
        code: Tagged<Code>,
        shared: Tagged<SharedFunctionInfo>,
        reason: Ptr<i8>,
    ) {
        ((*self.p().cast::<Ptr<LogEventListenerVtable>>()).code_dependency_change_event)(
            self.p().raw(),
            rt::same_bytes(code),
            rt::same_bytes(shared),
            reason.raw(),
        )
    }

    /// Called during GC shortly after any weak references to code objects are
    /// cleared.
    #[inline(always)]
    pub unsafe fn weak_code_clear_event(&self) {
        ((*self.p().cast::<Ptr<LogEventListenerVtable>>()).weak_code_clear_event)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_is_listening_to_code_events(&self) -> bool {
        ((*self.p().cast::<Ptr<LogEventListenerVtable>>()).is_listening_to_code_events)(self.p().raw())
    }

    #[inline]
    pub unsafe fn is_listening_to_code_events(&self) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_allows_code_compaction(&self) -> bool {
        ((*self.p().cast::<Ptr<LogEventListenerVtable>>()).allows_code_compaction)(self.p().raw())
    }

    #[inline]
    pub unsafe fn allows_code_compaction(&self) -> bool { true }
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
    pub code_create_event_5: unsafe fn(*mut LogEventListener, u8, *const WasmCode, Vector<i8>, string_view, i32, i32),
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
    type_info: ptr::null(),
    slots: LogEventListenerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
        is_listening_to_code_events: |p0| unsafe { (*p0).is_listening_to_code_events() },
        allows_code_compaction: |p0| unsafe { (*p0).allows_code_compaction() },
    },
},));

/// Dispatches events to a set of registered listeners.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Logger {
    pub listeners: vector<Ptr<LogEventListener>, allocator<Ptr<LogEventListener>>>,
    pub mutex: RecursiveMutex,
}

impl Logger {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.mutex.destroy();
        self.listeners.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().listeners = vector::<Ptr<LogEventListener>, allocator<Ptr<LogEventListener>>>::new();
        self.mutex.construct();
    }

    #[inline]
    pub unsafe fn add_listener(&self, listener: Ptr<LogEventListener>) -> bool {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        let position = find_wrap_iter::<_, _, *mut LogEventListener>(
            self.listeners.begin_mut(),
            self.listeners.end_mut(),
            listener.p(),
        );
        if !eq_wrap_iter(position, self.listeners.end_mut()) {
            return false;
        }
        // Add the listener to the end and update the element
        self.listeners.push_back_copy(listener);
        true
    }

    #[inline]
    pub unsafe fn remove_listener(&self, listener: Ptr<LogEventListener>) -> bool {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        let position = find_wrap_iter::<_, _, *mut LogEventListener>(
            self.listeners.begin_mut(),
            self.listeners.end_mut(),
            listener.p(),
        );
        if eq_wrap_iter(position, self.listeners.end_mut()) {
            return false;
        }
        self.listeners.erase_ptr(__wrap_iter::from_ptr(position));
        true
    }

    #[inline]
    pub unsafe fn is_listening_to_code_events(&self) -> bool {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        for listener in rt::values(self.listeners.begin_mut().__i, self.listeners.end_mut().__i) {
            if listener.dyn_is_listening_to_code_events() {
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn allows_code_compaction(&self) -> bool {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        for listener in rt::values(self.listeners.begin_mut().__i, self.listeners.end_mut().__i) {
            if !listener.dyn_allows_code_compaction() {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn code_create_event(&self, tag: CodeTag, code: DirectHandle<AbstractCode>, comment: Ptr<i8>) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        for listener in rt::values(self.listeners.begin_mut().__i, self.listeners.end_mut().__i) {
            listener.code_create_event(tag, code, comment);
        }
    }

    #[inline]
    pub unsafe fn code_create_event_name(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<Name>,
    ) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        for listener in rt::values(self.listeners.begin_mut().__i, self.listeners.end_mut().__i) {
            listener.code_create_event_name(tag, code, name);
        }
    }

    #[inline]
    pub unsafe fn code_create_event_shared_function_info(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        name: DirectHandle<Name>,
    ) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        for listener in rt::values(self.listeners.begin_mut().__i, self.listeners.end_mut().__i) {
            listener.code_create_event_shared_function_info(tag, code, shared, name);
        }
    }

    #[inline]
    pub unsafe fn code_create_event_shared_function_info_with_line(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        source: DirectHandle<Name>,
        line: i32,
        column: i32,
    ) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        for listener in rt::values(self.listeners.begin_mut().__i, self.listeners.end_mut().__i) {
            listener.code_create_event_shared_function_info_with_line(tag, code, shared, source, line, column);
        }
    }

    #[inline]
    pub unsafe fn code_create_event_wasm_code(
        &self,
        tag: CodeTag,
        code: Ptr<WasmCode>,
        name: Vector<i8>,
        source_url: Ptr<i8>,
        code_offset: i32,
        script_id: i32,
    ) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        for listener in rt::values(self.listeners.begin_mut().__i, self.listeners.end_mut().__i) {
            listener.code_create_event_wasm_code(
                tag,
                code,
                name,
                string_view::from_value(source_url),
                code_offset,
                script_id,
            );
        }
    }

    #[inline]
    pub unsafe fn callback_event(&self, name: DirectHandle<Name>, entry_point: usize) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        for listener in rt::values(self.listeners.begin_mut().__i, self.listeners.end_mut().__i) {
            listener.callback_event(name, entry_point);
        }
    }

    #[inline]
    pub unsafe fn getter_callback_event(&self, name: DirectHandle<Name>, entry_point: usize) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        for listener in rt::values(self.listeners.begin_mut().__i, self.listeners.end_mut().__i) {
            listener.getter_callback_event(name, entry_point);
        }
    }

    #[inline]
    pub unsafe fn setter_callback_event(&self, name: DirectHandle<Name>, entry_point: usize) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        for listener in rt::values(self.listeners.begin_mut().__i, self.listeners.end_mut().__i) {
            listener.setter_callback_event(name, entry_point);
        }
    }

    #[inline]
    pub unsafe fn regexp_code_create_event(
        &self,
        code: DirectHandle<AbstractCode>,
        escaped_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
    ) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        for listener in rt::values(self.listeners.begin_mut().__i, self.listeners.end_mut().__i) {
            listener.regexp_code_create_event(code, escaped_source, flags);
        }
    }

    #[inline]
    pub unsafe fn code_move_event(&self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        for listener in rt::values(self.listeners.begin_mut().__i, self.listeners.end_mut().__i) {
            listener.code_move_event(from, to);
        }
    }

    #[inline]
    pub unsafe fn bytecode_move_event(&self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        for listener in rt::values(self.listeners.begin_mut().__i, self.listeners.end_mut().__i) {
            listener.bytecode_move_event(from, to);
        }
    }

    #[inline]
    pub unsafe fn native_context_move_event(&self, from: usize, to: usize) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        for listener in rt::values(self.listeners.begin_mut().__i, self.listeners.end_mut().__i) {
            listener.native_context_move_event(from, to);
        }
    }

    #[inline]
    pub unsafe fn code_moving_gc_event(&self) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        for listener in rt::values(self.listeners.begin_mut().__i, self.listeners.end_mut().__i) {
            listener.code_moving_gc_event();
        }
    }

    #[inline]
    pub unsafe fn code_disable_opt_event(
        &self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        for listener in rt::values(self.listeners.begin_mut().__i, self.listeners.end_mut().__i) {
            listener.code_disable_opt_event(code, shared);
        }
    }

    #[inline]
    pub unsafe fn code_deopt_event(
        &self,
        code: DirectHandle<Code>,
        kind: DeoptimizeKind,
        pc: usize,
        fp_to_sp_delta: i32,
    ) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        for listener in rt::values(self.listeners.begin_mut().__i, self.listeners.end_mut().__i) {
            listener.code_deopt_event(code, kind, pc, fp_to_sp_delta);
        }
    }

    #[inline]
    pub unsafe fn code_dependency_change_event(
        &self,
        code: Tagged<Code>,
        sfi: Tagged<SharedFunctionInfo>,
        reason: Ptr<i8>,
    ) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        for listener in rt::values(self.listeners.begin_mut().__i, self.listeners.end_mut().__i) {
            listener.code_dependency_change_event(code, sfi, reason);
        }
    }

    #[inline]
    pub unsafe fn weak_code_clear_event(&self) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.mutex.p()));
        for listener in rt::values(self.listeners.begin_mut().__i, self.listeners.end_mut().__i) {
            listener.weak_code_clear_event();
        }
    }
}
