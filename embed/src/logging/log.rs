// Copyright 2006-2009 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/log-inl.h, src/logging/log.cc, src/logging/log.h
// What libv8.so has in another form than src/logging/log.rs, or alone.

use super::*;
use crate::include::v8_profiler;
use crate::include::v8_platform::PlatformVtable;
use crate::include::v8_profiler::CodeEventHandlerVtable;

impl ExternalLogEventListener {
    pub unsafe fn code_create_event(&self, tag: CodeTag, code: DirectHandle<AbstractCode>, comment: Ptr<i8>) {
        let mut code_event = CodeEvent::new();
        code_event.code_start_address = code.instruction_start();
        code_event.code_size = code.instruction_size() as usize;
        code_event.function_name =
            <DirectHandle<String>>::from_handle_internalized_string(self.isolate.factory().empty_string());
        code_event.script_name =
            <DirectHandle<String>>::from_handle_internalized_string(self.isolate.factory().empty_string());
        code_event.script_line = 0;
        code_event.script_column = 0;
        code_event.code_type = get_code_event_type_for_tag(tag);
        code_event.comment = comment;
        ((*self.code_event_handler.cast::<Ptr<CodeEventHandlerVtable>>()).handle)(
            self.code_event_handler.raw(),
            code_event.p().raw() as *mut v8_profiler::CodeEvent,
        );
    }

    pub unsafe fn code_create_event_name(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<name::Name>,
    ) {
        let name_string = name::Name::to_function_name(self.isolate, name).to_handle_checked();
        let mut code_event = CodeEvent::new();
        code_event.code_start_address = code.instruction_start();
        code_event.code_size = code.instruction_size() as usize;
        code_event.function_name = name_string;
        code_event.script_name =
            <DirectHandle<String>>::from_handle_internalized_string(self.isolate.factory().empty_string());
        code_event.script_line = 0;
        code_event.script_column = 0;
        code_event.code_type = get_code_event_type_for_tag(tag);
        code_event.comment = Ptr::new(rt::EMPTY.as_ptr());
        ((*self.code_event_handler.cast::<Ptr<CodeEventHandlerVtable>>()).handle)(
            self.code_event_handler.raw(),
            code_event.p().raw() as *mut v8_profiler::CodeEvent,
        );
    }

    pub unsafe fn code_create_event_shared_function_info(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        name: DirectHandle<name::Name>,
    ) {
        let name_string = name::Name::to_function_name(self.isolate, name).to_handle_checked();
        let mut code_event = CodeEvent::new();
        code_event.code_start_address = code.instruction_start();
        code_event.code_size = code.instruction_size() as usize;
        code_event.function_name = name_string;
        code_event.script_name =
            <DirectHandle<String>>::from_handle_internalized_string(self.isolate.factory().empty_string());
        code_event.script_line = 0;
        code_event.script_column = 0;
        code_event.code_type = get_code_event_type_for_tag(tag);
        code_event.comment = Ptr::new(rt::EMPTY.as_ptr());
        ((*self.code_event_handler.cast::<Ptr<CodeEventHandlerVtable>>()).handle)(
            self.code_event_handler.raw(),
            code_event.p().raw() as *mut v8_profiler::CodeEvent,
        );
    }

    pub unsafe fn code_create_event_shared_function_info_with_line(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        source: DirectHandle<name::Name>,
        line: i32,
        column: i32,
    ) {
        let name_string = name::Name::to_function_name(
            self.isolate,
            DirectHandle::from_direct_handle(direct_handle_tagged(shared.name(), self.isolate)),
        )
        .to_handle_checked();
        let source_string = name::Name::to_function_name(self.isolate, source).to_handle_checked();
        let mut code_event = CodeEvent::new();
        code_event.code_start_address = code.instruction_start();
        code_event.code_size = code.instruction_size() as usize;
        code_event.function_name = name_string;
        code_event.script_name = source_string;
        code_event.script_line = line;
        code_event.script_column = column;
        code_event.code_type = get_code_event_type_for_tag(tag);
        code_event.comment = Ptr::new(rt::EMPTY.as_ptr());
        ((*self.code_event_handler.cast::<Ptr<CodeEventHandlerVtable>>()).handle)(
            self.code_event_handler.raw(),
            code_event.p().raw() as *mut v8_profiler::CodeEvent,
        );
    }

    pub unsafe fn regexp_code_create_event(
        &self,
        code: DirectHandle<AbstractCode>,
        escaped_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
    ) {
        let mut code_event = CodeEvent::new();
        code_event.code_start_address = code.instruction_start();
        code_event.code_size = code.instruction_size() as usize;
        code_event.function_name = escaped_source;
        code_event.script_name =
            <DirectHandle<String>>::from_handle_internalized_string(self.isolate.factory().empty_string());
        code_event.script_line = 0;
        code_event.script_column = 0;
        code_event.code_type = get_code_event_type_for_tag(CodeTag::RegExp);
        code_event.comment = Ptr::new(rt::EMPTY.as_ptr());
        ((*self.code_event_handler.cast::<Ptr<CodeEventHandlerVtable>>()).handle)(
            self.code_event_handler.raw(),
            code_event.p().raw() as *mut v8_profiler::CodeEvent,
        );
    }
}

impl ExternalLogEventListener {
    pub unsafe fn code_move_event(&self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        let mut code_event = CodeEvent::new();
        initialize_code_event(
            self.isolate,
            code_event.p(),
            from.instruction_start(),
            to.instruction_start(),
            to.code(ACQUIRE_LOAD).instruction_size(),
        );
        ((*self.code_event_handler.cast::<Ptr<CodeEventHandlerVtable>>()).handle)(
            self.code_event_handler.raw(),
            code_event.p().raw() as *mut v8_profiler::CodeEvent,
        );
    }

    pub unsafe fn bytecode_move_event(&self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {
        let mut code_event = CodeEvent::new();
        initialize_code_event(
            self.isolate,
            code_event.p(),
            from.get_first_bytecode_address(),
            to.get_first_bytecode_address(),
            to.length(),
        );
        ((*self.code_event_handler.cast::<Ptr<CodeEventHandlerVtable>>()).handle)(
            self.code_event_handler.raw(),
            code_event.p().raw() as *mut v8_profiler::CodeEvent,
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
        &self,
        isolate: Ptr<Isolate>,
        code_event_handler: Option<unsafe extern "C" fn(*const JitCodeEvent)>,
    ) {
        CodeEventLogger::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(JIT_LOGGER_VTABLE));
        self.m().code_event_handler = code_event_handler;
        self.logger_mutex.construct();
    }
}

pub unsafe fn prepare_log_file_name(os: Ptr<ostream>, isolate: Ptr<Isolate>, file_name: Ptr<i8>) {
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
                    os.shl_i32(OS::get_current_process_id());
                }
                b't' => {
                    // %t expands to the current time in milliseconds.
                    os.shl_isize({
                        let object = V8::get_current_platform();
                        ((*object.cast::<Ptr<PlatformVtable>>()).current_clock_time_milliseconds)(object.raw())
                    });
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
        &self,
        options: u32,
        event_handler: Option<unsafe extern "C" fn(*const JitCodeEvent)>,
    ) {
        if self.jit_logger.to_bool() {
            check!(
                self.logger().remove_listener(self.jit_logger.get().base.base.p()),
                c"logger()->RemoveListener(jit_logger_.get())"
            );
            self.jit_logger.reset::<(), (), (), ()>(Ptr::null());
            self.isolate.update_log_object_relocation();
        }
        if event_handler.is_some() {
            get_wasm_engine().enable_code_logging(self.isolate);
            self.jit_logger.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_jit_logger(self.isolate, event_handler)).0,
            ));
            self.isolate.update_log_object_relocation();
            check!(
                self.logger().add_listener(self.jit_logger.get().base.base.p()),
                c"logger()->AddListener(jit_logger_.get())"
            );
            if (options & JitCodeEventOptions::JitCodeEventEnumExisting as u32) != 0 {
                let _scope = rt::scoped(HandleScope::new(self.isolate));
                self.log_builtins();
                self.log_code_objects();
                self.log_compiled_functions(true);
            }
        }
    }
}
