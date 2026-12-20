// Copyright 2006-2009 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/log-inl.h, src/logging/log.cc, src/logging/log.h
// What libv8.so has in another form than src/logging/log.rs, or alone.

use super::*;
use crate::include::v8_platform::PlatformVtable;
use crate::include::v8_profiler::CodeEventHandlerVtable;

impl ExternalLogEventListener {
    pub unsafe fn code_create_event(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        comment: *const i8,
    ) {
        let mut code_event = CodeEvent::new();
        code_event.code_start_address = AbstractCode::instruction_start(code.arrow().arrow().arrow());
        code_event.code_size = AbstractCode::instruction_size(code.arrow().arrow().arrow()) as usize;
        code_event.function_name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::empty_string(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>),
        );
        code_event.script_name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::empty_string(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>),
        );
        code_event.script_line = 0;
        code_event.script_column = 0;
        code_event.code_type = get_code_event_type_for_tag(tag);
        code_event.comment = comment;
        ((**((*this).code_event_handler as *const *const CodeEventHandlerVtable)).handle)(
            (*this).code_event_handler,
            &raw mut code_event as *mut v8_profiler::CodeEvent,
        );
    }

    pub unsafe fn code_create_event_name(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<name::Name>,
    ) {
        let name_string = name::Name::to_function_name((*this).isolate, name).to_handle_checked();
        let mut code_event = CodeEvent::new();
        code_event.code_start_address = AbstractCode::instruction_start(code.arrow().arrow().arrow());
        code_event.code_size = AbstractCode::instruction_size(code.arrow().arrow().arrow()) as usize;
        code_event.function_name = name_string;
        code_event.script_name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::empty_string(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>),
        );
        code_event.script_line = 0;
        code_event.script_column = 0;
        code_event.code_type = get_code_event_type_for_tag(tag);
        code_event.comment = rt::EMPTY.as_ptr();
        ((**((*this).code_event_handler as *const *const CodeEventHandlerVtable)).handle)(
            (*this).code_event_handler,
            &raw mut code_event as *mut v8_profiler::CodeEvent,
        );
    }

    pub unsafe fn code_create_event_shared_function_info(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        name: DirectHandle<name::Name>,
    ) {
        let name_string = name::Name::to_function_name((*this).isolate, name).to_handle_checked();
        let mut code_event = CodeEvent::new();
        code_event.code_start_address = AbstractCode::instruction_start(code.arrow().arrow().arrow());
        code_event.code_size = AbstractCode::instruction_size(code.arrow().arrow().arrow()) as usize;
        code_event.function_name = name_string;
        code_event.script_name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::empty_string(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>),
        );
        code_event.script_line = 0;
        code_event.script_column = 0;
        code_event.code_type = get_code_event_type_for_tag(tag);
        code_event.comment = rt::EMPTY.as_ptr();
        ((**((*this).code_event_handler as *const *const CodeEventHandlerVtable)).handle)(
            (*this).code_event_handler,
            &raw mut code_event as *mut v8_profiler::CodeEvent,
        );
    }

    pub unsafe fn code_create_event_shared_function_info_with_line(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        source: DirectHandle<name::Name>,
        line: i32,
        column: i32,
    ) {
        let name_string = name::Name::to_function_name(
            (*this).isolate,
            DirectHandle::<name::Name>::from_direct_handle(direct_handle_tagged::<Tagged<String>, String>(
                SharedFunctionInfo::name(shared.arrow().arrow().arrow()),
                (*this).isolate,
            )),
        )
        .to_handle_checked();
        let source_string = name::Name::to_function_name((*this).isolate, source).to_handle_checked();
        let mut code_event = CodeEvent::new();
        code_event.code_start_address = AbstractCode::instruction_start(code.arrow().arrow().arrow());
        code_event.code_size = AbstractCode::instruction_size(code.arrow().arrow().arrow()) as usize;
        code_event.function_name = name_string;
        code_event.script_name = source_string;
        code_event.script_line = line;
        code_event.script_column = column;
        code_event.code_type = get_code_event_type_for_tag(tag);
        code_event.comment = rt::EMPTY.as_ptr();
        ((**((*this).code_event_handler as *const *const CodeEventHandlerVtable)).handle)(
            (*this).code_event_handler,
            &raw mut code_event as *mut v8_profiler::CodeEvent,
        );
    }

    pub unsafe fn regexp_code_create_event(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        escaped_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
    ) {
        let mut code_event = CodeEvent::new();
        code_event.code_start_address = AbstractCode::instruction_start(code.arrow().arrow().arrow());
        code_event.code_size = AbstractCode::instruction_size(code.arrow().arrow().arrow()) as usize;
        code_event.function_name = escaped_source;
        code_event.script_name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::empty_string(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>),
        );
        code_event.script_line = 0;
        code_event.script_column = 0;
        code_event.code_type = get_code_event_type_for_tag(CodeTag::RegExp);
        code_event.comment = rt::EMPTY.as_ptr();
        ((**((*this).code_event_handler as *const *const CodeEventHandlerVtable)).handle)(
            (*this).code_event_handler,
            &raw mut code_event as *mut v8_profiler::CodeEvent,
        );
    }
}

impl ExternalLogEventListener {
    pub unsafe fn code_move_event(this: *mut Self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        let mut code_event = CodeEvent::new();
        initialize_code_event(
            (*this).isolate,
            &raw mut code_event,
            InstructionStream::instruction_start(from.arrow()),
            InstructionStream::instruction_start(to.arrow()),
            Code::instruction_size(InstructionStream::code(to.arrow(), ACQUIRE_LOAD).arrow()),
        );
        ((**((*this).code_event_handler as *const *const CodeEventHandlerVtable)).handle)(
            (*this).code_event_handler,
            &raw mut code_event as *mut v8_profiler::CodeEvent,
        );
    }

    pub unsafe fn bytecode_move_event(this: *mut Self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {
        let mut code_event = CodeEvent::new();
        initialize_code_event(
            (*this).isolate,
            &raw mut code_event,
            BytecodeArray::get_first_bytecode_address(from.arrow()),
            BytecodeArray::get_first_bytecode_address(to.arrow()),
            BytecodeArray::length(to.arrow()),
        );
        ((**((*this).code_event_handler as *const *const CodeEventHandlerVtable)).handle)(
            (*this).code_event_handler,
            &raw mut code_event as *mut v8_profiler::CodeEvent,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JitLogger {
    pub base: CodeEventLogger,
    pub code_event_handler: Option<unsafe extern "C" fn(*const JitCodeEvent)>,
    pub logger_mutex: Mutex,
}

impl JitLogger {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        code_event_handler: Option<unsafe extern "C" fn(*const JitCodeEvent)>,
    ) {
        CodeEventLogger::construct(this as *mut CodeEventLogger, isolate);
        (*this).base.base.vptr = rt::table!(JIT_LOGGER_VTABLE);
        (*this).code_event_handler = code_event_handler;
        Mutex::construct(&raw mut (*this).logger_mutex);
    }
}

pub unsafe fn prepare_log_file_name(os: *mut ostream, isolate: *mut Isolate, file_name: *const i8) {
    let mut dir_separator_count: i32 = 0;
    let mut p = file_name;
    while *p != 0 {
        if OS::is_directory_separator(*p) {
            dir_separator_count = dir_separator_count.wrapping_add(1);
        }
        p = p.add(1);
    }
    let mut p = file_name;
    while *p != 0 {
        if dir_separator_count == 0 {
            add_isolate_id_if_needed(os, isolate);
            dir_separator_count -= 1;
        }
        if *p as u8 == b'%' {
            p = p.add(1);
            match *p as u8 {
                0 => {
                    // If there's a % at the end of the string we back up
                    // one character so we can escape the loop properly.
                    p = p.sub(1);
                }
                b'p' => {
                    ostream::shl_i32(os, OS::get_current_process_id());
                }
                b't' => {
                    // %t expands to the current time in milliseconds.
                    let object = V8::get_current_platform();
                    ostream::shl_isize(
                        os,
                        ((**(object as *const *const PlatformVtable)).current_clock_time_milliseconds)(object),
                    );
                }
                b'%' => {
                    // %% expands (contracts really) to %.
                    print_i8(os, b'%' as i8);
                }
                _ => {
                    // All other %'s expand to themselves.
                    print_i8(print_i8(os, b'%' as i8), *p);
                }
            }
        } else {
            if OS::is_directory_separator(*p) {
                dir_separator_count = dir_separator_count.wrapping_sub(1);
            }
            print_i8(os, *p);
        }
        p = p.add(1);
    }
}

impl V8FileLogger {
    /// Sets the current code event handler.
    pub unsafe fn set_code_event_handler(
        this: *mut Self,
        options: u32,
        event_handler: Option<unsafe extern "C" fn(*const JitCodeEvent)>,
    ) {
        if (*this).jit_logger.to_bool() {
            check!(
                Logger::remove_listener(Self::logger(this), &raw mut (*(*this).jit_logger.get()).base.base),
                c"logger()->RemoveListener(jit_logger_.get())"
            );
            unique_ptr::<JitLogger, default_delete<JitLogger>>::reset_ptr::<(), (), ()>(
                &raw mut (*this).jit_logger,
                std::ptr::null_mut::<JitLogger>(),
            );
            Isolate::update_log_object_relocation((*this).isolate);
        }
        if event_handler.is_some() {
            WasmEngine::enable_code_logging(get_wasm_engine(), (*this).isolate);
            unique_ptr::<JitLogger, default_delete<JitLogger>>::assign_move::<(), (), ()>(
                &raw mut (*this).jit_logger,
                &mut rt::scoped(make_unique_jit_logger((*this).isolate, event_handler)).0,
            );
            Isolate::update_log_object_relocation((*this).isolate);
            check!(
                Logger::add_listener(Self::logger(this), &raw mut (*(*this).jit_logger.get()).base.base),
                c"logger()->AddListener(jit_logger_.get())"
            );
            if (options & JitCodeEventOptions::JitCodeEventEnumExisting as u32) != 0 {
                let _scope = rt::scoped(HandleScope::new((*this).isolate));
                Self::log_builtins(this);
                Self::log_code_objects(this);
                Self::log_compiled_functions(this, true);
            }
        }
    }
}
