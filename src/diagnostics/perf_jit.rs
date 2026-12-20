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

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::imports::{__errno_location, fdopen, fwrite, mmap, munmap, open64_2f2ec, setvbuf, strerror, sysconf, unlink};
use crate::include::v8_internal::MB;
use crate::include::v8_platform::Platform;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_Vector_const_i8, vector_WasmFunction, vector_unique_ptr_i8_array};
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::x86_64_linux_gnu::bits::confname::_SC_PAGESIZE;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::base::lazy_instance::LazyRecursiveMutex;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpNEImpl_T_T_425_a9825};
use crate::src::base::platform::mutex::{LockGuard, RecursiveMutex};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{TimeConstants, TimeDelta, TimeTicks};
use crate::src::base::platform::wrappers::Fclose;
use crate::src::base::strings::SNPrintF;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::source_position::{SourcePosition, SourcePositionInfo};
use crate::src::codegen::source_position_table::SourcePositionTableIterator;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::DeoptimizeKind;
use crate::src::copies::base::logging::{CmpNEImpl_i32_i32, CmpNEImpl_i32_isize};
use crate::src::copies::base::macros::RoundUp_i32;
use crate::src::diagnostics::eh_frame::{EhFrameConstants, EhFrameWriter};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::init::v8::V8;
use crate::src::logging::code_events::{LogEventListener, LogEventListener_CodeTag};
use crate::src::logging::log::CodeEventLogger;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::internal_Cast_Tagged_Object_SourceLocation_520_19179;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKindIsJSFunction, code_kind};
use crate::src::objects::heap_object::{IsCode_Tagged_HeapObject, IsScript, IsSeqOneByteString, IsString};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqOneByteString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::utils::ostreams::OFStream;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
use crate::src::wasm::wasm_module_sourcemap::WasmModuleSourceMap;

// Only compile the {PerfJitLogger} on Linux & Darwin.

pub unsafe fn GetFileMutex() -> *mut LazyRecursiveMutex {
    if GetFileMutex_file_mutex_guard.begin() {
        *GetFileMutex_file_mutex.p() = LazyRecursiveMutex::new();
        GetFileMutex_file_mutex_guard.end();
    }
    GetFileMutex_file_mutex.p()
}

pub static GetFileMutex_file_mutex: rt::Global<LazyRecursiveMutex> = rt::Global::zeroed();

pub static GetFileMutex_file_mutex_guard: rt::StaticGuard = rt::StaticGuard::new();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfJitHeader {
    pub magic_: u32,
    pub version_: u32,
    pub size_: u32,
    pub elf_mach_target_: u32,
    pub reserved_: u32,
    pub process_id_: u32,
    pub time_stamp_: usize,
    pub flags_: usize,
}

impl PerfJitHeader {
    pub const kMagic: u32 = 0x4A695444;

    pub const kVersion: u32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfJitBase {
    pub event_: u32,
    pub size_: u32,
    pub time_stamp_: usize,
}

pub type PerfJitBase_PerfJitEvent = u32;
impl PerfJitBase {
    pub const kLoad: PerfJitBase_PerfJitEvent = 0;
    pub const kMove: PerfJitBase_PerfJitEvent = 1;
    pub const kDebugInfo: PerfJitBase_PerfJitEvent = 2;
    pub const kClose: PerfJitBase_PerfJitEvent = 3;
    pub const kUnwindingInfo: PerfJitBase_PerfJitEvent = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfJitCodeLoad {
    pub base: PerfJitBase,
    pub process_id_: u32,
    pub thread_id_: u32,
    pub vma_: usize,
    pub code_address_: usize,
    pub code_size_: usize,
    pub code_id_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfJitDebugEntry {
    pub address_: usize,
    pub line_number_: i32,
    pub column_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfJitCodeDebugInfo {
    pub base: PerfJitBase,
    pub address_: usize,
    pub entry_count_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfJitCodeUnwindingInfo {
    pub base: PerfJitBase,
    pub unwinding_size_: usize,
    pub eh_frame_hdr_size_: usize,
    pub mapped_size_: usize,
}

pub static PerfJitLogger_kFilenameFormatString: rt::Const<[i8; 15]> = rt::Const::new(rt::chars(b"%s/jit-%d.dump"));

/// Extra padding for the PID in the filename
pub static PerfJitLogger_kFilenameBufferPadding: rt::Const<i32> = rt::Const::new(16);

pub static kStringTerminator: rt::Const<[i8; 1]> = rt::Const::new(rt::zeroed());

/// The following static variables are protected by
/// GetFileMutex().
pub static PerfJitLogger_process_id_: rt::Global<i32> = rt::Global::new(0);

pub static PerfJitLogger_reference_count_: rt::Global<usize> = rt::Global::new(0);

pub static PerfJitLogger_marker_address_: rt::Global<*mut rt::c_void> =
    rt::Global::new(std::ptr::null_mut::<rt::c_void>());

pub static PerfJitLogger_code_index_: rt::Global<usize> = rt::Global::new(0);

pub static PerfJitLogger_perf_output_handle_: rt::Global<*mut _IO_FILE> =
    rt::Global::new(std::ptr::null_mut::<_IO_FILE>());

impl PerfJitLogger {
    pub unsafe fn OpenJitDumpFile(this: *mut Self) {
        let bufferSize: usize = rt::strlen((*v8_flags.p()).perf_prof_path.to_i8_ptr())
            .wrapping_add(size_of::<[i8; 15]>())
            .wrapping_add(*PerfJitLogger_kFilenameBufferPadding.p() as usize);
        let mut perf_dump_name = rt::room!(UniqueArray<i8, *mut i8>);
        UniqueArray::<i8, *mut i8>::base_NewForOverwrite_usize_e4919(&raw mut perf_dump_name, bufferSize);
        let _perf_dump_name = rt::guard(&raw mut perf_dump_name);
        let size = SNPrintF(
            UniqueArray::<i8, *mut i8>::base_as_span_const_05b4d(&raw const perf_dump_name),
            PerfJitLogger_kFilenameFormatString.p() as *const i8,
            rt::va!((*v8_flags.p()).perf_prof_path.value(), *PerfJitLogger_process_id_.p()),
        );
        let _cmp = CmpNEImpl_i32_i32(size, -1);
        rt::check!(_cmp, V8_Fatal, c"size != -1");
        let fd = open64_2f2ec(
            UniqueArray::<i8, *mut i8>::begin(&raw const perf_dump_name),
            2 | 0o1000 | 0o100 | 0o400000,
            0o640,
        );
        if fd == -1 {
            V8_Fatal(
                c"Failure (%s) to open perf-jit file at '%s'".as_ptr(),
                rt::va!(strerror(*__errno_location()), UniqueArray::<i8, *mut i8>::begin(&raw const perf_dump_name)),
            );
        }
        // If --perf-prof-delete-file is given, unlink the file right after opening
        // it. This keeps the file handle to the file valid. This only works on Linux,
        // which is the only platform supported for --perf-prof anyway.
        if (*v8_flags.p()).perf_prof_delete_file.to_bool() {
            let _cmp =
                base_CmpEQImpl_T_T_424_52daf(0, unlink(UniqueArray::<i8, *mut i8>::begin(&raw const perf_dump_name)));
            rt::check!(_cmp, V8_Fatal, c"0 == unlink(perf_dump_name.begin())");
        }
        // On Linux, call OpenMarkerFile so that perf knows about the file path via
        // an MMAP record.
        // On macOS, don't call OpenMarkerFile because samply has already detected
        // the file path during the call to `open` above (it interposes `open` with
        // a preloaded library), and because the mmap call can be slow.

        let page_size = sysconf(_SC_PAGESIZE as i32); // NOLINT(runtime/int)
        let _cmp = CmpNEImpl_i32_isize(-1, page_size);
        rt::check!(_cmp, V8_Fatal, c"-1 != page_size");
        // Mmap the file so that there is a mmap record in the perf_data file.
        //
        // The map must be PROT_EXEC to ensure it is not ignored by perf record.
        *PerfJitLogger_marker_address_.p() =
            mmap(std::ptr::null_mut::<rt::c_void>(), page_size as usize, 1 | 4, 2, fd, 0);
        let _cmp = base_CmpNEImpl_T_T_425_a9825::<rt::c_void>(
            *PerfJitLogger_marker_address_.p(),
            usize::MAX as *mut rt::c_void,
        );
        rt::check!(_cmp, V8_Fatal, c"marker_address_ != ((void *) -1)");
        *PerfJitLogger_perf_output_handle_.p() = fdopen(fd, c"w+".as_ptr());
        rt::check!(!(*PerfJitLogger_perf_output_handle_.p()).is_null(), V8_Fatal, c"(perf_output_handle_) != nullptr");
        setvbuf(*PerfJitLogger_perf_output_handle_.p(), std::ptr::null_mut::<i8>(), 0, Self::kLogBufferSize as usize);
    }

    pub unsafe fn CloseJitDumpFile(this: *mut Self) {
        if (*PerfJitLogger_perf_output_handle_.p()).is_null() {
            return;
        }
        Fclose(*PerfJitLogger_perf_output_handle_.p());
        *PerfJitLogger_perf_output_handle_.p() = std::ptr::null_mut::<_IO_FILE>();
        let page_size = sysconf(_SC_PAGESIZE as i32); // NOLINT(runtime/int)
        let _cmp = CmpNEImpl_i32_isize(-1, page_size);
        rt::check!(_cmp, V8_Fatal, c"-1 != page_size");
        munmap(*PerfJitLogger_marker_address_.p(), page_size as usize);
    }

    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        CodeEventLogger::ctor(this as *mut CodeEventLogger, isolate);
        (*this).base.base.vptr = &raw const PerfJitLogger_VTABLE.0.0.slots as *const rt::Table;
        let _guard_file = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
            LazyRecursiveMutex::base_Pointer_b39cb(GetFileMutex()),
        ));
        *PerfJitLogger_process_id_.p() = OS::GetCurrentProcessId();
        *PerfJitLogger_reference_count_.p() = (*PerfJitLogger_reference_count_.p()).wrapping_add(1);
        // If this is the first logger, open the file and write the header.
        if *PerfJitLogger_reference_count_.p() == 1 {
            Self::OpenJitDumpFile(this);
            Self::LogWriteHeader(this);
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const PerfJitLogger_VTABLE.0.0.slots as *const rt::Table;
        {
            let _guard_file = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
                LazyRecursiveMutex::base_Pointer_b39cb(GetFileMutex()),
            ));
            *PerfJitLogger_reference_count_.p() = (*PerfJitLogger_reference_count_.p()).wrapping_sub(1);
            // If this was the last logger, close the file.
            if *PerfJitLogger_reference_count_.p() == 0 {
                Self::CloseJitDumpFile(this);
            }
        }
        CodeEventLogger::dtor(this as *mut CodeEventLogger);
    }

    pub unsafe fn GetTimestamp(this: *mut Self) -> usize {
        TimeDelta::InNanoseconds(&TimeTicks::Now().base.since_origin()) as usize
    }

    pub unsafe fn LogRecordedBuffer_Tagged_AbstractCode(
        this: *mut Self,
        abstract_code: internal_Tagged_c3d49<AbstractCode, Tagged_HeapObject>,
        maybe_sfi: MaybeDirectHandle<SharedFunctionInfo>,
        name: *const i8,
        length: usize,
    ) {
        if (*v8_flags.p()).perf_basic_prof_only_functions.to_bool() {
            let code_kind = AbstractCode::kind(abstract_code.op_arrow());
            if !CodeKindIsJSFunction(code_kind) {
                return;
            }
        }
        let _guard_file = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
            LazyRecursiveMutex::base_Pointer_b39cb(GetFileMutex()),
        ));
        if (*PerfJitLogger_perf_output_handle_.p()).is_null() {
            return;
        }
        // We only support non-interpreted functions.
        if !IsCode_Tagged_HeapObject(abstract_code.base) {
            return;
        }
        let code = AbstractCode::GetCode(abstract_code.op_arrow());
        // Debug info has to be emitted first.
        let mut sfi = DirectHandle::<SharedFunctionInfo>::new();
        if (*v8_flags.p()).perf_prof.to_bool() && maybe_sfi.internal_ToHandle_T_const_282_87837(&raw mut sfi) {
            // TODO(herhut): This currently breaks for js2wasm/wasm2js functions.
            let kind = Code::kind(code.op_arrow());
            if kind != code_kind::JS_TO_WASM_FUNCTION && kind != code_kind::WASM_TO_JS_FUNCTION {
                Self::LogWriteDebugInfo_Tagged_Code(this, code, sfi);
            }
        }
        let code_name = name;
        let code_pointer = Code::instruction_start(code.op_arrow()) as *mut u8;
        // Unwinding info comes right after debug info.
        if (*v8_flags.p()).perf_prof_unwinding_info.to_bool() {
            Self::LogWriteUnwindingInfo(this, code);
        }
        Self::WriteJitCodeLoadEntry(
            this,
            code_pointer,
            Code::instruction_size(code.op_arrow()) as u32,
            code_name,
            length,
        );
    }

    pub unsafe fn LogRecordedBuffer(this: *mut Self, code: *const WasmCode, name: *const i8, length: usize) {
        let _guard_file = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
            LazyRecursiveMutex::base_Pointer_b39cb(GetFileMutex()),
        ));
        if (*PerfJitLogger_perf_output_handle_.p()).is_null() {
            return;
        }
        if (*v8_flags.p()).perf_prof_annotate_wasm.to_bool() {
            Self::LogWriteDebugInfo(this, code);
        }
        Self::WriteJitCodeLoadEntry(
            this,
            WasmCode::instructions(code).begin(),
            WasmCode::instructions(code).length() as u32,
            name,
            length,
        );
    }

    pub unsafe fn WriteJitCodeLoadEntry(
        this: *mut Self,
        code_pointer: *const u8,
        code_size: u32,
        name: *const i8,
        name_length: usize,
    ) {
        let mut code_load = rt::room!(PerfJitCodeLoad);
        code_load.base.event_ = PerfJitBase::kLoad;
        code_load.base.size_ =
            size_of::<PerfJitCodeLoad>().wrapping_add(name_length).wrapping_add(1).wrapping_add(code_size as usize)
                as u32;
        code_load.base.time_stamp_ = Self::GetTimestamp(this);
        code_load.process_id_ = *PerfJitLogger_process_id_.p() as u32;
        code_load.thread_id_ = OS::GetCurrentThreadId() as u32;
        code_load.vma_ = code_pointer as usize;
        code_load.code_address_ = code_pointer as usize;
        code_load.code_size_ = code_size as usize;
        code_load.code_id_ = *PerfJitLogger_code_index_.p();
        *PerfJitLogger_code_index_.p() = (*PerfJitLogger_code_index_.p()).wrapping_add(1);
        Self::LogWriteBytes(this, &raw mut code_load as *const i8, size_of::<PerfJitCodeLoad>());
        Self::LogWriteBytes(this, name, name_length);
        Self::LogWriteBytes(this, kStringTerminator.p() as *const i8, size_of::<[i8; 1]>());
        Self::LogWriteBytes(this, code_pointer as *const i8, code_size as usize);
    }
}

pub static kUnknownScriptNameString: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"<unknown>"));

pub const kUnknownScriptNameStringLen: usize = rt::len(kUnknownScriptNameString.p()) - 1;

pub unsafe fn GetScriptName(
    maybeScript: Tagged_Object,
    storage: *mut unique_ptr_i8_array,
    no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) -> base_Vector_d161b<i8> {
    if IsScript(maybeScript) {
        let name_or_url = Script::GetNameOrSourceURL(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Script>(
                maybeScript,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
        if IsSeqOneByteString(name_or_url) {
            let str_ = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SeqOneByteString>(
                name_or_url,
                SourceLocation::CurrentIfDebug(),
            );
            return base_Vector_d161b::<i8>::new_T_usize(
                SeqOneByteString::GetChars(str_.op_arrow(), *no_gc) as *const i8,
                String_::length(str_.op_arrow() as *const String_) as usize,
            );
        } else if IsString(name_or_url) {
            let mut length: usize = 0;
            unique_ptr_i8_array::__Cr_op_assign_T_2ad63(
                storage,
                &mut rt::scoped(String_::ToCString(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                        name_or_url,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    &raw mut length,
                ))
                .0,
            );
            return base_Vector_d161b::<i8>::new_T_usize((*storage).get(), length);
        }
    }
    base_Vector_d161b::<i8>::new_T_usize(kUnknownScriptNameString.p() as *const i8, kUnknownScriptNameStringLen)
}

pub unsafe fn GetSourcePositionInfo(
    isolate: *mut Isolate,
    code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
    function: DirectHandle<SharedFunctionInfo>,
    pos: SourcePosition,
) -> SourcePositionInfo {
    if Code::is_turbofanned(code.op_arrow()) {
        SourcePosition::FirstInfo(&raw const pos, isolate, code)
    } else {
        rt::local!(v_1, SourcePositionInfo);
        SourcePositionInfo::ctor(v_1, isolate, pos, function);
        *v_1
    }
}

impl PerfJitLogger {
    pub unsafe fn LogWriteDebugInfo_Tagged_Code(
        this: *mut Self,
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
        // Line ends of all scripts have been initialized prior to this.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        // The WasmToJS wrapper stubs have source position entries.
        let raw_shared = shared.internal_op_deref_const_6bcd5();
        if !SharedFunctionInfo::HasSourceCode(raw_shared.op_arrow()) {
            return;
        }
        let mut debug_info = rt::room!(PerfJitCodeDebugInfo);
        let mut size = size_of::<PerfJitCodeDebugInfo>() as u32;
        let source_position_table = Code::SourcePositionTable(code.op_arrow(), (*this).base.isolate_, raw_shared);
        // Compute the entry count and get the names of all scripts.
        // Avoid additional work if the script name is repeated. Multiple script
        // names only occur for cross-script inlining.
        let mut entry_count: u32 = 0;
        let mut last_script = Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        let mut last_script_name_size: usize = 0;
        let mut script_names = vector_Vector_const_i8::new();
        let _script_names = rt::guard(&raw mut script_names);
        let mut name_storages = vector_unique_ptr_i8_array::new();
        let _name_storages = rt::guard(&raw mut name_storages);
        {
            rt::local!(iterator, SourcePositionTableIterator);
            SourcePositionTableIterator::ctor_Tagged_TrustedByteArray(
                iterator,
                source_position_table,
                SourcePositionTableIterator::kJavaScriptOnly,
                SourcePositionTableIterator::kSkipFunctionEntry,
            );
            while !SourcePositionTableIterator::done(iterator) {
                let info = GetSourcePositionInfo(
                    (*this).base.isolate_,
                    code,
                    shared,
                    SourcePositionTableIterator::source_position(iterator),
                );
                let current_script =
                    Tagged_Object::new_TaggedImpl_1_usize(info.script.internal_op_deref_const_a21ff().base.base);
                if current_script.base.op_ne::<1>(last_script.base) {
                    let mut name_storage = unique_ptr_i8_array::__Cr_new_435_2f58f();
                    let _name_storage = rt::guard(&raw mut name_storage);
                    let name = GetScriptName(current_script, &raw mut name_storage, &raw const no_gc);
                    if name_storage.__Cr_to_bool_const_66439() {
                        vector_unique_ptr_i8_array::__Cr_push_back_T_e921d(
                            &raw mut name_storages,
                            &raw mut name_storage,
                        );
                    }
                    vector_Vector_const_i8::__Cr_push_back_T_7444b(&raw mut script_names, name);
                    // Add the size of the name after each entry.
                    last_script_name_size = name.size().wrapping_add(size_of::<[i8; 1]>());
                    size = size.wrapping_add(last_script_name_size as u32);
                    last_script = current_script;
                } else {
                    size = size.wrapping_add(last_script_name_size as u32);
                }
                entry_count = entry_count.wrapping_add(1);
                SourcePositionTableIterator::Advance(iterator);
            }
        }
        if entry_count == 0 {
            return;
        }
        debug_info.base.event_ = PerfJitBase::kDebugInfo;
        debug_info.base.time_stamp_ = Self::GetTimestamp(this);
        debug_info.address_ = Code::instruction_start(code.op_arrow());
        debug_info.entry_count_ = entry_count as usize;
        // Add the sizes of fixed parts of entries.
        size = size.wrapping_add(entry_count.wrapping_mul(size_of::<PerfJitDebugEntry>() as u32));
        let padding = (size.wrapping_add(7) & !7).wrapping_sub(size) as i32;
        debug_info.base.size_ = size.wrapping_add(padding as u32);
        Self::LogWriteBytes(this, &raw mut debug_info as *const i8, size_of::<PerfJitCodeDebugInfo>());
        let code_start = Code::instruction_start(code.op_arrow());
        Tagged_Object::op_assign(&raw mut last_script, Smi::zero().base);
        let mut script_names_index: i32 = -1;
        {
            rt::local!(iterator, SourcePositionTableIterator);
            SourcePositionTableIterator::ctor_Tagged_TrustedByteArray(
                iterator,
                source_position_table,
                SourcePositionTableIterator::kJavaScriptOnly,
                SourcePositionTableIterator::kSkipFunctionEntry,
            );
            while !SourcePositionTableIterator::done(iterator) {
                {
                    let info = GetSourcePositionInfo(
                        (*this).base.isolate_,
                        code,
                        shared,
                        SourcePositionTableIterator::source_position(iterator),
                    );
                    let current_script =
                        Tagged_Object::new_TaggedImpl_1_usize(info.script.internal_op_deref_const_a21ff().base.base);
                    // Advance to this entry's script name *before* writing it, so that each
                    // entry emits the name of its own script run.
                    if current_script.base.op_ne::<1>(last_script.base) {
                        script_names_index = script_names_index.wrapping_add(1);
                        last_script = current_script;
                    }
                    let mut entry = rt::room!(PerfJitDebugEntry);
                    // The entry point of the function will be placed straight after the ELF
                    // header when processed by "perf inject". Adjust the position addresses
                    // accordingly.
                    entry.address_ = code_start
                        .wrapping_add(SourcePositionTableIterator::code_offset(iterator) as usize)
                        .wrapping_add(Self::kElfHeaderSize as usize);
                    entry.line_number_ = info.line.wrapping_add(1);
                    entry.column_ = info.column.wrapping_add(1);
                    Self::LogWriteBytes(this, &raw mut entry as *const i8, size_of::<PerfJitDebugEntry>());
                    let name_string =
                        *vector_Vector_const_i8::op_index(&raw mut script_names, script_names_index as usize);
                    Self::LogWriteBytes(this, name_string.begin(), name_string.size());
                    Self::LogWriteBytes(this, kStringTerminator.p() as *const i8, size_of::<[i8; 1]>());
                }
                SourcePositionTableIterator::Advance(iterator);
            }
        }
        let mut padding_bytes: [i8; 8] = [0, 0, 0, 0, 0, 0, 0, 0];
        Self::LogWriteBytes(this, &raw mut padding_bytes as *const i8, padding as usize);
    }

    pub unsafe fn LogWriteDebugInfo(this: *mut Self, code: *const WasmCode) {
        if WasmCode::IsAnonymous(code) {
            return;
        }
        let source_map = NativeModule::GetWasmSourceMap(WasmCode::native_module(code));
        let code_ref = (*vector_WasmFunction::op_index_const(
            &raw const (*NativeModule::module(WasmCode::native_module(code))).functions,
            WasmCode::index(code) as usize,
        ))
        .code;
        let code_offset = code_ref.offset();
        let code_end_offset = code_ref.end_offset();
        let mut entry_count: u32 = 0;
        let mut size: u32 = 0;
        if source_map.is_null()
            || !WasmModuleSourceMap::IsValid(source_map)
            || !WasmModuleSourceMap::HasSource(source_map, code_offset as usize, code_end_offset as usize)
        {
            return;
        }
        {
            rt::local!(iterator, SourcePositionTableIterator);
            SourcePositionTableIterator::ctor(
                iterator,
                WasmCode::source_positions(code),
                SourcePositionTableIterator::kJavaScriptOnly,
                SourcePositionTableIterator::kSkipFunctionEntry,
            );
            while !SourcePositionTableIterator::done(iterator) {
                'next: {
                    let offset = (SourcePositionTableIterator::source_position(iterator).ScriptOffset() as u32)
                        .wrapping_add(code_offset);
                    if !WasmModuleSourceMap::HasValidEntry(source_map, code_offset as usize, offset as usize) {
                        break 'next;
                    }
                    entry_count = entry_count.wrapping_add(1);
                    {
                        rt::temp!(t_1, string);
                        size = size.wrapping_add(
                            (string::__Cr_size_const_a6eef({
                                WasmModuleSourceMap::GetFilename(t_1.p(), source_map, offset as usize);
                                t_1.live()
                            }) as u32)
                                .wrapping_add(1),
                        );
                    }
                }
                SourcePositionTableIterator::Advance(iterator);
            }
        }
        if entry_count == 0 {
            return;
        }
        let mut debug_info = rt::room!(PerfJitCodeDebugInfo);
        debug_info.base.event_ = PerfJitBase::kDebugInfo;
        debug_info.base.time_stamp_ = Self::GetTimestamp(this);
        debug_info.address_ = WasmCode::instructions(code).begin() as usize;
        debug_info.entry_count_ = entry_count as usize;
        size = size.wrapping_add(size_of::<PerfJitCodeDebugInfo>() as u32);
        // Add the sizes of fixed parts of entries.
        size = size.wrapping_add(entry_count.wrapping_mul(size_of::<PerfJitDebugEntry>() as u32));
        let padding = (size.wrapping_add(7) & !7).wrapping_sub(size) as i32;
        debug_info.base.size_ = size.wrapping_add(padding as u32);
        Self::LogWriteBytes(this, &raw mut debug_info as *const i8, size_of::<PerfJitCodeDebugInfo>());
        let code_begin = WasmCode::instructions(code).begin() as usize;
        {
            rt::local!(iterator, SourcePositionTableIterator);
            SourcePositionTableIterator::ctor(
                iterator,
                WasmCode::source_positions(code),
                SourcePositionTableIterator::kJavaScriptOnly,
                SourcePositionTableIterator::kSkipFunctionEntry,
            );
            while !SourcePositionTableIterator::done(iterator) {
                'next: {
                    let offset = (SourcePositionTableIterator::source_position(iterator).ScriptOffset() as u32)
                        .wrapping_add(code_offset);
                    if !WasmModuleSourceMap::HasValidEntry(source_map, code_offset as usize, offset as usize) {
                        break 'next;
                    }
                    let mut entry = rt::room!(PerfJitDebugEntry);
                    // The entry point of the function will be placed straight after the ELF
                    // header when processed by "perf inject". Adjust the position addresses
                    // accordingly.
                    entry.address_ = code_begin
                        .wrapping_add(SourcePositionTableIterator::code_offset(iterator) as usize)
                        .wrapping_add(Self::kElfHeaderSize as usize);
                    entry.line_number_ =
                        (WasmModuleSourceMap::GetSourceLine(source_map, offset as usize) as i32).wrapping_add(1);
                    entry.column_ = 1;
                    Self::LogWriteBytes(this, &raw mut entry as *const i8, size_of::<PerfJitDebugEntry>());
                    rt::local!(name_string, string);
                    WasmModuleSourceMap::GetFilename(name_string, source_map, offset as usize);
                    let _name_string = rt::guard(name_string);
                    Self::LogWriteBytes(
                        this,
                        string::__Cr_c_str_const_e0295(name_string),
                        string::__Cr_size_const_a6eef(name_string),
                    );
                    Self::LogWriteBytes(this, kStringTerminator.p() as *const i8, size_of::<[i8; 1]>());
                }
                SourcePositionTableIterator::Advance(iterator);
            }
        }
        let mut padding_bytes: [i8; 8] = [0, 0, 0, 0, 0, 0, 0, 0];
        Self::LogWriteBytes(this, &raw mut padding_bytes as *const i8, padding as usize);
    }

    pub unsafe fn LogWriteUnwindingInfo(this: *mut Self, code: internal_Tagged_c3d49<Code, Tagged_HeapObject>) {
        let mut unwinding_info_header = rt::room!(PerfJitCodeUnwindingInfo);
        unwinding_info_header.base.event_ = PerfJitBase::kUnwindingInfo;
        unwinding_info_header.base.time_stamp_ = Self::GetTimestamp(this);
        unwinding_info_header.eh_frame_hdr_size_ = EhFrameConstants::kEhFrameHdrSize as usize;
        if Code::has_unwinding_info(code.op_arrow()) {
            unwinding_info_header.unwinding_size_ = Code::unwinding_info_size(code.op_arrow()) as usize;
            unwinding_info_header.mapped_size_ = unwinding_info_header.unwinding_size_;
        } else {
            unwinding_info_header.unwinding_size_ = EhFrameConstants::kEhFrameHdrSize as usize;
            unwinding_info_header.mapped_size_ = 0;
        }
        let content_size =
            size_of::<PerfJitCodeUnwindingInfo>().wrapping_add(unwinding_info_header.unwinding_size_) as i32;
        let padding_size = RoundUp_i32(content_size, 8).wrapping_sub(content_size);
        unwinding_info_header.base.size_ = content_size.wrapping_add(padding_size) as u32;
        Self::LogWriteBytes(this, &raw mut unwinding_info_header as *const i8, size_of::<PerfJitCodeUnwindingInfo>());
        if Code::has_unwinding_info(code.op_arrow()) {
            Self::LogWriteBytes(
                this,
                Code::unwinding_info_start(code.op_arrow()) as *const i8,
                Code::unwinding_info_size(code.op_arrow()) as usize,
            );
        } else {
            rt::local!(perf_output_stream, OFStream);
            OFStream::ctor(perf_output_stream, *PerfJitLogger_perf_output_handle_.p());
            let _perf_output_stream = rt::guard(perf_output_stream);
            EhFrameWriter::WriteEmptyEhFrame(perf_output_stream as *mut ostream);
        }
        let mut padding_bytes: [i8; 9] = [0; 9];
        Self::LogWriteBytes(this, &raw mut padding_bytes as *const i8, padding_size as usize);
    }

    pub unsafe fn LogWriteBytes(this: *mut Self, bytes: *const i8, size: usize) {
        fwrite(bytes as *const rt::c_void, 1, size, *PerfJitLogger_perf_output_handle_.p());
    }

    pub unsafe fn LogWriteHeader(this: *mut Self) {
        let mut header = rt::room!(PerfJitHeader);
        header.magic_ = PerfJitHeader::kMagic;
        header.version_ = PerfJitHeader::kVersion;
        header.size_ = size_of::<PerfJitHeader>() as u32;
        header.elf_mach_target_ = Self::GetElfMach(this);
        header.reserved_ = 0xDEADBEEF;
        header.process_id_ = *PerfJitLogger_process_id_.p() as u32;
        let this_1 = V8::GetCurrentPlatform();
        header.time_stamp_ = rt::f64_to_usize(
            Platform::CurrentClockTimeMillisecondsHighResolution(this_1)
                * TimeConstants::kMicrosecondsPerMillisecond as f64,
        );
        header.flags_ = 0;
        Self::LogWriteBytes(this, &raw mut header as *const i8, size_of::<PerfJitHeader>());
    }
}

// {PerfJitLogger} is only implemented on Linux & Darwin.

/// Linux perf tool logging support.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfJitLogger {
    pub base: CodeEventLogger,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfJitLogger_vtable {
    pub destroy: unsafe fn(*mut PerfJitLogger),
    pub delete: unsafe fn(*mut PerfJitLogger),
    pub CodeCreateEvent: unsafe fn(*mut PerfJitLogger, LogEventListener_CodeTag, usize, *const i8),
    pub CodeCreateEvent_2: unsafe fn(*mut PerfJitLogger, LogEventListener_CodeTag, usize, usize),
    pub CodeCreateEvent_3: unsafe fn(*mut PerfJitLogger, LogEventListener_CodeTag, usize, usize, usize),
    pub CodeCreateEvent_4: unsafe fn(*mut PerfJitLogger, LogEventListener_CodeTag, usize, usize, usize, i32, i32),
    pub CodeCreateEvent_5: unsafe fn(
        *mut PerfJitLogger,
        LogEventListener_CodeTag,
        *const WasmCode,
        base_Vector_d161b<i8>,
        basic_string_view<i8, char_traits_i8>,
        i32,
        i32,
    ),
    pub CallbackEvent: unsafe fn(*mut PerfJitLogger, usize, usize),
    pub GetterCallbackEvent: unsafe fn(*mut PerfJitLogger, usize, usize),
    pub SetterCallbackEvent: unsafe fn(*mut PerfJitLogger, usize, usize),
    pub RegExpCodeCreateEvent: unsafe fn(*mut PerfJitLogger, usize, usize, u32),
    pub CodeMoveEvent: unsafe fn(*mut PerfJitLogger, usize, usize),
    pub BytecodeMoveEvent: unsafe fn(*mut PerfJitLogger, usize, usize),
    pub SharedFunctionInfoMoveEvent: unsafe fn(*mut PerfJitLogger, usize, usize),
    pub NativeContextMoveEvent: unsafe fn(*mut PerfJitLogger, usize, usize),
    pub CodeMovingGCEvent: unsafe fn(*mut PerfJitLogger),
    pub CodeDisableOptEvent: unsafe fn(*mut PerfJitLogger, usize, usize),
    pub CodeDeoptEvent: unsafe fn(*mut PerfJitLogger, usize, DeoptimizeKind, usize, i32),
    pub CodeDependencyChangeEvent: unsafe fn(*mut PerfJitLogger, usize, usize, *const i8),
    pub WeakCodeClearEvent: unsafe fn(*mut PerfJitLogger),
    pub is_listening_to_code_events: unsafe fn(*mut PerfJitLogger) -> bool,
    pub allows_code_compaction: unsafe fn(*mut PerfJitLogger) -> bool,
    pub LogRecordedBuffer: unsafe fn(*mut PerfJitLogger, usize, usize, *const i8, usize),
    pub LogRecordedBuffer_2: unsafe fn(*mut PerfJitLogger, *const WasmCode, *const i8, usize),
}

pub static PerfJitLogger_VTABLE: rt::Const<(rt::VTable<PerfJitLogger_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PerfJitLogger_vtable {
        destroy: PerfJitLogger::dtor,
        delete: |p0| unsafe {
            PerfJitLogger::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CodeCreateEvent: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::CodeCreateEvent(p0 as *mut CodeEventLogger, p1, rt::same_bytes(p2), p3)
        },
        CodeCreateEvent_2: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::CodeCreateEvent_DirectHandle_Name(
                p0 as *mut CodeEventLogger,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        CodeCreateEvent_3: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__dbead(
                p0 as *mut CodeEventLogger,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        CodeCreateEvent_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__ae25f(
                p0 as *mut CodeEventLogger,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        CodeCreateEvent_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::CodeCreateEvent_WasmCode_ptr(p0 as *mut CodeEventLogger, p1, p2, p3, p4, p5, p6)
        },
        CallbackEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::CallbackEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        GetterCallbackEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::GetterCallbackEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        SetterCallbackEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::SetterCallbackEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        RegExpCodeCreateEvent: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::RegExpCodeCreateEvent(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        CodeMoveEvent: |p0, p1, p2| unsafe { PerfJitLogger::CodeMoveEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2)) },
        BytecodeMoveEvent: |p0, p1, p2| unsafe {
            PerfJitLogger::BytecodeMoveEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        SharedFunctionInfoMoveEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::SharedFunctionInfoMoveEvent(p0 as *mut CodeEventLogger, p1, p2)
        },
        NativeContextMoveEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::NativeContextMoveEvent(p0 as *mut CodeEventLogger, p1, p2)
        },
        CodeMovingGCEvent: |p0| unsafe { CodeEventLogger::CodeMovingGCEvent(p0 as *mut CodeEventLogger) },
        CodeDisableOptEvent: |p0, p1, p2| unsafe {
            PerfJitLogger::CodeDisableOptEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        CodeDeoptEvent: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::CodeDeoptEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2, p3, p4)
        },
        CodeDependencyChangeEvent: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::CodeDependencyChangeEvent(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                p3,
            )
        },
        WeakCodeClearEvent: |p0| unsafe { CodeEventLogger::WeakCodeClearEvent(p0 as *mut CodeEventLogger) },
        is_listening_to_code_events: |p0| unsafe {
            CodeEventLogger::is_listening_to_code_events(p0 as *mut CodeEventLogger)
        },
        allows_code_compaction: |p0| unsafe { LogEventListener::allows_code_compaction(p0 as *mut LogEventListener) },
        LogRecordedBuffer: |p0, p1, p2, p3, p4| unsafe {
            PerfJitLogger::LogRecordedBuffer_Tagged_AbstractCode(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
        },
        LogRecordedBuffer_2: PerfJitLogger::LogRecordedBuffer,
    },
},));

impl PerfJitLogger {
    #[inline]
    pub unsafe fn CodeMoveEvent(
        this: *mut Self,
        from: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        to: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
    ) {
        // Unsupported.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn BytecodeMoveEvent(
        this: *mut Self,
        from: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
        to: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
    ) {
    }

    #[inline]
    pub unsafe fn CodeDisableOptEvent(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }

    /// File buffer size of the low-level log. We don't use the default to
    /// minimize the associated overhead.
    pub const kLogBufferSize: i32 = 2 * MB;

    pub const kElfMachX64: u32 = 62;

    #[inline]
    pub unsafe fn GetElfMach(this: *mut Self) -> u32 { Self::kElfMachX64 }

    pub const kElfHeaderSize: i32 = 0x40;
}
