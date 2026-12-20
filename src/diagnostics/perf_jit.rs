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

use crate::imports::{__errno_location, fdopen, fwrite, mmap, munmap, open64_2, setvbuf, strerror, sysconf, unlink};
use crate::include::v8_internal::MB;
use crate::include::v8_platform::Platform;
use crate::lib::memory::UniquePtrI8Array;
use crate::lib::ostream::basic_ostream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorI8ArrayUniquePtrAllocator, VectorI8VectorAllocator, VectorWasmFunction};
use crate::lib::x86_64_linux_gnu::bits::confname::_SC_PAGESIZE;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::lazy_instance::LazyInstanceImplRecursiveMutex;
use crate::src::base::logging::{check_eq, check_ne, check_not_null, cmp_ne_impl_ptr_2, fatal, unreachable, v8_fatal};
use crate::src::base::platform::mutex::{LockGuard, RecursiveMutex};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{TimeConstants, TimeDelta, TimeTicks};
use crate::src::base::platform::wrappers::fclose;
use crate::src::base::strings::sn_print_f;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::ConstVector;
use crate::src::baseline::baseline_batch_compiler::Construct;
use crate::src::codegen::source_position::{SourcePosition, SourcePositionInfo};
use crate::src::codegen::source_position_table::{FunctionEntryFilter, IterationFilter, SourcePositionTableIterator};
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::DeoptimizeKind;
use crate::src::copies::base::logging::cmp_ne_impl_isize;
use crate::src::copies::base::macros::round_up_x_i32;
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
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
use crate::src::wasm::wasm_module_sourcemap::WasmModuleSourceMap;

// {PerfJitLogger} is only implemented on Linux & Darwin.

/// Linux perf tool logging support.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfJitLogger {
    pub base: CodeEventLogger,
}

impl PerfJitLogger {
    #[inline]
    pub unsafe fn code_move_event(this: *mut Self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        // Unsupported.
        unreachable!()
    }

    #[inline]
    pub unsafe fn bytecode_move_event(this: *mut Self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {}

    #[inline]
    pub unsafe fn code_disable_opt_event(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }

    /// File buffer size of the low-level log. We don't use the default to
    /// minimize the associated overhead.
    pub const LOG_BUFFER_SIZE: i32 = 2 * MB;

    pub const ELF_MACH_X64: u32 = 62;

    #[inline]
    pub unsafe fn get_elf_mach(this: *mut Self) -> u32 { Self::ELF_MACH_X64 }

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
    pub code_create_event_5: unsafe fn(
        *mut PerfJitLogger,
        u8,
        *const WasmCode,
        ConstVector<i8>,
        basic_string_view<i8, CharTraitsI8>,
        i32,
        i32,
    ),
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
    type_info: std::ptr::null(),
    slots: PerfJitLoggerVtable {
        destroy: PerfJitLogger::destroy,
        delete: |p0| unsafe {
            PerfJitLogger::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        code_create_event: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::code_create_event(
                p0 as *mut CodeEventLogger,
                CodeTag::code_tag(p1),
                rt::same_bytes(p2),
                p3,
            )
        },
        code_create_event_2: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::code_create_event_name(
                p0 as *mut CodeEventLogger,
                CodeTag::code_tag(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::code_create_event_shared_function_info(
                p0 as *mut CodeEventLogger,
                CodeTag::code_tag(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::code_create_event_shared_function_info_with_line(
                p0 as *mut CodeEventLogger,
                CodeTag::code_tag(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::code_create_event_wasm_code(
                p0 as *mut CodeEventLogger,
                CodeTag::code_tag(p1),
                p2,
                p3,
                p4,
                p5,
                p6,
            )
        },
        callback_event: |p0, p1, p2| unsafe {
            CodeEventLogger::callback_event(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        getter_callback_event: |p0, p1, p2| unsafe {
            CodeEventLogger::getter_callback_event(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        setter_callback_event: |p0, p1, p2| unsafe {
            CodeEventLogger::setter_callback_event(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        regexp_code_create_event: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::regexp_code_create_event(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        code_move_event: |p0, p1, p2| unsafe {
            PerfJitLogger::code_move_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        bytecode_move_event: |p0, p1, p2| unsafe {
            PerfJitLogger::bytecode_move_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        shared_function_info_move_event: |p0, p1, p2| unsafe {
            CodeEventLogger::shared_function_info_move_event(p0 as *mut CodeEventLogger, p1, p2)
        },
        native_context_move_event: |p0, p1, p2| unsafe {
            CodeEventLogger::native_context_move_event(p0 as *mut CodeEventLogger, p1, p2)
        },
        code_moving_gc_event: |p0| unsafe { CodeEventLogger::code_moving_gc_event(p0 as *mut CodeEventLogger) },
        code_disable_opt_event: |p0, p1, p2| unsafe {
            PerfJitLogger::code_disable_opt_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::code_deopt_event(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                DeoptimizeKind::deoptimize_kind(p2),
                p3,
                p4,
            )
        },
        code_dependency_change_event: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::code_dependency_change_event(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                p3,
            )
        },
        weak_code_clear_event: |p0| unsafe { CodeEventLogger::weak_code_clear_event(p0 as *mut CodeEventLogger) },
        is_listening_to_code_events: |p0| unsafe {
            CodeEventLogger::is_listening_to_code_events(p0 as *mut CodeEventLogger)
        },
        allows_code_compaction: |p0| unsafe { LogEventListener::allows_code_compaction(p0 as *mut LogEventListener) },
        log_recorded_buffer: |p0, p1, p2, p3, p4| unsafe {
            PerfJitLogger::log_recorded_buffer_abstract_code(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
        },
        log_recorded_buffer_2: PerfJitLogger::log_recorded_buffer,
    },
},));

// Only compile the {PerfJitLogger} on Linux & Darwin.

pub unsafe fn get_file_mutex() -> *mut LazyInstanceImplRecursiveMutex {
    if FILE_MUTEX_GUARD.begin() {
        *FILE_MUTEX.p() = LazyInstanceImplRecursiveMutex::new();
        FILE_MUTEX_GUARD.end();
    }
    FILE_MUTEX.p()
}

pub static FILE_MUTEX: rt::Global<LazyInstanceImplRecursiveMutex> = rt::Global::zeroed();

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfJitCodeUnwindingInfo {
    pub base: PerfJitBase,
    pub unwinding_size: usize,
    pub eh_frame_hdr_size: usize,
    pub mapped_size: usize,
}

pub static FILENAME_FORMAT_STRING: rt::Const<[i8; 15]> = rt::Const::new(rt::chars(b"%s/jit-%d.dump"));

/// Extra padding for the PID in the filename
pub static FILENAME_BUFFER_PADDING: rt::Const<i32> = rt::Const::new(16);

pub static STRING_TERMINATOR: rt::Const<[i8; 1]> = rt::Const::new(rt::zeroed());

/// The following static variables are protected by
/// get_file_mutex().
pub static PROCESS_ID: rt::Global<i32> = rt::Global::new(0);

pub static REFERENCE_COUNT: rt::Global<usize> = rt::Global::new(0);

pub static MARKER_ADDRESS: rt::Global<*mut rt::c_void> = rt::Global::new(std::ptr::null_mut::<rt::c_void>());

pub static CODE_INDEX: rt::Global<usize> = rt::Global::new(0);

pub static PERF_OUTPUT_HANDLE: rt::Global<*mut IOFILE> = rt::Global::new(std::ptr::null_mut::<IOFILE>());

impl PerfJitLogger {
    pub unsafe fn open_jit_dump_file(this: *mut Self) {
        let buffer_size: usize = rt::strlen((*V8_FLAGS.p()).perf_prof_path.to_str())
            .wrapping_add(size_of::<[i8; 15]>())
            .wrapping_add(*FILENAME_BUFFER_PADDING.p() as usize);
        let mut perf_dump_name = rt::room!(UniqueArray<i8>);
        <UniqueArray<i8>>::new_for_overwrite(&raw mut perf_dump_name, buffer_size);
        let _perf_dump_name = rt::guard(&raw mut perf_dump_name);
        let size = sn_print_f(
            <UniqueArray<i8>>::as_span(&raw const perf_dump_name),
            FILENAME_FORMAT_STRING.p() as *const i8,
            rt::va!((*V8_FLAGS.p()).perf_prof_path.value(), *PROCESS_ID.p()),
        );
        check_ne!(size, -1, c"size != -1");
        let fd = open64_2(<UniqueArray<i8>>::begin(&raw const perf_dump_name), 2 | 0o1000 | 0o100 | 0o400000, 0o640);
        if fd == -1 {
            fatal!(
                c"Failure (%s) to open perf-jit file at '%s'".as_ptr(),
                strerror(*__errno_location()),
                <UniqueArray<i8>>::begin(&raw const perf_dump_name)
            );
        }
        // If --perf-prof-delete-file is given, unlink the file right after opening
        // it. This keeps the file handle to the file valid. This only works on Linux,
        // which is the only platform supported for --perf-prof anyway.
        if (*V8_FLAGS.p()).perf_prof_delete_file.to_bool() {
            check_eq!(
                0,
                unlink(<UniqueArray<i8>>::begin(&raw const perf_dump_name)),
                c"0 == unlink(perf_dump_name.begin())"
            );
        }
        // On Linux, call OpenMarkerFile so that perf knows about the file path via
        // an MMAP record.
        // On macOS, don't call OpenMarkerFile because samply has already detected
        // the file path during the call to `open` above (it interposes `open` with
        // a preloaded library), and because the mmap call can be slow.

        let page_size = sysconf(_SC_PAGESIZE as i32); // NOLINT(runtime/int)
        let _cmp = cmp_ne_impl_isize(-1, page_size);
        rt::check!(_cmp, v8_fatal, c"-1 != page_size");
        // Mmap the file so that there is a mmap record in the perf_data file.
        //
        // The map must be PROT_EXEC to ensure it is not ignored by perf record.
        *MARKER_ADDRESS.p() = mmap(std::ptr::null_mut::<rt::c_void>(), page_size as usize, 1 | 4, 2, fd, 0);
        let _cmp = cmp_ne_impl_ptr_2::<rt::c_void>(*MARKER_ADDRESS.p(), usize::MAX as *mut rt::c_void);
        rt::check!(_cmp, v8_fatal, c"marker_address_ != ((void *) -1)");
        *PERF_OUTPUT_HANDLE.p() = fdopen(fd, c"w+".as_ptr());
        check_not_null!(*PERF_OUTPUT_HANDLE.p(), c"(perf_output_handle_) != nullptr");
        setvbuf(*PERF_OUTPUT_HANDLE.p(), std::ptr::null_mut::<i8>(), 0, Self::LOG_BUFFER_SIZE as usize);
    }

    pub unsafe fn close_jit_dump_file(this: *mut Self) {
        if (*PERF_OUTPUT_HANDLE.p()).is_null() {
            return;
        }
        fclose(*PERF_OUTPUT_HANDLE.p());
        *PERF_OUTPUT_HANDLE.p() = std::ptr::null_mut::<IOFILE>();
        let page_size = sysconf(_SC_PAGESIZE as i32); // NOLINT(runtime/int)
        let _cmp = cmp_ne_impl_isize(-1, page_size);
        rt::check!(_cmp, v8_fatal, c"-1 != page_size");
        munmap(*MARKER_ADDRESS.p(), page_size as usize);
    }

    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        CodeEventLogger::construct(this as *mut CodeEventLogger, isolate);
        (*this).base.base.vptr = &raw const PERF_JIT_LOGGER_VTABLE.0.0.slots as *const rt::Table;
        let _guard_file = rt::scoped(LockGuard::<RecursiveMutex>::new(LazyInstanceImplRecursiveMutex::pointer::<16>(
            get_file_mutex(),
        )));
        *PROCESS_ID.p() = OS::get_current_process_id();
        *REFERENCE_COUNT.p() = (*REFERENCE_COUNT.p()).wrapping_add(1);
        // If this is the first logger, open the file and write the header.
        if *REFERENCE_COUNT.p() == 1 {
            Self::open_jit_dump_file(this);
            Self::log_write_header(this);
        }
    }
}

impl Construct<Isolate> for PerfJitLogger {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate) { PerfJitLogger::construct(this, isolate) }
}

impl PerfJitLogger {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const PERF_JIT_LOGGER_VTABLE.0.0.slots as *const rt::Table;
        {
            let _guard_file = rt::scoped(LockGuard::<RecursiveMutex>::new(
                LazyInstanceImplRecursiveMutex::pointer::<16>(get_file_mutex()),
            ));
            *REFERENCE_COUNT.p() = (*REFERENCE_COUNT.p()).wrapping_sub(1);
            // If this was the last logger, close the file.
            if *REFERENCE_COUNT.p() == 0 {
                Self::close_jit_dump_file(this);
            }
        }
        CodeEventLogger::destroy(this as *mut CodeEventLogger);
    }

    pub unsafe fn get_timestamp(this: *mut Self) -> usize {
        TimeDelta::in_nanoseconds(&TimeTicks::now().base.since_origin()) as usize
    }

    pub unsafe fn log_recorded_buffer_abstract_code(
        this: *mut Self,
        abstract_code: Tagged<AbstractCode>,
        maybe_sfi: MaybeDirectHandle<SharedFunctionInfo>,
        name: *const i8,
        length: usize,
    ) {
        if (*V8_FLAGS.p()).perf_basic_prof_only_functions.to_bool() {
            let code_kind = AbstractCode::kind(abstract_code.arrow());
            if !code_kind_is_js_function(code_kind) {
                return;
            }
        }
        let _guard_file = rt::scoped(LockGuard::<RecursiveMutex>::new(LazyInstanceImplRecursiveMutex::pointer::<16>(
            get_file_mutex(),
        )));
        if (*PERF_OUTPUT_HANDLE.p()).is_null() {
            return;
        }
        // We only support non-interpreted functions.
        if !is_code_heap_object(abstract_code.base) {
            return;
        }
        let code = AbstractCode::get_code(abstract_code.arrow());
        // Debug info has to be emitted first.
        let mut sfi = DirectHandle::<SharedFunctionInfo>::new();
        if (*V8_FLAGS.p()).perf_prof.to_bool() && maybe_sfi.to_handle(&raw mut sfi) {
            // TODO(herhut): This currently breaks for js2wasm/wasm2js functions.
            let kind = Code::kind(code.arrow());
            if !matches!(kind, CodeKind::JS_TO_WASM_FUNCTION | CodeKind::WASM_TO_JS_FUNCTION) {
                Self::log_write_debug_info_code(this, code, sfi);
            }
        }
        let code_name = name;
        let code_pointer = Code::instruction_start(code.arrow()) as *mut u8;
        // Unwinding info comes right after debug info.
        if (*V8_FLAGS.p()).perf_prof_unwinding_info.to_bool() {
            Self::log_write_unwinding_info(this, code);
        }
        Self::write_jit_code_load_entry(
            this,
            code_pointer,
            Code::instruction_size(code.arrow()) as u32,
            code_name,
            length,
        );
    }

    pub unsafe fn log_recorded_buffer(this: *mut Self, code: *const WasmCode, name: *const i8, length: usize) {
        let _guard_file = rt::scoped(LockGuard::<RecursiveMutex>::new(LazyInstanceImplRecursiveMutex::pointer::<16>(
            get_file_mutex(),
        )));
        if (*PERF_OUTPUT_HANDLE.p()).is_null() {
            return;
        }
        if (*V8_FLAGS.p()).perf_prof_annotate_wasm.to_bool() {
            Self::log_write_debug_info(this, code);
        }
        Self::write_jit_code_load_entry(
            this,
            WasmCode::instructions(code).begin(),
            WasmCode::instructions(code).length() as u32,
            name,
            length,
        );
    }

    pub unsafe fn write_jit_code_load_entry(
        this: *mut Self,
        code_pointer: *const u8,
        code_size: u32,
        name: *const i8,
        name_length: usize,
    ) {
        let mut code_load = rt::room!(PerfJitCodeLoad);
        code_load.base.event = PerfJitEvent::Load as u32;
        code_load.base.size =
            size_of::<PerfJitCodeLoad>().wrapping_add(name_length).wrapping_add(1).wrapping_add(code_size as usize)
                as u32;
        code_load.base.time_stamp = Self::get_timestamp(this);
        code_load.process_id = *PROCESS_ID.p() as u32;
        code_load.thread_id = OS::get_current_thread_id() as u32;
        code_load.vma = code_pointer as usize;
        code_load.code_address = code_pointer as usize;
        code_load.code_size = code_size as usize;
        code_load.code_id = *CODE_INDEX.p();
        *CODE_INDEX.p() = (*CODE_INDEX.p()).wrapping_add(1);
        Self::log_write_bytes(this, &raw mut code_load as *const i8, size_of::<PerfJitCodeLoad>());
        Self::log_write_bytes(this, name, name_length);
        Self::log_write_bytes(this, STRING_TERMINATOR.p() as *const i8, size_of::<[i8; 1]>());
        Self::log_write_bytes(this, code_pointer as *const i8, code_size as usize);
    }
}

pub static UNKNOWN_SCRIPT_NAME_STRING: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"<unknown>"));

pub const UNKNOWN_SCRIPT_NAME_STRING_LEN: usize = rt::len(UNKNOWN_SCRIPT_NAME_STRING.p()) - 1;

pub unsafe fn get_script_name(
    maybe_script: TaggedObject,
    storage: *mut UniquePtrI8Array,
    no_gc: *const PerThreadAssertScopeEmpty<false>,
) -> ConstVector<i8> {
    if is_script(maybe_script) {
        let name_or_url =
            Script::get_name_or_source_url(cast::<TaggedObject, Tagged<Script>, Script, Object>(maybe_script).arrow());
        if is_seq_one_byte_string(name_or_url) {
            let str_ = cast::<TaggedObject, Tagged<SeqOneByteString>, SeqOneByteString, Object>(name_or_url);
            return ConstVector::with_data(
                SeqOneByteString::get_chars(str_.arrow(), *no_gc) as *const i8,
                String::length(str_.arrow() as *const String) as usize,
            );
        } else if is_string(name_or_url) {
            let mut length: usize = 0;
            UniquePtrI8Array::assign_move(
                storage,
                &mut rt::scoped(String::to_c_string(
                    cast::<TaggedObject, Tagged<String>, String, Object>(name_or_url).arrow(),
                    &raw mut length,
                ))
                .0,
            );
            return ConstVector::with_data((*storage).get(), length);
        }
    }
    ConstVector::with_data(UNKNOWN_SCRIPT_NAME_STRING.p() as *const i8, UNKNOWN_SCRIPT_NAME_STRING_LEN)
}

pub unsafe fn get_source_position_info(
    isolate: *mut Isolate,
    code: Tagged<Code>,
    function: DirectHandle<SharedFunctionInfo>,
    pos: SourcePosition,
) -> SourcePositionInfo {
    if Code::is_turbofanned(code.arrow()) {
        SourcePosition::first_info(&raw const pos, isolate, code)
    } else {
        rt::local!(v = SourcePositionInfo::construct(isolate, pos, function));
        *v
    }
}

impl PerfJitLogger {
    pub unsafe fn log_write_debug_info_code(
        this: *mut Self,
        code: Tagged<Code>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
        // Line ends of all scripts have been initialized prior to this.
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        // The WasmToJS wrapper stubs have source position entries.
        let raw_shared = shared.deref();
        if !SharedFunctionInfo::has_source_code(raw_shared.arrow()) {
            return;
        }
        let mut debug_info = rt::room!(PerfJitCodeDebugInfo);
        let mut size = size_of::<PerfJitCodeDebugInfo>() as u32;
        let source_position_table =
            Code::source_position_table_with_isolate(code.arrow(), (*this).base.isolate, raw_shared);
        // Compute the entry count and get the names of all scripts.
        // Avoid additional work if the script name is repeated. Multiple script
        // names only occur for cross-script inlining.
        let mut entry_count: u32 = 0;
        let mut last_script = TaggedObject::from_tagged_impl(Smi::zero().base);
        let mut last_script_name_size: usize = 0;
        rt::scoped!(VectorI8VectorAllocator, script_names = VectorI8VectorAllocator::new());
        rt::scoped!(VectorI8ArrayUniquePtrAllocator, name_storages = VectorI8ArrayUniquePtrAllocator::new());
        {
            rt::local!(
                iterator = SourcePositionTableIterator::construct(
                    source_position_table,
                    IterationFilter::JavaScriptOnly,
                    FunctionEntryFilter::SkipFunctionEntry
                )
            );
            while !SourcePositionTableIterator::done(iterator) {
                let info = get_source_position_info(
                    (*this).base.isolate,
                    code,
                    shared,
                    SourcePositionTableIterator::source_position(iterator),
                );
                let current_script = TaggedObject::from_tagged_impl(info.script.deref().base.base);
                if current_script.base.ne(last_script.base) {
                    rt::scoped!(UniquePtrI8Array, name_storage = UniquePtrI8Array::new());
                    let name = get_script_name(current_script, &raw mut name_storage, &raw const no_gc);
                    if name_storage.to_bool() {
                        VectorI8ArrayUniquePtrAllocator::push_back_move(&raw mut name_storages, &raw mut name_storage);
                    }
                    VectorI8VectorAllocator::push_back(&raw mut script_names, name);
                    // Add the size of the name after each entry.
                    last_script_name_size = name.size().wrapping_add(size_of::<[i8; 1]>());
                    size = size.wrapping_add(last_script_name_size as u32);
                    last_script = current_script;
                } else {
                    size = size.wrapping_add(last_script_name_size as u32);
                }
                entry_count = entry_count.wrapping_add(1);
                SourcePositionTableIterator::advance(iterator);
            }
        }
        if entry_count == 0 {
            return;
        }
        debug_info.base.event = PerfJitEvent::DebugInfo as u32;
        debug_info.base.time_stamp = Self::get_timestamp(this);
        debug_info.address = Code::instruction_start(code.arrow());
        debug_info.entry_count = entry_count as usize;
        // Add the sizes of fixed parts of entries.
        size = size.wrapping_add(entry_count.wrapping_mul(size_of::<PerfJitDebugEntry>() as u32));
        let padding = (size.wrapping_add(7) & !7).wrapping_sub(size) as i32;
        debug_info.base.size = size.wrapping_add(padding as u32);
        Self::log_write_bytes(this, &raw mut debug_info as *const i8, size_of::<PerfJitCodeDebugInfo>());
        let code_start = Code::instruction_start(code.arrow());
        TaggedObject::assign(&raw mut last_script, Smi::zero().base);
        let mut script_names_index: i32 = -1;
        {
            rt::local!(
                iterator = SourcePositionTableIterator::construct(
                    source_position_table,
                    IterationFilter::JavaScriptOnly,
                    FunctionEntryFilter::SkipFunctionEntry
                )
            );
            while !SourcePositionTableIterator::done(iterator) {
                {
                    let info = get_source_position_info(
                        (*this).base.isolate,
                        code,
                        shared,
                        SourcePositionTableIterator::source_position(iterator),
                    );
                    let current_script = TaggedObject::from_tagged_impl(info.script.deref().base.base);
                    // Advance to this entry's script name *before* writing it, so that each
                    // entry emits the name of its own script run.
                    if current_script.base.ne(last_script.base) {
                        script_names_index = script_names_index.wrapping_add(1);
                        last_script = current_script;
                    }
                    let mut entry = rt::room!(PerfJitDebugEntry);
                    // The entry point of the function will be placed straight after the ELF
                    // header when processed by "perf inject". Adjust the position addresses
                    // accordingly.
                    entry.address = code_start
                        .wrapping_add(SourcePositionTableIterator::code_offset(iterator) as usize)
                        .wrapping_add(Self::ELF_HEADER_SIZE as usize);
                    entry.line_number = info.line.wrapping_add(1);
                    entry.column = info.column.wrapping_add(1);
                    Self::log_write_bytes(this, &raw mut entry as *const i8, size_of::<PerfJitDebugEntry>());
                    let name_string =
                        *VectorI8VectorAllocator::index(&raw mut script_names, script_names_index as usize);
                    Self::log_write_bytes(this, name_string.begin(), name_string.size());
                    Self::log_write_bytes(this, STRING_TERMINATOR.p() as *const i8, size_of::<[i8; 1]>());
                }
                SourcePositionTableIterator::advance(iterator);
            }
        }
        let mut padding_bytes: [i8; 8] = [0; 8];
        Self::log_write_bytes(this, &raw mut padding_bytes as *const i8, padding as usize);
    }

    pub unsafe fn log_write_debug_info(this: *mut Self, code: *const WasmCode) {
        if WasmCode::is_anonymous(code) {
            return;
        }
        let source_map = NativeModule::get_wasm_source_map(WasmCode::native_module(code));
        let code_ref = (*VectorWasmFunction::index_const(
            &raw const (*NativeModule::module(WasmCode::native_module(code))).functions,
            WasmCode::index(code) as usize,
        ))
        .code;
        let code_offset = code_ref.offset();
        let code_end_offset = code_ref.end_offset();
        let mut entry_count: u32 = 0;
        let mut size: u32 = 0;
        if source_map.is_null()
            || !WasmModuleSourceMap::is_valid(source_map)
            || !WasmModuleSourceMap::has_source(source_map, code_offset as usize, code_end_offset as usize)
        {
            return;
        }
        {
            rt::local!(
                iterator = SourcePositionTableIterator::construct_with_bytes(
                    WasmCode::source_positions(code),
                    IterationFilter::JavaScriptOnly,
                    FunctionEntryFilter::SkipFunctionEntry
                )
            );
            while !SourcePositionTableIterator::done(iterator) {
                'next: {
                    let offset = (SourcePositionTableIterator::source_position(iterator).script_offset() as u32)
                        .wrapping_add(code_offset);
                    if !WasmModuleSourceMap::has_valid_entry(source_map, code_offset as usize, offset as usize) {
                        break 'next;
                    }
                    entry_count = entry_count.wrapping_add(1);
                    {
                        rt::temp!(t, basic_string<i8>);
                        size = size.wrapping_add(
                            (<basic_string<i8>>::size({
                                WasmModuleSourceMap::get_filename(t.p(), source_map, offset as usize);
                                t.live()
                            }) as u32)
                                .wrapping_add(1),
                        );
                    }
                }
                SourcePositionTableIterator::advance(iterator);
            }
        }
        if entry_count == 0 {
            return;
        }
        let mut debug_info = rt::room!(PerfJitCodeDebugInfo);
        debug_info.base.event = PerfJitEvent::DebugInfo as u32;
        debug_info.base.time_stamp = Self::get_timestamp(this);
        debug_info.address = WasmCode::instructions(code).begin() as usize;
        debug_info.entry_count = entry_count as usize;
        size = size.wrapping_add(size_of::<PerfJitCodeDebugInfo>() as u32);
        // Add the sizes of fixed parts of entries.
        size = size.wrapping_add(entry_count.wrapping_mul(size_of::<PerfJitDebugEntry>() as u32));
        let padding = (size.wrapping_add(7) & !7).wrapping_sub(size) as i32;
        debug_info.base.size = size.wrapping_add(padding as u32);
        Self::log_write_bytes(this, &raw mut debug_info as *const i8, size_of::<PerfJitCodeDebugInfo>());
        let code_begin = WasmCode::instructions(code).begin() as usize;
        {
            rt::local!(
                iterator = SourcePositionTableIterator::construct_with_bytes(
                    WasmCode::source_positions(code),
                    IterationFilter::JavaScriptOnly,
                    FunctionEntryFilter::SkipFunctionEntry
                )
            );
            while !SourcePositionTableIterator::done(iterator) {
                'next: {
                    let offset = (SourcePositionTableIterator::source_position(iterator).script_offset() as u32)
                        .wrapping_add(code_offset);
                    if !WasmModuleSourceMap::has_valid_entry(source_map, code_offset as usize, offset as usize) {
                        break 'next;
                    }
                    let mut entry = rt::room!(PerfJitDebugEntry);
                    // The entry point of the function will be placed straight after the ELF
                    // header when processed by "perf inject". Adjust the position addresses
                    // accordingly.
                    entry.address = code_begin
                        .wrapping_add(SourcePositionTableIterator::code_offset(iterator) as usize)
                        .wrapping_add(Self::ELF_HEADER_SIZE as usize);
                    entry.line_number =
                        (WasmModuleSourceMap::get_source_line(source_map, offset as usize) as i32).wrapping_add(1);
                    entry.column = 1;
                    Self::log_write_bytes(this, &raw mut entry as *const i8, size_of::<PerfJitDebugEntry>());
                    rt::object!(
                        basic_string<i8>,
                        name_string = WasmModuleSourceMap::get_filename(source_map, offset as usize)
                    );
                    Self::log_write_bytes(
                        this,
                        <basic_string<i8>>::c_str(name_string),
                        <basic_string<i8>>::size(name_string),
                    );
                    Self::log_write_bytes(this, STRING_TERMINATOR.p() as *const i8, size_of::<[i8; 1]>());
                }
                SourcePositionTableIterator::advance(iterator);
            }
        }
        let mut padding_bytes: [i8; 8] = [0; 8];
        Self::log_write_bytes(this, &raw mut padding_bytes as *const i8, padding as usize);
    }

    pub unsafe fn log_write_unwinding_info(this: *mut Self, code: Tagged<Code>) {
        let mut unwinding_info_header = rt::room!(PerfJitCodeUnwindingInfo);
        unwinding_info_header.base.event = PerfJitEvent::UnwindingInfo as u32;
        unwinding_info_header.base.time_stamp = Self::get_timestamp(this);
        unwinding_info_header.eh_frame_hdr_size = EhFrameConstants::EH_FRAME_HDR_SIZE as usize;
        if Code::has_unwinding_info(code.arrow()) {
            unwinding_info_header.unwinding_size = Code::unwinding_info_size(code.arrow()) as usize;
            unwinding_info_header.mapped_size = unwinding_info_header.unwinding_size;
        } else {
            unwinding_info_header.unwinding_size = EhFrameConstants::EH_FRAME_HDR_SIZE as usize;
            unwinding_info_header.mapped_size = 0;
        }
        let content_size =
            size_of::<PerfJitCodeUnwindingInfo>().wrapping_add(unwinding_info_header.unwinding_size) as i32;
        let padding_size = round_up_x_i32(content_size, 8).wrapping_sub(content_size);
        unwinding_info_header.base.size = content_size.wrapping_add(padding_size) as u32;
        Self::log_write_bytes(this, &raw mut unwinding_info_header as *const i8, size_of::<PerfJitCodeUnwindingInfo>());
        if Code::has_unwinding_info(code.arrow()) {
            Self::log_write_bytes(
                this,
                Code::unwinding_info_start(code.arrow()) as *const i8,
                Code::unwinding_info_size(code.arrow()) as usize,
            );
        } else {
            rt::object!(perf_output_stream = OFStream::construct(*PERF_OUTPUT_HANDLE.p()));
            EhFrameWriter::write_empty_eh_frame(perf_output_stream as *mut basic_ostream);
        }
        let mut padding_bytes: [i8; 9] = [0; 9];
        Self::log_write_bytes(this, &raw mut padding_bytes as *const i8, padding_size as usize);
    }

    pub unsafe fn log_write_bytes(this: *mut Self, bytes: *const i8, size: usize) {
        fwrite(bytes as *const rt::c_void, 1, size, *PERF_OUTPUT_HANDLE.p());
    }

    pub unsafe fn log_write_header(this: *mut Self) {
        let mut header = rt::room!(PerfJitHeader);
        header.magic = PerfJitHeader::MAGIC;
        header.version = PerfJitHeader::VERSION;
        header.size = size_of::<PerfJitHeader>() as u32;
        header.elf_mach_target = Self::get_elf_mach(this);
        header.reserved = 0xDEADBEEF;
        header.process_id = *PROCESS_ID.p() as u32;
        let object = V8::get_current_platform();
        header.time_stamp = rt::f64_to_usize(
            Platform::current_clock_time_milliseconds_high_resolution(object)
                * TimeConstants::MICROSECONDS_PER_MILLISECOND as f64,
        );
        header.flags = 0;
        Self::log_write_bytes(this, &raw mut header as *const i8, size_of::<PerfJitHeader>());
    }
}
