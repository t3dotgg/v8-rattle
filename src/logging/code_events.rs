// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/code-events.h

use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_a6d55;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_LogEventListener_ptr;
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::base::platform::mutex::{LockGuard, RecursiveMutex};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::common::globals::DeoptimizeKind;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::name::Name;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::wasm::wasm_code_manager::WasmCode;

// Note that 'Native' cases for functions and scripts are mapped onto
// original tags when writing to the log.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogEventListener_vtable {
    pub destroy: unsafe fn(*mut LogEventListener),
    pub delete: unsafe fn(*mut LogEventListener),
    pub CodeCreateEvent: unsafe fn(*mut LogEventListener, LogEventListener_CodeTag, usize, *const i8),
    pub CodeCreateEvent_2: unsafe fn(*mut LogEventListener, LogEventListener_CodeTag, usize, usize),
    pub CodeCreateEvent_3: unsafe fn(*mut LogEventListener, LogEventListener_CodeTag, usize, usize, usize),
    pub CodeCreateEvent_4: unsafe fn(*mut LogEventListener, LogEventListener_CodeTag, usize, usize, usize, i32, i32),
    pub CodeCreateEvent_5: unsafe fn(
        *mut LogEventListener,
        LogEventListener_CodeTag,
        *const WasmCode,
        base_Vector_d161b<i8>,
        basic_string_view<i8, char_traits_i8>,
        i32,
        i32,
    ),
    pub CallbackEvent: unsafe fn(*mut LogEventListener, usize, usize),
    pub GetterCallbackEvent: unsafe fn(*mut LogEventListener, usize, usize),
    pub SetterCallbackEvent: unsafe fn(*mut LogEventListener, usize, usize),
    pub RegExpCodeCreateEvent: unsafe fn(*mut LogEventListener, usize, usize, u32),
    pub CodeMoveEvent: unsafe fn(*mut LogEventListener, usize, usize),
    pub BytecodeMoveEvent: unsafe fn(*mut LogEventListener, usize, usize),
    pub SharedFunctionInfoMoveEvent: unsafe fn(*mut LogEventListener, usize, usize),
    pub NativeContextMoveEvent: unsafe fn(*mut LogEventListener, usize, usize),
    pub CodeMovingGCEvent: unsafe fn(*mut LogEventListener),
    pub CodeDisableOptEvent: unsafe fn(*mut LogEventListener, usize, usize),
    pub CodeDeoptEvent: unsafe fn(*mut LogEventListener, usize, DeoptimizeKind, usize, i32),
    pub CodeDependencyChangeEvent: unsafe fn(*mut LogEventListener, usize, usize, *const i8),
    pub WeakCodeClearEvent: unsafe fn(*mut LogEventListener),
    pub is_listening_to_code_events: unsafe fn(*mut LogEventListener) -> bool,
    pub allows_code_compaction: unsafe fn(*mut LogEventListener) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogEventListener {
    pub vptr: *const rt::Table,
}

pub static LogEventListener_VTABLE: rt::Const<(rt::VTable<LogEventListener_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogEventListener_vtable {
        destroy: LogEventListener::dtor,
        delete: |p0| unsafe {
            LogEventListener::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CodeCreateEvent: |p0, p1, p2, p3| rt::pure_virtual(),
        CodeCreateEvent_2: |p0, p1, p2, p3| rt::pure_virtual(),
        CodeCreateEvent_3: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        CodeCreateEvent_4: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
        CodeCreateEvent_5: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
        CallbackEvent: |p0, p1, p2| rt::pure_virtual(),
        GetterCallbackEvent: |p0, p1, p2| rt::pure_virtual(),
        SetterCallbackEvent: |p0, p1, p2| rt::pure_virtual(),
        RegExpCodeCreateEvent: |p0, p1, p2, p3| rt::pure_virtual(),
        CodeMoveEvent: |p0, p1, p2| rt::pure_virtual(),
        BytecodeMoveEvent: |p0, p1, p2| rt::pure_virtual(),
        SharedFunctionInfoMoveEvent: |p0, p1, p2| rt::pure_virtual(),
        NativeContextMoveEvent: |p0, p1, p2| rt::pure_virtual(),
        CodeMovingGCEvent: |p0| rt::pure_virtual(),
        CodeDisableOptEvent: |p0, p1, p2| rt::pure_virtual(),
        CodeDeoptEvent: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        CodeDependencyChangeEvent: |p0, p1, p2, p3| rt::pure_virtual(),
        WeakCodeClearEvent: |p0| rt::pure_virtual(),
        is_listening_to_code_events: LogEventListener::is_listening_to_code_events,
        allows_code_compaction: LogEventListener::allows_code_compaction,
    },
},));

impl LogEventListener {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const LogEventListener_VTABLE.0.0.slots as *const rt::Table } }
}

pub type LogEventListener_Event = u8;
pub mod log_event_listener_event {
    pub const kCodeCreation: u8 = 0;
    pub const kCodeDisableOpt: u8 = 1;
    pub const kCodeMove: u8 = 2;
    pub const kCodeDeopt: u8 = 3;
    pub const kCodeDelete: u8 = 4;
    pub const kCodeMovingGC: u8 = 5;
    pub const kSharedFuncMove: u8 = 6;
    pub const kSnapshotCodeName: u8 = 7;
    pub const kTick: u8 = 8;
    pub const kLength: u8 = 9;
}

pub type LogEventListener_CodeTag = u8;
pub mod log_event_listener_code_tag {
    pub const kBuiltin: u8 = 0;
    pub const kCallback: u8 = 1;
    pub const kEval: u8 = 2;
    pub const kFunction: u8 = 3;
    pub const kHandler: u8 = 4;
    pub const kBytecodeHandler: u8 = 5;
    pub const kRegExp: u8 = 6;
    pub const kScript: u8 = 7;
    pub const kStub: u8 = 8;
    pub const kNativeFunction: u8 = 9;
    pub const kNativeScript: u8 = 10;
    pub const kLength: u8 = 11;
}

impl LogEventListener {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn is_listening_to_code_events(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn allows_code_compaction(this: *mut Self) -> bool { true }
}

/// Dispatches events to a set of registered listeners.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Logger {
    pub listeners_: vector_LogEventListener_ptr,
    pub mutex_: RecursiveMutex,
}

impl Logger {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RecursiveMutex::dtor(&raw mut (*this).mutex_);
        vector_LogEventListener_ptr::__Cr_dtor_6810b(&raw mut (*this).listeners_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).listeners_ = vector_LogEventListener_ptr::new();
        RecursiveMutex::ctor(&raw mut (*this).mutex_);
    }

    #[inline]
    pub unsafe fn AddListener(this: *mut Self, listener: *mut LogEventListener) -> bool {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        let position = __Cr_find_T_T_T_232_a6d55::<LogEventListener>(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_),
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_),
            &raw const listener,
        );
        if !__Cr_op_eq_T_T_bc68b::<*mut LogEventListener>(
            position,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_),
        ) {
            return false;
        }
        // Add the listener to the end and update the element
        vector_LogEventListener_ptr::__Cr_push_back_T_7444b(&raw mut (*this).listeners_, listener);
        true
    }

    #[inline]
    pub unsafe fn RemoveListener(this: *mut Self, listener: *mut LogEventListener) -> bool {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        let position = __Cr_find_T_T_T_232_a6d55::<LogEventListener>(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_),
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_),
            &raw const listener,
        );
        if __Cr_op_eq_T_T_bc68b::<*mut LogEventListener>(
            position,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_),
        ) {
            return false;
        }
        vector_LogEventListener_ptr::__Cr_erase_T_95407(
            &raw mut (*this).listeners_,
            __wrap_iter::<*const *mut LogEventListener>::new_T_56(position),
        );
        true
    }

    #[inline]
    pub unsafe fn is_listening_to_code_events(this: *mut Self) -> bool {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        for listener in rt::values(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_).__i_,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_).__i_,
        ) {
            if ((**(listener as *const *const LogEventListener_vtable)).is_listening_to_code_events)(listener) {
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn allows_code_compaction(this: *mut Self) -> bool {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        for listener in rt::values(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_).__i_,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_).__i_,
        ) {
            if !((**(listener as *const *const LogEventListener_vtable)).allows_code_compaction)(listener) {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn CodeCreateEvent(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle<AbstractCode>,
        comment: *const i8,
    ) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        for listener in rt::values(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_).__i_,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_).__i_,
        ) {
            ((**(listener as *const *const LogEventListener_vtable)).CodeCreateEvent)(
                listener,
                tag,
                rt::same_bytes(code),
                comment,
            );
        }
    }

    #[inline]
    pub unsafe fn CodeCreateEvent_DirectHandle_Name(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<Name>,
    ) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        for listener in rt::values(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_).__i_,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_).__i_,
        ) {
            ((**(listener as *const *const LogEventListener_vtable)).CodeCreateEvent_2)(
                listener,
                tag,
                rt::same_bytes(code),
                rt::same_bytes(name),
            );
        }
    }

    #[inline]
    pub unsafe fn internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__b6472(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        name: DirectHandle<Name>,
    ) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        for listener in rt::values(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_).__i_,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_).__i_,
        ) {
            ((**(listener as *const *const LogEventListener_vtable)).CodeCreateEvent_3)(
                listener,
                tag,
                rt::same_bytes(code),
                rt::same_bytes(shared),
                rt::same_bytes(name),
            );
        }
    }

    #[inline]
    pub unsafe fn internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__f2958(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        source: DirectHandle<Name>,
        line: i32,
        column: i32,
    ) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        for listener in rt::values(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_).__i_,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_).__i_,
        ) {
            ((**(listener as *const *const LogEventListener_vtable)).CodeCreateEvent_4)(
                listener,
                tag,
                rt::same_bytes(code),
                rt::same_bytes(shared),
                rt::same_bytes(source),
                line,
                column,
            );
        }
    }

    #[inline]
    pub unsafe fn CodeCreateEvent_WasmCode_ptr(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: *const WasmCode,
        name: base_Vector_d161b<i8>,
        source_url: *const i8,
        code_offset: i32,
        script_id: i32,
    ) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        for listener in rt::values(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_).__i_,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_).__i_,
        ) {
            ((**(listener as *const *const LogEventListener_vtable)).CodeCreateEvent_5)(
                listener,
                tag,
                code,
                name,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(source_url),
                code_offset,
                script_id,
            );
        }
    }

    #[inline]
    pub unsafe fn CallbackEvent(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        for listener in rt::values(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_).__i_,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_).__i_,
        ) {
            ((**(listener as *const *const LogEventListener_vtable)).CallbackEvent)(
                listener,
                rt::same_bytes(name),
                entry_point,
            );
        }
    }

    #[inline]
    pub unsafe fn GetterCallbackEvent(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        for listener in rt::values(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_).__i_,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_).__i_,
        ) {
            ((**(listener as *const *const LogEventListener_vtable)).GetterCallbackEvent)(
                listener,
                rt::same_bytes(name),
                entry_point,
            );
        }
    }

    #[inline]
    pub unsafe fn SetterCallbackEvent(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        for listener in rt::values(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_).__i_,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_).__i_,
        ) {
            ((**(listener as *const *const LogEventListener_vtable)).SetterCallbackEvent)(
                listener,
                rt::same_bytes(name),
                entry_point,
            );
        }
    }

    #[inline]
    pub unsafe fn RegExpCodeCreateEvent(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        escaped_source: DirectHandle<String_>,
        flags: Flags<i32, i32>,
    ) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        for listener in rt::values(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_).__i_,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_).__i_,
        ) {
            ((**(listener as *const *const LogEventListener_vtable)).RegExpCodeCreateEvent)(
                listener,
                rt::same_bytes(code),
                rt::same_bytes(escaped_source),
                rt::same_bytes(flags),
            );
        }
    }

    #[inline]
    pub unsafe fn CodeMoveEvent(
        this: *mut Self,
        from: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        to: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
    ) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        for listener in rt::values(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_).__i_,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_).__i_,
        ) {
            ((**(listener as *const *const LogEventListener_vtable)).CodeMoveEvent)(
                listener,
                rt::same_bytes(from),
                rt::same_bytes(to),
            );
        }
    }

    #[inline]
    pub unsafe fn BytecodeMoveEvent(
        this: *mut Self,
        from: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
        to: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
    ) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        for listener in rt::values(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_).__i_,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_).__i_,
        ) {
            ((**(listener as *const *const LogEventListener_vtable)).BytecodeMoveEvent)(
                listener,
                rt::same_bytes(from),
                rt::same_bytes(to),
            );
        }
    }

    #[inline]
    pub unsafe fn NativeContextMoveEvent(this: *mut Self, from: usize, to: usize) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        for listener in rt::values(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_).__i_,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_).__i_,
        ) {
            ((**(listener as *const *const LogEventListener_vtable)).NativeContextMoveEvent)(listener, from, to);
        }
    }

    #[inline]
    pub unsafe fn CodeMovingGCEvent(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        for listener in rt::values(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_).__i_,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_).__i_,
        ) {
            ((**(listener as *const *const LogEventListener_vtable)).CodeMovingGCEvent)(listener);
        }
    }

    #[inline]
    pub unsafe fn CodeDisableOptEvent(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        for listener in rt::values(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_).__i_,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_).__i_,
        ) {
            ((**(listener as *const *const LogEventListener_vtable)).CodeDisableOptEvent)(
                listener,
                rt::same_bytes(code),
                rt::same_bytes(shared),
            );
        }
    }

    #[inline]
    pub unsafe fn CodeDeoptEvent(
        this: *mut Self,
        code: DirectHandle<Code>,
        kind: DeoptimizeKind,
        pc: usize,
        fp_to_sp_delta: i32,
    ) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        for listener in rt::values(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_).__i_,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_).__i_,
        ) {
            ((**(listener as *const *const LogEventListener_vtable)).CodeDeoptEvent)(
                listener,
                rt::same_bytes(code),
                kind,
                pc,
                fp_to_sp_delta,
            );
        }
    }

    #[inline]
    pub unsafe fn CodeDependencyChangeEvent(
        this: *mut Self,
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
        reason: *const i8,
    ) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        for listener in rt::values(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_).__i_,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_).__i_,
        ) {
            ((**(listener as *const *const LogEventListener_vtable)).CodeDependencyChangeEvent)(
                listener,
                rt::same_bytes(code),
                rt::same_bytes(sfi),
                reason,
            );
        }
    }

    #[inline]
    pub unsafe fn WeakCodeClearEvent(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).mutex_));
        for listener in rt::values(
            vector_LogEventListener_ptr::begin(&raw mut (*this).listeners_).__i_,
            vector_LogEventListener_ptr::end(&raw mut (*this).listeners_).__i_,
        ) {
            ((**(listener as *const *const LogEventListener_vtable)).WeakCodeClearEvent)(listener);
        }
    }
}
