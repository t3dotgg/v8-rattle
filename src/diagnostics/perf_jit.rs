// Copyright 2016 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From src/diagnostics/perf-jit.cc, src/diagnostics/perf-jit.h

use std::ptr;
use crate::imports::{__errno_location, fdopen, fwrite, mmap, munmap, open64_2, setvbuf, strerror, sysconf, unlink};
use crate::include::v8_internal::MB;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorI8UniquePtr, VectorI8Vector};
use crate::lib::x86_64_linux_gnu::bits::confname::_SC_PAGESIZE;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::lazy_instance::LazyRecursiveMutex;
use crate::src::base::logging::{check_eq, check_ne, check_not_null, unreachable, v8_fatal};
use crate::src::base::platform::mutex::RecursiveMutexGuard;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{TimeConstants, TimeTicks};
use crate::src::base::platform::wrappers::fclose;
use crate::src::base::strings::snprintf;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
use crate::src::codegen::source_position::{SourcePosition, SourcePositionInfo};
use crate::src::codegen::source_position_table::{FunctionEntryFilter, IterationFilter, SourcePositionTableIterator};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::DeoptimizeKind;
use crate::src::copies::base::macros::round_up_value_i32;
use crate::src::diagnostics::eh_frame::{EhFrameConstants, EhFrameWriter};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::init::v8::V8;
use crate::src::logging::code_events::{CodeTag, LogEventListener};
use crate::src::logging::log::CodeEventLogger;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind_is_js_function};
use crate::src::objects::heap_object::{is_code_heap_object, is_script, is_seq_one_byte_string, is_string};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqOneByteString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::utils::ostreams::OFStream;
use crate::src::wasm::wasm_code_manager::WasmCode;
use rt::{Place as _, Ptr, Text as _};

// {PerfJitLogger} is only implemented on Linux & Darwin.

/// Linux perf tool logging support.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfJitLogger {
    pub base: CodeEventLogger,
}

rt::derives!(PerfJitLogger, base: CodeEventLogger);

impl PerfJitLogger {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PerfJitLoggerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn code_move_event(&self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        // Unsupported.
        unreachable!()
    }

    #[inline]
    pub unsafe fn bytecode_move_event(&self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {}

    #[inline]
    pub unsafe fn code_disable_opt_event(
        &self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }

    /// File buffer size of the low-level log. We don't use the default to
    /// minimize the associated overhead.
    pub const LOG_BUFFER_SIZE: i32 = 2 * MB;

    pub const ELF_MACH_X64: u32 = 62;

    #[inline]
    pub unsafe fn get_elf_mach(&self) -> u32 { Self::ELF_MACH_X64 }

    pub const ELF_HEADER_SIZE: i32 = 0x40;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfJitLoggerVtable {
    pub destroy: unsafe fn(*mut PerfJitLogger),
    pub delete: unsafe fn(*mut PerfJitLogger),
    pub code_create_event: unsafe fn(*mut PerfJitLogger, u8, usize, *const i8),
    pub code_create_event_2: unsafe fn(*mut PerfJitLogger, u8, usize, usize),
    pub code_create_event_3: unsafe fn(*mut PerfJitLogger, u8, usize, usize, usize),
    pub code_create_event_4: unsafe fn(*mut PerfJitLogger, u8, usize, usize, usize, i32, i32),
    pub code_create_event_5: unsafe fn(*mut PerfJitLogger, u8, *const WasmCode, Vector<i8>, string_view, i32, i32),
    pub callback_event: unsafe fn(*mut PerfJitLogger, usize, usize),
    pub getter_callback_event: unsafe fn(*mut PerfJitLogger, usize, usize),
    pub setter_callback_event: unsafe fn(*mut PerfJitLogger, usize, usize),
    pub regexp_code_create_event: unsafe fn(*mut PerfJitLogger, usize, usize, u32),
    pub code_move_event: unsafe fn(*mut PerfJitLogger, usize, usize),
    pub bytecode_move_event: unsafe fn(*mut PerfJitLogger, usize, usize),
    pub shared_function_info_move_event: unsafe fn(*mut PerfJitLogger, usize, usize),
    pub native_context_move_event: unsafe fn(*mut PerfJitLogger, usize, usize),
    pub code_moving_gc_event: unsafe fn(*mut PerfJitLogger),
    pub code_disable_opt_event: unsafe fn(*mut PerfJitLogger, usize, usize),
    pub code_deopt_event: unsafe fn(*mut PerfJitLogger, usize, u8, usize, i32),
    pub code_dependency_change_event: unsafe fn(*mut PerfJitLogger, usize, usize, *const i8),
    pub weak_code_clear_event: unsafe fn(*mut PerfJitLogger),
    pub is_listening_to_code_events: unsafe fn(*mut PerfJitLogger) -> bool,
    pub allows_code_compaction: unsafe fn(*mut PerfJitLogger) -> bool,
    pub log_recorded_buffer: unsafe fn(*mut PerfJitLogger, usize, usize, *const i8, usize),
    pub log_recorded_buffer_2: unsafe fn(*mut PerfJitLogger, *const WasmCode, *const i8, usize),
}

pub static PERF_JIT_LOGGER_VTABLE: rt::Const<(rt::VTable<PerfJitLoggerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PerfJitLoggerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        code_create_event: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                Ptr::new(p3),
            )
        },
        code_create_event_2: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event_name(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event_shared_function_info(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event_shared_function_info_with_line(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event_wasm_code(
                CodeTag::from_raw(p1),
                Ptr::new(p2),
                p3,
                p4,
                p5,
                p6,
            )
        },
        callback_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).callback_event(rt::same_bytes(p1), p2)
        },
        getter_callback_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).getter_callback_event(rt::same_bytes(p1), p2)
        },
        setter_callback_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).setter_callback_event(rt::same_bytes(p1), p2)
        },
        regexp_code_create_event: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).regexp_code_create_event(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        code_move_event: |p0, p1, p2| unsafe { (*p0).code_move_event(rt::same_bytes(p1), rt::same_bytes(p2)) },
        bytecode_move_event: |p0, p1, p2| unsafe { (*p0).bytecode_move_event(rt::same_bytes(p1), rt::same_bytes(p2)) },
        shared_function_info_move_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).shared_function_info_move_event(p1, p2)
        },
        native_context_move_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).native_context_move_event(p1, p2)
        },
        code_moving_gc_event: |p0| unsafe { Ptr::new(p0 as *mut CodeEventLogger).code_moving_gc_event() },
        code_disable_opt_event: |p0, p1, p2| unsafe {
            (*p0).code_disable_opt_event(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_deopt_event(
                rt::same_bytes(p1),
                DeoptimizeKind::from_raw(p2),
                p3,
                p4,
            )
        },
        code_dependency_change_event: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_dependency_change_event(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                Ptr::new(p3),
            )
        },
        weak_code_clear_event: |p0| unsafe { Ptr::new(p0 as *mut CodeEventLogger).weak_code_clear_event() },
        is_listening_to_code_events: |p0| unsafe { Ptr::new(p0 as *mut CodeEventLogger).is_listening_to_code_events() },
        allows_code_compaction: |p0| unsafe { Ptr::new(p0 as *mut LogEventListener).allows_code_compaction() },
        log_recorded_buffer: |p0, p1, p2, p3, p4| unsafe {
            (*p0).log_recorded_buffer_abstract_code(rt::same_bytes(p1), rt::same_bytes(p2), Ptr::new(p3), p4)
        },
        log_recorded_buffer_2: |p0, p1, p2, p3| unsafe { (*p0).log_recorded_buffer(Ptr::new(p1), Ptr::new(p2), p3) },
    },
},));

// Only compile the {PerfJitLogger} on Linux & Darwin.

pub unsafe fn get_file_mutex() -> Ptr<LazyRecursiveMutex> {
    if FILE_MUTEX_GUARD.begin() {
        *FILE_MUTEX.p().m() = LazyRecursiveMutex::new();
        FILE_MUTEX_GUARD.end();
    }
    FILE_MUTEX.p()
}

pub static FILE_MUTEX: rt::Global<LazyRecursiveMutex> = rt::Global::zeroed();

pub static FILE_MUTEX_GUARD: rt::StaticGuard = rt::StaticGuard::new();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfJitHeader {
    pub magic: u32,
    pub version: u32,
    pub size: u32,
    pub elf_mach_target: u32,
    pub reserved: u32,
    pub process_id: u32,
    pub time_stamp: usize,
    pub flags: usize,
}

impl PerfJitHeader {
    pub const MAGIC: u32 = 0x4A695444;

    pub const VERSION: u32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfJitBase {
    pub event: u32,
    pub size: u32,
    pub time_stamp: usize,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PerfJitEvent {
    Load = 0,
    Move = 1,
    DebugInfo = 2,
    Close = 3,
    UnwindingInfo = 4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfJitCodeLoad {
    pub base: PerfJitBase,
    pub process_id: u32,
    pub thread_id: u32,
    pub vma: usize,
    pub code_address: usize,
    pub code_size: usize,
    pub code_id: usize,
}

rt::derives!(PerfJitCodeLoad, base: PerfJitBase);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfJitDebugEntry {
    pub address: usize,
    pub line_number: i32,
    pub column: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfJitCodeDebugInfo {
    pub base: PerfJitBase,
    pub address: usize,
    pub entry_count: usize,
}

rt::derives!(PerfJitCodeDebugInfo, base: PerfJitBase);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfJitCodeUnwindingInfo {
    pub base: PerfJitBase,
    pub unwinding_size: usize,
    pub eh_frame_hdr_size: usize,
    pub mapped_size: usize,
}

rt::derives!(PerfJitCodeUnwindingInfo, base: PerfJitBase);

pub static FILENAME_FORMAT_STRING: rt::Const<[i8; 15]> = rt::Const::new(rt::chars(b"%s/jit-%d.dump"));

/// Extra padding for the PID in the filename
pub static FILENAME_BUFFER_PADDING: rt::Const<i32> = rt::Const::new(16);

pub static STRING_TERMINATOR: rt::Const<[i8; 1]> = rt::Const::new(rt::zeroed());

/// The following static variables are protected by
/// get_file_mutex().
pub static PROCESS_ID: rt::Global<i32> = rt::Global::new(0);

pub static REFERENCE_COUNT: rt::Global<usize> = rt::Global::new(0);

pub static MARKER_ADDRESS: rt::Global<Ptr<rt::c_void>> = rt::Global::new(Ptr::null());

pub static CODE_INDEX: rt::Global<usize> = rt::Global::new(0);

pub static PERF_OUTPUT_HANDLE: rt::Global<Ptr<IOFILE>> = rt::Global::new(Ptr::null());

impl PerfJitLogger {
    pub unsafe fn open_jit_dump_file(&self) {
        let buffer_size: usize = rt::strlen(V8_FLAGS.perf_prof_path.to_value())
            .wrapping_add(rt::len(FILENAME_FORMAT_STRING.p()))
            .wrapping_add(*FILENAME_BUFFER_PADDING.p() as usize);
        rt::object!(mut perf_dump_name = UniqueArray::<i8>::new_for_overwrite(buffer_size));
        let size = snprintf(
            perf_dump_name.as_span(),
            FILENAME_FORMAT_STRING.p().cast(),
            rt::va!(V8_FLAGS.perf_prof_path.value(), *PROCESS_ID.p()),
        );
        check_ne!(size, -1, c"size != -1");
        let fd = open64_2(perf_dump_name.begin().raw(), 2 | 0o1000 | 0o100 | 0o400000, 0o640);
        if fd == -1 {
            v8_fatal(
                c"Failure (%s) to open perf-jit file at '%s'".p(),
                rt::va!(Ptr::new(strerror(*__errno_location())), perf_dump_name.begin()),
            );
        }
        // If --perf-prof-delete-file is given, unlink the file right after opening
        // it. This keeps the file handle to the file valid. This only works on Linux,
        // which is the only platform supported for --perf-prof anyway.
        if V8_FLAGS.perf_prof_delete_file.to_value() {
            check_eq!(0, unlink(perf_dump_name.begin().raw()), c"0 == unlink(perf_dump_name.begin())");
        }
        // On Linux, call OpenMarkerFile so that perf knows about the file path via
        // an MMAP record.
        // On macOS, don't call OpenMarkerFile because samply has already detected
        // the file path during the call to `open` above (it interposes `open` with
        // a preloaded library), and because the mmap call can be slow.

        let page_size = sysconf(_SC_PAGESIZE as i32); // NOLINT(runtime/int)
        check_ne!(-1, page_size, c"-1 != page_size");
        // Mmap the file so that there is a mmap record in the perf_data file.
        //
        // The map must be PROT_EXEC to ensure it is not ignored by perf record.
        *MARKER_ADDRESS.p().m() = Ptr::new(mmap(ptr::null_mut(), page_size as usize, 1 | 4, 2, fd, 0));
        check_ne!(*MARKER_ADDRESS.p(), Ptr::new(usize::MAX as *mut rt::c_void), c"marker_address_ != ((void *) -1)");
        *PERF_OUTPUT_HANDLE.p().m() = Ptr::new(fdopen(fd, c"w+".as_ptr()));
        check_not_null!(*PERF_OUTPUT_HANDLE.p(), c"(perf_output_handle_) != nullptr");
        setvbuf((*PERF_OUTPUT_HANDLE.p()).raw(), ptr::null_mut(), 0, Self::LOG_BUFFER_SIZE as usize);
    }

    pub unsafe fn close_jit_dump_file(&self) {
        if (*PERF_OUTPUT_HANDLE.p()).is_null() {
            return;
        }
        fclose(*PERF_OUTPUT_HANDLE.p());
        *PERF_OUTPUT_HANDLE.p().m() = Ptr::null();
        let page_size = sysconf(_SC_PAGESIZE as i32); // NOLINT(runtime/int)
        check_ne!(-1, page_size, c"-1 != page_size");
        munmap((*MARKER_ADDRESS.p()).raw(), page_size as usize);
    }

    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        CodeEventLogger::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(PERF_JIT_LOGGER_VTABLE));
        let _guard_file = rt::scoped(RecursiveMutexGuard::new(get_file_mutex().pointer::<16>()));
        *PROCESS_ID.p().m() = OS::get_current_process_id();
        *REFERENCE_COUNT.p().m() = (*REFERENCE_COUNT.p()).wrapping_add(1);
        // If this is the first logger, open the file and write the header.
        if *REFERENCE_COUNT.p() == 1 {
            self.open_jit_dump_file();
            self.log_write_header();
        }
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PERF_JIT_LOGGER_VTABLE));
        {
            let _guard_file = rt::scoped(RecursiveMutexGuard::new(get_file_mutex().pointer::<16>()));
            *REFERENCE_COUNT.p().m() = (*REFERENCE_COUNT.p()).wrapping_sub(1);
            // If this was the last logger, close the file.
            if *REFERENCE_COUNT.p() == 0 {
                self.close_jit_dump_file();
            }
        }
        CodeEventLogger::destroy(self);
    }

    pub unsafe fn get_timestamp(&self) -> usize { TimeTicks::now().since_origin().in_nanoseconds() as usize }

    pub unsafe fn log_recorded_buffer_abstract_code(
        &self,
        abstract_code: Tagged<AbstractCode>,
        maybe_sfi: MaybeDirectHandle<SharedFunctionInfo>,
        name: Ptr<i8>,
        length: usize,
    ) {
        if V8_FLAGS.perf_basic_prof_only_functions.to_value() {
            let code_kind = abstract_code.kind();
            if !code_kind_is_js_function(code_kind) {
                return;
            }
        }
        let _guard_file = rt::scoped(RecursiveMutexGuard::new(get_file_mutex().pointer::<16>()));
        if (*PERF_OUTPUT_HANDLE.p()).is_null() {
            return;
        }
        // We only support non-interpreted functions.
        if !is_code_heap_object(abstract_code.base) {
            return;
        }
        let code = abstract_code.get_code();
        // Debug info has to be emitted first.
        let mut sfi = <DirectHandle<SharedFunctionInfo>>::new();
        if V8_FLAGS.perf_prof.to_value() && maybe_sfi.to_handle(sfi.p()) {
            // TODO(herhut): This currently breaks for js2wasm/wasm2js functions.
            let kind = code.kind();
            if !matches!(kind, CodeKind::JS_TO_WASM_FUNCTION | CodeKind::WASM_TO_JS_FUNCTION) {
                // DCHECK_IMPLIES(is_script(sfi->script()), Cast<Script>(sfi->script())->has_line_ends());
                self.log_write_debug_info_code(code, sfi);
            }
        }
        let code_name = name;
        let code_pointer = Ptr::new(code.instruction_start() as *mut u8);
        // Unwinding info comes right after debug info.
        if V8_FLAGS.perf_prof_unwinding_info.to_value() {
            self.log_write_unwinding_info(code);
        }
        self.write_jit_code_load_entry(code_pointer, code.instruction_size() as u32, code_name, length);
    }

    pub unsafe fn log_recorded_buffer(&self, code: Ptr<WasmCode>, name: Ptr<i8>, length: usize) {
        let _guard_file = rt::scoped(RecursiveMutexGuard::new(get_file_mutex().pointer::<16>()));
        if (*PERF_OUTPUT_HANDLE.p()).is_null() {
            return;
        }
        if V8_FLAGS.perf_prof_annotate_wasm.to_value() {
            self.log_write_debug_info(code);
        }
        self.write_jit_code_load_entry(code.instructions().begin(), code.instructions().length() as u32, name, length);
    }

    pub unsafe fn write_jit_code_load_entry(
        &self,
        code_pointer: Ptr<u8>,
        code_size: u32,
        name: Ptr<i8>,
        name_length: usize,
    ) {
        let mut code_load = rt::room!(PerfJitCodeLoad);
        code_load.event = PerfJitEvent::Load as u32;
        code_load.size =
            size_of::<PerfJitCodeLoad>().wrapping_add(name_length).wrapping_add(1).wrapping_add(code_size as usize)
                as u32;
        code_load.time_stamp = self.get_timestamp();
        code_load.process_id = *PROCESS_ID.p() as u32;
        code_load.thread_id = OS::get_current_thread_id() as u32;
        code_load.vma = code_pointer.raw() as usize;
        code_load.code_address = code_pointer.raw() as usize;
        code_load.code_size = code_size as usize;
        code_load.code_id = *CODE_INDEX.p();
        *CODE_INDEX.p().m() = (*CODE_INDEX.p()).wrapping_add(1);
        self.log_write_bytes(code_load.p().cast(), size_of::<PerfJitCodeLoad>());
        self.log_write_bytes(name, name_length);
        self.log_write_bytes(STRING_TERMINATOR.p().cast(), rt::len(STRING_TERMINATOR.p()));
        self.log_write_bytes(code_pointer.cast(), code_size as usize);
    }
}

pub static UNKNOWN_SCRIPT_NAME_STRING: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"<unknown>"));

pub const UNKNOWN_SCRIPT_NAME_STRING_LEN: usize = rt::len(UNKNOWN_SCRIPT_NAME_STRING.p()) - 1;

pub unsafe fn get_script_name(
    maybe_script: TaggedObject,
    storage: Ptr<UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>>,
    no_gc: Ptr<DisallowGarbageCollection>,
) -> Vector<i8> {
    if is_script(maybe_script) {
        let name_or_url = cast::<Script, Object, _, Tagged<Script>>(maybe_script).get_name_or_source_url();
        if is_seq_one_byte_string(name_or_url) {
            let str_ = cast::<SeqOneByteString, Object, _, Tagged<SeqOneByteString>>(name_or_url);
            return Vector::with_data(str_.get_chars(*no_gc).cast(), str_.length() as usize);
        } else if is_string(name_or_url) {
            let mut length: usize = 0;
            storage.assign_move(Ptr::to(
                &mut rt::scoped(cast::<String, Object, _, Tagged<String>>(name_or_url).to_c_string(length.p())).0,
            ));
            return Vector::with_data(storage.get(), length);
        }
    }
    Vector::with_data(UNKNOWN_SCRIPT_NAME_STRING.p().cast(), UNKNOWN_SCRIPT_NAME_STRING_LEN)
}

pub unsafe fn get_source_position_info(
    isolate: Ptr<Isolate>,
    code: Tagged<Code>,
    function: DirectHandle<SharedFunctionInfo>,
    pos: SourcePosition,
) -> SourcePositionInfo {
    if code.is_turbofanned() {
        pos.first_info(isolate, code)
    } else {
        rt::local!(v = SourcePositionInfo::construct(isolate, pos, function));
        *v
    }
}

impl PerfJitLogger {
    pub unsafe fn log_write_debug_info_code(&self, code: Tagged<Code>, shared: DirectHandle<SharedFunctionInfo>) {
        // Line ends of all scripts have been initialized prior to this.
        let no_gc = DisallowGarbageCollection::new();
        // The WasmToJS wrapper stubs have source position entries.
        let raw_shared = shared.deref();
        if !raw_shared.has_source_code() {
            return;
        }
        let mut debug_info = rt::room!(PerfJitCodeDebugInfo);
        let mut size = size_of::<PerfJitCodeDebugInfo>() as u32;
        let source_position_table = code.source_position_table_with_isolate(self.isolate, raw_shared);
        // Compute the entry count and get the names of all scripts.
        // Avoid additional work if the script name is repeated. Multiple script
        // names only occur for cross-script inlining.
        let mut entry_count: u32 = 0;
        let mut last_script = TaggedObject::from_tagged_impl(Smi::zero().base);
        let mut last_script_name_size: usize = 0;
        rt::scoped!(VectorI8Vector, script_names = VectorI8Vector::new());
        rt::scoped!(VectorI8UniquePtr, name_storages = VectorI8UniquePtr::new());
        {
            rt::local!(
                iterator = SourcePositionTableIterator::construct(
                    source_position_table,
                    IterationFilter::JavaScriptOnly,
                    FunctionEntryFilter::SkipFunctionEntry
                )
            );
            while !iterator.done() {
                let info = get_source_position_info(self.isolate, code, shared, iterator.source_position());
                let current_script = TaggedObject::from_tagged_impl(info.script.deref().base.base);
                if current_script.ne(last_script.base) {
                    rt::scoped!(
                        UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                        name_storage = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
                    );
                    let name = get_script_name(current_script, name_storage.p(), no_gc.p());
                    if name_storage.to_bool() {
                        name_storages.push_back(name_storage.p());
                    }
                    script_names.push_back_copy(name);
                    // Add the size of the name after each entry.
                    last_script_name_size = name.size().wrapping_add(rt::len(STRING_TERMINATOR.p()));
                    size = size.wrapping_add(last_script_name_size as u32);
                    last_script = current_script;
                } else {
                    rt::dcheck!(0 < last_script_name_size);
                    size = size.wrapping_add(last_script_name_size as u32);
                }
                entry_count = entry_count.wrapping_add(1);
                iterator.advance();
            }
        }
        if entry_count == 0 {
            return;
        }
        debug_info.event = PerfJitEvent::DebugInfo as u32;
        debug_info.time_stamp = self.get_timestamp();
        debug_info.address = code.instruction_start();
        debug_info.entry_count = entry_count as usize;
        // Add the sizes of fixed parts of entries.
        size = size.wrapping_add(entry_count.wrapping_mul(size_of::<PerfJitDebugEntry>() as u32));
        let padding = (size.wrapping_add(7) & !7).wrapping_sub(size) as i32;
        debug_info.size = size.wrapping_add(padding as u32);
        self.log_write_bytes(debug_info.p().cast(), size_of::<PerfJitCodeDebugInfo>());
        let code_start = code.instruction_start();
        last_script.assign(Smi::zero().base);
        let mut script_names_index: i32 = -1;
        {
            rt::local!(
                iterator = SourcePositionTableIterator::construct(
                    source_position_table,
                    IterationFilter::JavaScriptOnly,
                    FunctionEntryFilter::SkipFunctionEntry
                )
            );
            while !iterator.done() {
                {
                    let info = get_source_position_info(self.isolate, code, shared, iterator.source_position());
                    let current_script = TaggedObject::from_tagged_impl(info.script.deref().base.base);
                    // Advance to this entry's script name *before* writing it, so that each
                    // entry emits the name of its own script run.
                    if current_script.ne(last_script.base) {
                        script_names_index = script_names_index.wrapping_add(1);
                        last_script = current_script;
                    }
                    let mut entry = rt::room!(PerfJitDebugEntry);
                    // The entry point of the function will be placed straight after the ELF
                    // header when processed by "perf inject". Adjust the position addresses
                    // accordingly.
                    entry.address = code_start
                        .wrapping_add(iterator.code_offset() as usize)
                        .wrapping_add(Self::ELF_HEADER_SIZE as usize);
                    entry.line_number = info.line.wrapping_add(1);
                    entry.column = info.column.wrapping_add(1);
                    self.log_write_bytes(entry.p().cast(), size_of::<PerfJitDebugEntry>());
                    let name_string = *script_names.index_mut(script_names_index as usize);
                    self.log_write_bytes(name_string.begin(), name_string.size());
                    self.log_write_bytes(STRING_TERMINATOR.p().cast(), rt::len(STRING_TERMINATOR.p()));
                }
                iterator.advance();
            }
        }
        let mut padding_bytes: [i8; 8] = [0; 8];
        self.log_write_bytes(padding_bytes.p().cast(), padding as usize);
    }

    pub unsafe fn log_write_debug_info(&self, code: Ptr<WasmCode>) {
        if code.is_anonymous() {
            return;
        }
        let source_map = code.native_module().get_wasm_source_map();
        let code_ref = code.native_module().module().functions.index(code.index() as usize).code;
        let code_offset = code_ref.offset();
        let code_end_offset = code_ref.end_offset();
        let mut entry_count: u32 = 0;
        let mut size: u32 = 0;
        if source_map.is_null()
            || !source_map.is_valid()
            || !source_map.has_source(code_offset as usize, code_end_offset as usize)
        {
            return;
        }
        {
            rt::local!(
                iterator = SourcePositionTableIterator::construct_with_bytes(
                    code.source_positions(),
                    IterationFilter::JavaScriptOnly,
                    FunctionEntryFilter::SkipFunctionEntry
                )
            );
            while !iterator.done() {
                'next: {
                    let offset = (iterator.source_position().script_offset() as u32).wrapping_add(code_offset);
                    if !source_map.has_valid_entry(code_offset as usize, offset as usize) {
                        break 'next;
                    }
                    entry_count = entry_count.wrapping_add(1);
                    rt::object!(string, t = source_map.get_filename(offset as usize));
                    size = size.wrapping_add((t.size() as u32).wrapping_add(1));
                }
                iterator.advance();
            }
        }
        if entry_count == 0 {
            return;
        }
        let mut debug_info = rt::room!(PerfJitCodeDebugInfo);
        debug_info.event = PerfJitEvent::DebugInfo as u32;
        debug_info.time_stamp = self.get_timestamp();
        debug_info.address = code.instructions().begin().raw() as usize;
        debug_info.entry_count = entry_count as usize;
        size = size.wrapping_add(size_of::<PerfJitCodeDebugInfo>() as u32);
        // Add the sizes of fixed parts of entries.
        size = size.wrapping_add(entry_count.wrapping_mul(size_of::<PerfJitDebugEntry>() as u32));
        let padding = (size.wrapping_add(7) & !7).wrapping_sub(size) as i32;
        debug_info.size = size.wrapping_add(padding as u32);
        self.log_write_bytes(debug_info.p().cast(), size_of::<PerfJitCodeDebugInfo>());
        let code_begin = code.instructions().begin().raw() as usize;
        {
            rt::local!(
                iterator = SourcePositionTableIterator::construct_with_bytes(
                    code.source_positions(),
                    IterationFilter::JavaScriptOnly,
                    FunctionEntryFilter::SkipFunctionEntry
                )
            );
            while !iterator.done() {
                'next: {
                    let offset = (iterator.source_position().script_offset() as u32).wrapping_add(code_offset);
                    if !source_map.has_valid_entry(code_offset as usize, offset as usize) {
                        break 'next;
                    }
                    let mut entry = rt::room!(PerfJitDebugEntry);
                    // The entry point of the function will be placed straight after the ELF
                    // header when processed by "perf inject". Adjust the position addresses
                    // accordingly.
                    entry.address = code_begin
                        .wrapping_add(iterator.code_offset() as usize)
                        .wrapping_add(Self::ELF_HEADER_SIZE as usize);
                    entry.line_number = (source_map.get_source_line(offset as usize) as i32).wrapping_add(1);
                    entry.column = 1;
                    self.log_write_bytes(entry.p().cast(), size_of::<PerfJitDebugEntry>());
                    rt::object!(string, name_string = source_map.get_filename(offset as usize));
                    self.log_write_bytes(name_string.c_str(), name_string.size());
                    self.log_write_bytes(STRING_TERMINATOR.p().cast(), rt::len(STRING_TERMINATOR.p()));
                }
                iterator.advance();
            }
        }
        let mut padding_bytes: [i8; 8] = [0; 8];
        self.log_write_bytes(padding_bytes.p().cast(), padding as usize);
    }

    pub unsafe fn log_write_unwinding_info(&self, code: Tagged<Code>) {
        let mut unwinding_info_header = rt::room!(PerfJitCodeUnwindingInfo);
        unwinding_info_header.event = PerfJitEvent::UnwindingInfo as u32;
        unwinding_info_header.time_stamp = self.get_timestamp();
        unwinding_info_header.eh_frame_hdr_size = EhFrameConstants::EH_FRAME_HDR_SIZE as usize;
        if code.has_unwinding_info() {
            unwinding_info_header.unwinding_size = code.unwinding_info_size() as usize;
            unwinding_info_header.mapped_size = unwinding_info_header.unwinding_size;
        } else {
            unwinding_info_header.unwinding_size = EhFrameConstants::EH_FRAME_HDR_SIZE as usize;
            unwinding_info_header.mapped_size = 0;
        }
        let content_size =
            size_of::<PerfJitCodeUnwindingInfo>().wrapping_add(unwinding_info_header.unwinding_size) as i32;
        let padding_size = round_up_value_i32(content_size, 8).wrapping_sub(content_size);
        unwinding_info_header.size = content_size.wrapping_add(padding_size) as u32;
        self.log_write_bytes(unwinding_info_header.p().cast(), size_of::<PerfJitCodeUnwindingInfo>());
        if code.has_unwinding_info() {
            self.log_write_bytes(Ptr::new(code.unwinding_info_start() as *mut i8), code.unwinding_info_size() as usize);
        } else {
            rt::object!(perf_output_stream = OFStream::construct(*PERF_OUTPUT_HANDLE.p()));
            EhFrameWriter::write_empty_eh_frame(perf_output_stream.cast());
        }
        let mut padding_bytes: [i8; 9] = [0; 9];
        rt::dcheck!(padding_size < rt::len(padding_bytes.p()) as i32);
        self.log_write_bytes(padding_bytes.p().cast(), padding_size as usize);
    }

    pub unsafe fn log_write_bytes(&self, bytes: Ptr<i8>, size: usize) {
        fwrite(bytes.raw() as *const rt::c_void, 1, size, (*PERF_OUTPUT_HANDLE.p()).raw());
        // DCHECK_EQ(size, rv);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn log_write_header(&self) {
        rt::dcheck!(!(*PERF_OUTPUT_HANDLE.p()).is_null());
        let mut header = rt::room!(PerfJitHeader);
        header.magic = PerfJitHeader::MAGIC;
        header.version = PerfJitHeader::VERSION;
        header.size = size_of::<PerfJitHeader>() as u32;
        header.elf_mach_target = self.get_elf_mach();
        header.reserved = 0xDEADBEEF;
        header.process_id = *PROCESS_ID.p() as u32;
        header.time_stamp = rt::f64_to_usize(
            V8::get_current_platform().current_clock_time_milliseconds_high_resolution()
                * TimeConstants::MICROSECONDS_PER_MILLISECOND as f64,
        );
        header.flags = 0;
        self.log_write_bytes(header.p().cast(), size_of::<PerfJitHeader>());
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/diagnostics/perf_jit.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
