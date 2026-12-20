// Copyright 2006-2009 the V8 project authors. All rights reserved.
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
// Tests of logging functions from log.h
//
// From test/unittests/logging/log-unittest.cc

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{
    flush_i8_char_traits_i8, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::imports::{fclose, rewind, strtoull};
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{DontDelete, None_, Object, side_effect_type};
use crate::include::v8_primitive::{
    Boolean, Name, Number, Primitive, String_, String__ExternalStringResource, String__ExternalStringResourceBase,
    String__ExternalStringResourceBase_SharedMemoryUsageRecorder, String__WriteFlags, Undefined, new_string_type,
};
use crate::include::v8_profiler::{CodeEvent, CodeEventHandler};
use crate::include::v8_script::{
    Script, ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_CompileOptions,
    ScriptCompiler_ConsumeCodeCacheTask, ScriptCompiler_Source, UnboundScript,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__hash_table::{__Cr_op_eq_T_T_6fbb5, __hash_iterator_677f};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_1685, unique_ptr_1c7d, unique_ptr_2f5e, unique_ptr_2ff4, unique_ptr_34c3,
    unique_ptr_510c, unique_ptr_555a, unique_ptr_6972, unique_ptr_76fc, unique_ptr_8624, unique_ptr_8a45,
    unique_ptr_9bbb, unique_ptr_9ee9, unique_ptr_Allocator, unique_ptr_a685, unique_ptr_ab7b, unique_ptr_bf77,
    unique_ptr_ea87, unique_ptr_fa83,
};
use crate::lib::__utility::pair::pair_const_usize_string;
use crate::lib::__vector::vector::{vector_string, vector_vector_string};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::{getline_i8_char_traits_i8_allocator_i8_i8, istream};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, __hash_map_iterator, unordered_map_usize_string};
use crate::lib::unordered_set::unordered_set_usize;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::api::api::{Utils, ValidateCallbackInfo_Value};
use crate::src::base::logging::{CmpGEImpl_usize_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::strings::SNPrintF;
use crate::src::base::unique_array::UniqueArray;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::assert_scope::DisallowCompilation;
use crate::src::copies::base::logging::{CmpEQImpl_usize_i32, CmpGTImpl_usize_i32};
use crate::src::copies::lib::sstream::istringstream;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap::HeapObjectIterator;
use crate::src::logging::code_events::Logger;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::log_file::LogFile_kLogToTemporaryFile;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::heap_object::IsMap_Tagged_HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::string::{ExternalString, ExternalTwoByteString};
use crate::src::objects::tagged_impl::Print_1_usize;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::ReadFile__IO_FILE_ptr;
use crate::src::utils::version::Version;
use crate::test_::unittests::copies::lib::__algorithm::copy::copy_const_i8_ptr_u16_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_623c, GetTypeId_LogAllTest, GetTypeId_LogExternalLogEventListenerTest, GetTypeId_LogFunctionEventsTest,
    GetTypeId_LogMapsCodeTest, GetTypeId_LogMapsTest, GetTypeId_LogTest, GetTypeId_LogTimerTest, GetTypeId_be17,
    GetTypeId_d1aa, GetTypeId_eaf3, internal_GetTypeId_TestWithIsolate_417_8eb79,
};
use crate::test_::unittests::test_utils::{FakeCodeEventLogger, TestWithIsolate, WithDefaultPlatformMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTest {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTest_vtable {
    pub destroy: unsafe fn(*mut LogTest),
    pub delete: unsafe fn(*mut LogTest),
    pub SetUp: unsafe fn(*mut LogTest),
    pub TearDown: unsafe fn(*mut LogTest),
    pub TestBody: unsafe fn(*mut LogTest),
    pub Setup: unsafe fn(*mut LogTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogTest_VTABLE: rt::Const<(rt::VTable<LogTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogTest_vtable {
        destroy: LogTest::dtor,
        delete: |p0| unsafe {
            LogTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const LogTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }

    #[inline]
    pub unsafe fn SetUpTestSuite() {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).log, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).prof, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).log_code, true);
        FlagValue::<*const i8>::Set_i8_ptr(&raw mut (*v8_flags.p()).logfile, *LogFile_kLogToTemporaryFile.p());
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).logfile_per_isolate, false);
    }
}

pub unsafe fn Split(ret: *mut vector_string, s: *const basic_string<i8>, delimiter: i8) {
    *ret = vector_string::new();
    let _result = rt::guard(ret);
    rt::local!(line, basic_string<i8>);
    <basic_string<i8>>::ctor(line);
    let _line = rt::guard(line);
    rt::local!(stream, istringstream);
    istringstream::__Cr_ctor_string_ref_u32_1dc80(stream, s, ios_base::in_);
    let _stream = rt::guard(stream);
    while ios::to_bool(rt::virtual_base_const::<istream, ios>(
        getline_i8_char_traits_i8_allocator_i8_i8(stream as *mut istream, line, delimiter),
        -3,
    )) {
        vector_string::__Cr_push_back_string_ref_ccded(ret, line);
    }
    core::mem::forget(_result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedLoggerInitializer {
    pub temp_file_: *mut _IO_FILE,
    pub isolate_: *mut Isolate,
    pub isolate_scope_: Isolate_Scope,
    pub scope_: HandleScope,
    pub env_: Local<Context>,
    pub raw_log_: basic_string<i8>,
    pub log_: vector_string,
}

impl rt::Destroy for ScopedLoggerInitializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedLoggerInitializer) { ScopedLoggerInitializer::dtor(this) }
}

impl ScopedLoggerInitializer {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).temp_file_ = std::ptr::null_mut::<_IO_FILE>();
        (*this).isolate_ = isolate;
        (*this).isolate_scope_ = Isolate_Scope::new(isolate);
        (*this).scope_ = HandleScope::new(isolate);
        (*this).env_ = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        <basic_string<i8>>::ctor(&raw mut (*this).raw_log_);
        (*this).log_ = vector_string::new();
        Context::Enter(Local::<Context>::op_arrow(&raw const (*this).env_));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Context::Exit(Local::<Context>::op_arrow(&raw const (*this).env_));
        let log_file = V8FileLogger::TearDownAndGetLogFile(Self::v8_file_logger(this));
        if !log_file.is_null() {
            fclose(log_file);
        }
        vector_string::__Cr_dtor_617c0(&raw mut (*this).log_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).raw_log_);
        HandleScope::dtor(&raw mut (*this).scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
    }

    #[inline]
    pub unsafe fn env(this: *mut Self) -> *mut Local<Context> { &raw mut (*this).env_ }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn i_isolate(this: *mut Self) -> *mut crate::src::execution::isolate::Isolate {
        Self::isolate(this) as *mut crate::src::execution::isolate::Isolate
    }

    #[inline]
    pub unsafe fn v8_file_logger(this: *mut Self) -> *mut V8FileLogger {
        crate::src::execution::isolate::Isolate::v8_file_logger(Self::i_isolate(this))
    }

    #[inline]
    pub unsafe fn logger(this: *mut Self) -> *mut Logger {
        crate::src::execution::isolate::Isolate::logger(Self::i_isolate(this))
    }

    #[inline]
    pub unsafe fn PrintLog(this: *mut Self) {
        rt::local!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os = rt::guard(os);
        ostream::__Cr_op_shl_fn_54236(
            op_shl_i8_char_traits_i8_allocator_i8(os as *mut ostream, &raw const (*this).raw_log_),
            Some(flush_i8_char_traits_i8),
        );
    }

    #[inline]
    pub unsafe fn StopLogging(this: *mut Self) {
        let mut exists = false;
        {
            rt::temp!(t_1, basic_string<i8>);
            ReadFile__IO_FILE_ptr(t_1.p(), Self::StopLoggingGetTempFile(this), &raw mut exists, true);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).raw_log_, t_1.live());
        }
        {
            rt::temp!(t_2, vector_string);
            Split(t_2.p(), &raw const (*this).raw_log_, b'\n' as i8);
            vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*this).log_, t_2.live());
        }
        rt::check!(exists, V8_Fatal, c"exists");
    }

    /// Searches |log_| for a line which contains all the strings in |search_terms|
    /// as substrings, starting from the index |start|, and returns the index of
    /// the found line. Returns std::string::npos if no line is found.
    #[inline]
    pub unsafe fn IndexOfLine(this: *mut Self, search_terms: *const vector_string, start: usize) -> usize {
        let mut i = start;
        while i < vector_string::size(&raw const (*this).log_) {
            let line = vector_string::__Cr_at_usize_ca7ed(&raw mut (*this).log_, i) as *const basic_string<i8>;
            let mut all_terms_found = true;
            for term in
                rt::each(vector_string::begin_const(search_terms).__i_, vector_string::end_const(search_terms).__i_)
            {
                all_terms_found &= <basic_string<i8>>::find_string_ref(line, term, 0) != usize::MAX;
            }
            if all_terms_found {
                return i;
            }
            i = i.wrapping_add(1);
        }
        usize::MAX
    }

    #[inline]
    pub unsafe fn ContainsLine(this: *mut Self, search_terms: *const vector_string, start: usize) -> bool {
        Self::IndexOfLine(this, search_terms, start) != usize::MAX
    }

    /// Calls IndexOfLine for each set of substring terms in
    /// |all_line_search_terms|, in order. Returns true if they're all found.
    #[inline]
    pub unsafe fn ContainsLinesInOrder(
        this: *mut Self,
        all_line_search_terms: *const vector_vector_string,
        mut start: usize,
    ) -> bool {
        let _cmp = CmpGTImpl_usize_i32(vector_string::size(&raw const (*this).log_), 0);
        rt::check!(_cmp, V8_Fatal, c"log_.size() > 0");
        for search_terms in rt::each(
            vector_vector_string::begin_const(all_line_search_terms).__i_,
            vector_vector_string::end_const(all_line_search_terms).__i_,
        ) {
            let next = Self::IndexOfLine(this, search_terms, start);
            if next == usize::MAX {
                let mut i: usize = 0;
                while i < vector_string::size(search_terms) {
                    rt::printf(
                        c"%s ".as_ptr(),
                        rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index_const(
                            search_terms,
                            i
                        ))),
                    );
                    i = i.wrapping_add(1);
                }
                rt::printf(c" -- mismatch\n".as_ptr(), rt::va!());
                rt::printf(c"Log contents:\n".as_ptr(), rt::va!());
                let mut i = start;
                while i < vector_string::size(&raw const (*this).log_) {
                    rt::printf(
                        c"%s\n".as_ptr(),
                        rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::__Cr_at_usize_ca7ed(
                            &raw mut (*this).log_,
                            start
                        ))),
                    );
                    i = i.wrapping_add(1);
                }
                return false;
            }
            start = next.wrapping_add(1); // Skip the found line.
        }
        true
    }

    #[inline]
    pub unsafe fn ExtractLogAddresses(
        ret: *mut unordered_set_usize,
        this: *mut Self,
        search_term: *mut basic_string<i8>,
        address_column: usize,
        allow_duplicates: bool,
    ) {
        let _cmp = CmpGTImpl_usize_i32(vector_string::size(&raw const (*this).log_), 0);
        rt::check!(_cmp, V8_Fatal, c"log_.size() > 0");
        // Map addresses of Maps to log_lines.
        let mut map = unordered_map_usize_string::new();
        let _map = rt::guard(&raw mut map);
        let mut current: usize = 0;
        loop {
            {
                rt::temp!(t_2, [basic_string<i8>; 1]);
                rt::temp!(t_1, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_1.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                                t_2.p() as *mut basic_string<i8>,
                                search_term,
                            );
                            t_2.live()
                        } as *const basic_string<i8>,
                        __size_: 1,
                    },
                );
                current = Self::IndexOfLine(this, t_1.live(), current);
            }
            if current == usize::MAX {
                break;
            }
            rt::local!(current_line, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                current_line,
                vector_string::__Cr_at_usize_ca7ed(&raw mut (*this).log_, current),
            );
            let _current_line = rt::guard(current_line);
            rt::local!(columns, vector_string);
            Split(columns, current_line, b',' as i8);
            let _columns = rt::guard(columns);
            current = current.wrapping_add(1); // Skip the found line.
            // TODO(crbug.com/v8/8084): These two continue lines should really be
            // errors. But on Windows the log is sometimes mysteriously cut off at the
            // end. If the cut-off point happens to fall in the address field, the
            // conditions will be triggered.
            if address_column >= vector_string::size(columns) {
                continue;
            }
            let address = strtoull(
                <basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::__Cr_at_usize_ca7ed(columns, address_column)),
                std::ptr::null_mut::<*mut i8>(),
                16,
            ) as usize;
            if address == 0 {
                continue;
            }
            if !allow_duplicates {
                let match_ = unordered_map_usize_string::__Cr_find_usize_ref_d1561(&raw mut map, &raw const address);
                // Ignore same address but different log line.
                if !__Cr_op_eq_T_T_95895::<usize, basic_string<i8>>(
                    match_,
                    unordered_map_usize_string::end(&raw mut map),
                ) && <basic_string<i8>>::compare_string_ref(&raw const (*match_.op_arrow()).second, current_line)
                    == 0
                {
                    for i in 0..current {
                        rt::printf(
                            c"%s\n".as_ptr(),
                            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::__Cr_at_usize_ca7ed(
                                &raw mut (*this).log_,
                                i
                            ))),
                        );
                    }
                    rt::printf(c"%zu\n".as_ptr(), rt::va!(current));
                    V8_Fatal(
                        c"%s, ... %p apperead twice:\n    %s".as_ptr(),
                        rt::va!(
                            <basic_string<i8>>::__Cr_c_str_const_e0295(search_term),
                            address as *mut rt::c_void,
                            <basic_string<i8>>::__Cr_c_str_const_e0295(current_line)
                        ),
                    );
                }
            }
            {
                rt::temp!(t_4, pair_const_usize_string);
                pair_const_usize_string::__Cr_ctor_T_string_ref_155_39b8d(t_4.p(), address, current_line);
                unordered_map_usize_string::insert_pair_const_usize_string_ref(&raw mut map, t_4.live());
            }
        }
        // Extract all keys.
        *ret = unordered_set_usize::new();
        let _result = rt::guard(ret);
        let mut begin_1 = unordered_map_usize_string::begin(&raw mut map);
        let end_1 = unordered_map_usize_string::end(&raw mut map);
        while !__Cr_op_eq_T_T_95895::<usize, basic_string<i8>>(begin_1, end_1) {
            {
                rt::local!(key_value, pair_const_usize_string);
                pair_const_usize_string::__Cr_ctor_T_3c9b1(key_value, begin_1.op_deref());
                let _key_value = rt::guard(key_value);
                unordered_set_usize::__Cr_insert_usize_ref_a9a43(ret, &raw const (*key_value).first);
            }
            __hash_map_iterator::<__hash_iterator_677f>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn LogCodeObjects(this: *mut Self) { V8FileLogger::LogCodeObjects(Self::v8_file_logger(this)); }

    #[inline]
    pub unsafe fn LogCompiledFunctions(this: *mut Self) {
        V8FileLogger::LogCompiledFunctions(Self::v8_file_logger(this), true);
    }

    #[inline]
    pub unsafe fn StopLoggingGetTempFile(this: *mut Self) -> *mut _IO_FILE {
        (*this).temp_file_ = V8FileLogger::TearDownAndGetLogFile(Self::v8_file_logger(this));
        rt::check!(!(*this).temp_file_.is_null(), V8_Fatal, c"temp_file_");
        rewind((*this).temp_file_);
        (*this).temp_file_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeEventHandler {
    pub base: CodeEventHandler,
    pub event_log_: vector_string,
    pub isolate_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeEventHandler_vtable {
    pub destroy: unsafe fn(*mut TestCodeEventHandler),
    pub delete: unsafe fn(*mut TestCodeEventHandler),
    pub Handle: unsafe fn(*mut TestCodeEventHandler, *mut CodeEvent),
}

impl rt::Destroy for TestCodeEventHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestCodeEventHandler) { TestCodeEventHandler::dtor(this) }
}

pub static TestCodeEventHandler_VTABLE: rt::Const<(rt::VTable<TestCodeEventHandler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestCodeEventHandler_vtable {
            destroy: TestCodeEventHandler::dtor,
            delete: |p0| unsafe {
                TestCodeEventHandler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Handle: TestCodeEventHandler::Handle,
        },
    },));

impl TestCodeEventHandler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TestCodeEventHandler_VTABLE.0.0.slots as *const rt::Table;
        vector_string::__Cr_dtor_617c0(&raw mut (*this).event_log_);
        CodeEventHandler::dtor(this as *mut CodeEventHandler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        CodeEventHandler::ctor(this as *mut CodeEventHandler, isolate);
        (*this).base.vptr = &raw const TestCodeEventHandler_VTABLE.0.0.slots as *const rt::Table;
        (*this).event_log_ = vector_string::new();
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn CountLines(this: *mut Self, prefix: *mut basic_string<i8>, suffix: *mut basic_string<i8>) -> usize {
        if vector_string::empty(&raw const (*this).event_log_) {
            return 0;
        }
        let mut match_: usize = 0;
        for line in rt::each(
            vector_string::begin(&raw mut (*this).event_log_).__i_,
            vector_string::end(&raw mut (*this).event_log_).__i_,
        ) {
            let prefix_pos = <basic_string<i8>>::find_string_ref(line, prefix, 0);
            if prefix_pos == usize::MAX {
                continue;
            }
            let suffix_pos = <basic_string<i8>>::rfind_string_ref(line, suffix, usize::MAX);
            if suffix_pos == usize::MAX {
                continue;
            }
            if suffix_pos
                != <basic_string<i8>>::__Cr_length_const_f9999(line)
                    .wrapping_sub(<basic_string<i8>>::__Cr_length_const_f9999(suffix))
            {
                continue;
            }
            if prefix_pos >= suffix_pos {
                continue;
            }
            match_ = match_.wrapping_add(1);
        }
        match_
    }

    #[inline]
    pub unsafe fn Handle(this: *mut Self, code_event: *mut CodeEvent) {
        rt::local!(log_line, basic_string<i8>);
        <basic_string<i8>>::ctor_0(log_line, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        let _log_line = rt::guard(log_line);
        <basic_string<i8>>::op_add_assign_i8_ptr(
            log_line,
            CodeEvent::GetCodeEventTypeName(CodeEvent::GetCodeType(code_event)),
        );
        <basic_string<i8>>::op_add_assign_i8_ptr(log_line, c" ".as_ptr());
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::FormatName(t_1.p(), this, code_event);
            <basic_string<i8>>::op_add_assign_string_ref(log_line, t_1.live());
        }
        vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*this).event_log_, log_line);
    }

    #[inline]
    pub unsafe fn FormatName(ret: *mut basic_string<i8>, this: *mut Self, code_event: *mut CodeEvent) {
        <basic_string<i8>>::ctor_0(ret, CodeEvent::GetComment(code_event), rt::zeroed!(allocator<i8>));
        let _name = rt::guard(ret);
        if <basic_string<i8>>::__Cr_empty_const_672c8(ret) {
            let functionName = CodeEvent::GetFunctionName(code_event);
            let buffer_size =
                String_::Utf8Length(Local::<String_>::op_arrow(&raw const functionName), (*this).isolate_)
                    .wrapping_add(1);
            rt::local!(buffer, basic_string<i8>);
            <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
                buffer,
                buffer_size,
                0,
                rt::zeroed!(allocator<i8>),
            );
            let _buffer = rt::guard(buffer);
            String_::WriteUtf8(
                Local::<String_>::op_arrow(&raw const functionName),
                (*this).isolate_,
                <basic_string<i8>>::__Cr_op_index_usize_7901d(buffer, 0),
                buffer_size,
                String__WriteFlags::kNullTerminate as i32,
                std::ptr::null_mut::<usize>(),
            );
            // Sanitize name, removing unwanted \0 resulted from WriteUtf8
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    <basic_string<i8>>::__Cr_c_str_const_e0295(buffer),
                    rt::zeroed!(allocator<i8>),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(ret, t_1.live());
            }
        }
        core::mem::forget(_name);
    }
}

// Test for issue http://crbug.com/23768 in Chromium.
// Heap can contain scripts with already disposed external sources.
// We need to verify that LogCompiledFunctions doesn't crash on them.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleExternalString {
    pub base: String__ExternalStringResource,
    pub utf_source_: UniqueArray<u16>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleExternalString_vtable {
    pub destroy: unsafe fn(*mut SimpleExternalString),
    pub delete: unsafe fn(*mut SimpleExternalString),
    pub IsCacheable: unsafe fn(*const SimpleExternalString) -> bool,
    pub Unaccount: unsafe fn(*mut SimpleExternalString, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const SimpleExternalString) -> usize,
    pub EstimateSharedMemoryUsage:
        unsafe fn(*const SimpleExternalString, *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder),
    pub Dispose: unsafe fn(*mut SimpleExternalString),
    pub Lock: unsafe fn(*const SimpleExternalString),
    pub Unlock: unsafe fn(*const SimpleExternalString),
    pub data: unsafe fn(*const SimpleExternalString) -> *const u16,
    pub length: unsafe fn(*const SimpleExternalString) -> usize,
}

impl rt::Destroy for SimpleExternalString {
    #[inline(always)]
    unsafe fn destroy(this: *mut SimpleExternalString) { SimpleExternalString::dtor(this) }
}

pub static SimpleExternalString_VTABLE: rt::Const<(rt::VTable<SimpleExternalString_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimpleExternalString_vtable {
            destroy: SimpleExternalString::dtor,
            delete: |p0| unsafe {
                SimpleExternalString::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsCacheable: |p0| unsafe {
                String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
            },
            Unaccount: |p0, p1| unsafe {
                String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
            },
            EstimateMemoryUsage: |p0| unsafe {
                String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
            },
            EstimateSharedMemoryUsage: |p0, p1| unsafe {
                String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                    p0 as *const String__ExternalStringResourceBase,
                    p1,
                )
            },
            Dispose: |p0| unsafe {
                String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
            },
            Lock: |p0| unsafe {
                String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase)
            },
            Unlock: |p0| unsafe {
                String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
            },
            data: SimpleExternalString::data,
            length: SimpleExternalString::length,
        },
    },));

impl SimpleExternalString {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, source: *const i8) {
        *(this as *mut String__ExternalStringResource) = String__ExternalStringResource::new();
        (*this).base.base.vptr = &raw const SimpleExternalString_VTABLE.0.0.slots as *const rt::Table;
        (*this).utf_source_ = <UniqueArray<u16>>::base_new_491a7();
        let len: usize = rt::strlen(source);
        {
            rt::temp!(t_1, UniqueArray<u16>);
            <UniqueArray<u16>>::base_NewForOverwrite_usize_e4919(t_1.p(), len);
            <UniqueArray<u16>>::base_op_assign_T_85_a9415(&raw mut (*this).utf_source_, t_1.live());
        }
        copy_const_i8_ptr_u16_ptr(source, source.add(len), <UniqueArray<u16>>::data(&raw const (*this).utf_source_));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const SimpleExternalString_VTABLE.0.0.slots as *const rt::Table;
        <UniqueArray<u16>>::base_dtor_4cf7b(&raw mut (*this).utf_source_);
        String__ExternalStringResource::dtor(this as *mut String__ExternalStringResource);
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { <UniqueArray<u16>>::size(&raw const (*this).utf_source_) }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { <UniqueArray<u16>>::begin(&raw const (*this).utf_source_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithIsolate_Issue23768_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithIsolate_Issue23768_Test_vtable {
    pub destroy: unsafe fn(*mut TestWithIsolate_Issue23768_Test),
    pub delete: unsafe fn(*mut TestWithIsolate_Issue23768_Test),
    pub SetUp: unsafe fn(*mut TestWithIsolate_Issue23768_Test),
    pub TearDown: unsafe fn(*mut TestWithIsolate_Issue23768_Test),
    pub TestBody: unsafe fn(*mut TestWithIsolate_Issue23768_Test),
    pub Setup: unsafe fn(*mut TestWithIsolate_Issue23768_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithIsolate_Issue23768_Test_VTABLE: rt::Const<(rt::VTable<TestWithIsolate_Issue23768_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithIsolate_Issue23768_Test_vtable {
            destroy: TestWithIsolate_Issue23768_Test::dtor,
            delete: |p0| unsafe {
                TestWithIsolate_Issue23768_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TestWithIsolate_Issue23768_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TestWithIsolate_Issue23768_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let env = Context::New(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const env));
        rt::local!(source_ext_str, SimpleExternalString);
        SimpleExternalString::ctor(source_ext_str, c"(function ext() {})();".as_ptr());
        let _source_ext_str = rt::guard(source_ext_str);
        let source = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewExternalTwoByte(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            source_ext_str as *mut String__ExternalStringResource,
        ));
        // Script needs to have a name in order to trigger InitLineEnds execution.
        let origin = String_::NewFromUtf8Literal_i8_array_ref::<17, 17>(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            c"issue-23768-test".as_ptr() as *const [i8; 17],
            new_string_type::kNormal,
        );
        let evil_script = TestWithIsolate::CompileWithOrigin(this as *mut TestWithIsolate, source, origin, false);
        rt::check!(!evil_script.base.base.IsEmpty(), V8_Fatal, c"!evil_script.IsEmpty()");
        rt::check!(
            !Script::Run(Local::<Script>::op_arrow(&raw const evil_script), env).IsEmpty(),
            V8_Fatal,
            c"!evil_script->Run(env).IsEmpty()"
        );
        let i_source = DirectHandle::<ExternalTwoByteString>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<crate::src::objects::string::String_, ExternalTwoByteString>(
                Utils::OpenDirectHandle_String__ptr(Local::<String_>::op_deref(&raw const source), false)
                    .internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            ),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        // This situation can happen if source was an external string disposed
        // by its owner.
        ExternalString::ReleaseResourceForTesting(
            i_source.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut ExternalString,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        // Must not crash.
        V8FileLogger::LogCompiledFunctions(
            crate::src::execution::isolate::Isolate::v8_file_logger(TestWithIsolate::i_isolate(
                this as *const TestWithIsolate,
            )),
            true,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TestWithIsolate_Issue23768_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TestWithIsolate_Issue23768_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TestWithIsolate_Issue23768_Test_test_info_() {
    *TestWithIsolate_Issue23768_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bf77);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TestWithIsolate".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Issue23768".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    316,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                316,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                316,
            ),
            unique_ptr_bf77::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TestWithIsolate_Issue23768_Test>>(TestFactoryImpl::<
                    TestWithIsolate_Issue23768_Test,
                >::internal_new_0f335(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithIsolate_Issue23768_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

pub unsafe fn ObjMethod1(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTest_LogCallbacks_Test {
    pub base: LogTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTest_LogCallbacks_Test_vtable {
    pub destroy: unsafe fn(*mut LogTest_LogCallbacks_Test),
    pub delete: unsafe fn(*mut LogTest_LogCallbacks_Test),
    pub SetUp: unsafe fn(*mut LogTest_LogCallbacks_Test),
    pub TearDown: unsafe fn(*mut LogTest_LogCallbacks_Test),
    pub TestBody: unsafe fn(*mut LogTest_LogCallbacks_Test),
    pub Setup: unsafe fn(*mut LogTest_LogCallbacks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogTest_LogCallbacks_Test_VTABLE: rt::Const<(rt::VTable<LogTest_LogCallbacks_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LogTest_LogCallbacks_Test_vtable {
            destroy: LogTest_LogCallbacks_Test::dtor,
            delete: |p0| unsafe {
                LogTest_LogCallbacks_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LogTest_LogCallbacks_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LogTest_LogCallbacks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogTest::ctor(this as *mut LogTest);
        *(this as *mut *const rt::Table) = &raw const LogTest_LogCallbacks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::local!(logger, ScopedLoggerInitializer);
            ScopedLoggerInitializer::ctor(logger, TestWithIsolate::isolate(this as *const TestWithIsolate));
            let _logger = rt::guard(logger);
            let obj = Local::<FunctionTemplate>::v8_New_Isolate_ptr_T_bdcdd(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                FunctionTemplate::New(
                    TestWithIsolate::isolate(this as *const TestWithIsolate),
                    None,
                    Local::<Data>::new(),
                    Local::<Signature>::new(),
                    0,
                    constructor_behavior::kAllow,
                    side_effect_type::kHasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                ),
            );
            FunctionTemplate::SetClassName(
                Local::<FunctionTemplate>::op_arrow(&raw const obj),
                TestWithIsolate::NewString(this as *mut TestWithIsolate, c"Obj".as_ptr()),
            );
            let proto = FunctionTemplate::PrototypeTemplate(Local::<FunctionTemplate>::op_arrow(&raw const obj));
            let signature = Signature::New(TestWithIsolate::isolate(this as *const TestWithIsolate), obj);
            Template::Set(
                Local::<ObjectTemplate>::op_arrow(&raw const proto) as *mut Template,
                Local::<Name>::new_T_373::<String_>(TestWithIsolate::NewString(
                    this as *mut TestWithIsolate,
                    c"method1".as_ptr(),
                )),
                Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                    TestWithIsolate::isolate(this as *const TestWithIsolate),
                    Some(ObjMethod1),
                    Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                    signature,
                    0,
                    constructor_behavior::kAllow,
                    side_effect_type::kHasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                DontDelete,
            );
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(ScopedLoggerInitializer::env(
                    logger,
                )))),
                *ScopedLoggerInitializer::env(logger),
                Local::<Value>::new_T_373::<String_>(TestWithIsolate::NewString(
                    this as *mut TestWithIsolate,
                    c"Obj".as_ptr(),
                )),
                Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
                    &mut FunctionTemplate::GetFunction(
                        Local::<FunctionTemplate>::op_arrow(&raw const obj),
                        *ScopedLoggerInitializer::env(logger),
                    ),
                )),
            ));
            TestWithIsolate::RunJS(this as *mut TestWithIsolate, c"Obj.prototype.method1.toString();".as_ptr());
            ScopedLoggerInitializer::LogCompiledFunctions(logger);
            ScopedLoggerInitializer::StopLogging(logger);
            let ObjMethod1_entry: usize = rt::fn_address(ObjMethod1 as unsafe fn(*const FunctionCallbackInfo<Value>));
            rt::local!(suffix_buffer, __Cr_array_b7f31<i8, 100>);
            SNPrintF(
                <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<100>(suffix_buffer),
                c",0x%lx,1,method1".as_ptr(),
                rt::va!(ObjMethod1_entry),
            );
            rt::check!(
                !{
                    rt::temp!(t_2, [basic_string<i8>; 2]);
                    rt::temp!(t_1, vector_string);
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_1.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                let a_3 = t_2.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(
                                    a_3,
                                    c"code-creation,Callback,-2,".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::ctor_0(
                                    a_3.add(1),
                                    __Cr_array_b7f31::<i8, 100>::data(suffix_buffer),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_2.live()
                            } as *const basic_string<i8>,
                            __size_: 2,
                        },
                    );
                    !ScopedLoggerInitializer::ContainsLine(logger, t_1.live(), 0)
                },
                V8_Fatal,
                c"logger.ContainsLine( {\"code-creation,Callback,-2,\", std::string(suffix_buffer.data())})"
            );
        }
    }
}

pub static LogTest_LogCallbacks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LogTest_LogCallbacks_Test_test_info_() {
    *LogTest_LogCallbacks_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_34c3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LogTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LogCallbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    346,
                );
                t_2.live()
            },
            GetTypeId_LogTest(),
            SuiteApiResolver::<LogTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_2623b(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                346,
            ),
            SuiteApiResolver::<LogTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                346,
            ),
            unique_ptr_34c3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LogTest_LogCallbacks_Test>>(TestFactoryImpl::<
                    LogTest_LogCallbacks_Test,
                >::internal_new_cffb5(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogTest_LogCallbacks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LogTest::dtor(this as *mut LogTest); }
}

pub unsafe fn Prop1Getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    Prop1Getter(rt::same_bytes(p0), p1)
}

pub unsafe fn Prop1Getter(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {}

pub unsafe fn Prop1Setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
    Prop1Setter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn Prop1Setter(property: Local<Name>, value: Local<Value>, info: *const PropertyCallbackInfo<Boolean>) {}

pub unsafe fn Prop2Getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    Prop2Getter(rt::same_bytes(p0), p1)
}

pub unsafe fn Prop2Getter(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTest_LogAccessorCallbacks_Test {
    pub base: LogTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTest_LogAccessorCallbacks_Test_vtable {
    pub destroy: unsafe fn(*mut LogTest_LogAccessorCallbacks_Test),
    pub delete: unsafe fn(*mut LogTest_LogAccessorCallbacks_Test),
    pub SetUp: unsafe fn(*mut LogTest_LogAccessorCallbacks_Test),
    pub TearDown: unsafe fn(*mut LogTest_LogAccessorCallbacks_Test),
    pub TestBody: unsafe fn(*mut LogTest_LogAccessorCallbacks_Test),
    pub Setup: unsafe fn(*mut LogTest_LogAccessorCallbacks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogTest_LogAccessorCallbacks_Test_VTABLE: rt::Const<
    (rt::VTable<LogTest_LogAccessorCallbacks_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogTest_LogAccessorCallbacks_Test_vtable {
        destroy: LogTest_LogAccessorCallbacks_Test::dtor,
        delete: |p0| unsafe {
            LogTest_LogAccessorCallbacks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LogTest_LogAccessorCallbacks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogTest_LogAccessorCallbacks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogTest::ctor(this as *mut LogTest);
        *(this as *mut *const rt::Table) =
            &raw const LogTest_LogAccessorCallbacks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::local!(logger, ScopedLoggerInitializer);
            ScopedLoggerInitializer::ctor(logger, TestWithIsolate::isolate(this as *const TestWithIsolate));
            let _logger = rt::guard(logger);
            let obj = Local::<FunctionTemplate>::v8_New_Isolate_ptr_T_bdcdd(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                FunctionTemplate::New(
                    TestWithIsolate::isolate(this as *const TestWithIsolate),
                    None,
                    Local::<Data>::new(),
                    Local::<Signature>::new(),
                    0,
                    constructor_behavior::kAllow,
                    side_effect_type::kHasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                ),
            );
            FunctionTemplate::SetClassName(
                Local::<FunctionTemplate>::op_arrow(&raw const obj),
                TestWithIsolate::NewString(this as *mut TestWithIsolate, c"Obj".as_ptr()),
            );
            let inst = FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const obj));
            Template::SetNativeDataProperty(
                Local::<ObjectTemplate>::op_arrow(&raw const inst) as *mut Template,
                Local::<Name>::new_T_373::<String_>(TestWithIsolate::NewString(
                    this as *mut TestWithIsolate,
                    c"prop1".as_ptr(),
                )),
                Some(Prop1Getter_plain),
                Some(Prop1Setter_plain),
                Local::<Data>::new(),
                None_,
                side_effect_type::kHasSideEffect,
                side_effect_type::kHasSideEffect,
            );
            Template::SetNativeDataProperty(
                Local::<ObjectTemplate>::op_arrow(&raw const inst) as *mut Template,
                Local::<Name>::new_T_373::<String_>(TestWithIsolate::NewString(
                    this as *mut TestWithIsolate,
                    c"prop2".as_ptr(),
                )),
                Some(Prop2Getter_plain),
                None,
                Local::<Data>::new(),
                None_,
                side_effect_type::kHasSideEffect,
                side_effect_type::kHasSideEffect,
            );
            V8FileLogger::LogAccessorCallbacks(ScopedLoggerInitializer::v8_file_logger(logger));
            ScopedLoggerInitializer::StopLogging(logger);
            let Prop1Getter_entry: usize =
                rt::fn_address(Prop1Getter_plain as unsafe fn(usize, *const PropertyCallbackInfo<Value>));
            rt::local!(prop1_getter_record, __Cr_array_b7f31<i8, 100>);
            SNPrintF(
                <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<100>(prop1_getter_record),
                c",0x%lx,1,get prop1".as_ptr(),
                rt::va!(Prop1Getter_entry),
            );
            rt::check!(
                !{
                    rt::temp!(t_2, [basic_string<i8>; 2]);
                    rt::temp!(t_1, vector_string);
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_1.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                let a_3 = t_2.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(
                                    a_3,
                                    c"code-creation,Callback,-2,".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::ctor_0(
                                    a_3.add(1),
                                    __Cr_array_b7f31::<i8, 100>::data(prop1_getter_record),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_2.live()
                            } as *const basic_string<i8>,
                            __size_: 2,
                        },
                    );
                    !ScopedLoggerInitializer::ContainsLine(logger, t_1.live(), 0)
                },
                V8_Fatal,
                c"logger.ContainsLine({\"code-creation,Callback,-2,\", std::string(prop1_getter_record.data())})"
            );
            let Prop1Setter_entry: usize =
                rt::fn_address(Prop1Setter_plain as unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>));
            rt::local!(prop1_setter_record, __Cr_array_b7f31<i8, 100>);
            SNPrintF(
                <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<100>(prop1_setter_record),
                c",0x%lx,1,set prop1".as_ptr(),
                rt::va!(Prop1Setter_entry),
            );
            rt::check!(
                !{
                    rt::temp!(t_5, [basic_string<i8>; 2]);
                    rt::temp!(t_4, vector_string);
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_4.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                let a_6 = t_5.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(
                                    a_6,
                                    c"code-creation,Callback,-2,".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::ctor_0(
                                    a_6.add(1),
                                    __Cr_array_b7f31::<i8, 100>::data(prop1_setter_record),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_5.live()
                            } as *const basic_string<i8>,
                            __size_: 2,
                        },
                    );
                    !ScopedLoggerInitializer::ContainsLine(logger, t_4.live(), 0)
                },
                V8_Fatal,
                c"logger.ContainsLine({\"code-creation,Callback,-2,\", std::string(prop1_setter_record.data())})"
            );
            let Prop2Getter_entry: usize =
                rt::fn_address(Prop2Getter_plain as unsafe fn(usize, *const PropertyCallbackInfo<Value>));
            rt::local!(prop2_getter_record, __Cr_array_b7f31<i8, 100>);
            SNPrintF(
                <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<100>(prop2_getter_record),
                c",0x%lx,1,get prop2".as_ptr(),
                rt::va!(Prop2Getter_entry),
            );
            rt::check!(
                !{
                    rt::temp!(t_8, [basic_string<i8>; 2]);
                    rt::temp!(t_7, vector_string);
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_7.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                let a_9 = t_8.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(
                                    a_9,
                                    c"code-creation,Callback,-2,".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::ctor_0(
                                    a_9.add(1),
                                    __Cr_array_b7f31::<i8, 100>::data(prop2_getter_record),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_8.live()
                            } as *const basic_string<i8>,
                            __size_: 2,
                        },
                    );
                    !ScopedLoggerInitializer::ContainsLine(logger, t_7.live(), 0)
                },
                V8_Fatal,
                c"logger.ContainsLine({\"code-creation,Callback,-2,\", std::string(prop2_getter_record.data())})"
            );
        }
    }
}

pub static LogTest_LogAccessorCallbacks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LogTest_LogAccessorCallbacks_Test_test_info_() {
    *LogTest_LogAccessorCallbacks_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2f5e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LogTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LogAccessorCallbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    392,
                );
                t_2.live()
            },
            GetTypeId_LogTest(),
            SuiteApiResolver::<LogTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_2623b(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                392,
            ),
            SuiteApiResolver::<LogTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                392,
            ),
            unique_ptr_2f5e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LogTest_LogAccessorCallbacks_Test>>(TestFactoryImpl::<
                    LogTest_LogAccessorCallbacks_Test,
                >::internal_new_58db8(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogTest_LogAccessorCallbacks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LogTest::dtor(this as *mut LogTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTest_LogVersion_Test {
    pub base: LogTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTest_LogVersion_Test_vtable {
    pub destroy: unsafe fn(*mut LogTest_LogVersion_Test),
    pub delete: unsafe fn(*mut LogTest_LogVersion_Test),
    pub SetUp: unsafe fn(*mut LogTest_LogVersion_Test),
    pub TearDown: unsafe fn(*mut LogTest_LogVersion_Test),
    pub TestBody: unsafe fn(*mut LogTest_LogVersion_Test),
    pub Setup: unsafe fn(*mut LogTest_LogVersion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogTest_LogVersion_Test_VTABLE: rt::Const<(rt::VTable<LogTest_LogVersion_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LogTest_LogVersion_Test_vtable {
            destroy: LogTest_LogVersion_Test::dtor,
            delete: |p0| unsafe {
                LogTest_LogVersion_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LogTest_LogVersion_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LogTest_LogVersion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogTest::ctor(this as *mut LogTest);
        *(this as *mut *const rt::Table) = &raw const LogTest_LogVersion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::local!(logger, ScopedLoggerInitializer);
            ScopedLoggerInitializer::ctor(logger, TestWithIsolate::isolate(this as *const TestWithIsolate));
            let _logger = rt::guard(logger);
            ScopedLoggerInitializer::StopLogging(logger);
            rt::local!(line_buffer, __Cr_array_b7f31<i8, 100>);
            SNPrintF(
                <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<100>(line_buffer),
                c"%d,%d,%d,%d,%d".as_ptr(),
                rt::va!(
                    Version::GetMajor(),
                    Version::GetMinor(),
                    Version::GetBuild(),
                    Version::GetPatch(),
                    Version::IsCandidate() as i32
                ),
            );
            rt::check!(
                !{
                    rt::temp!(t_2, [basic_string<i8>; 2]);
                    rt::temp!(t_1, vector_string);
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_1.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                let a_3 = t_2.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(a_3, c"v8-version,".as_ptr(), rt::zeroed!(allocator<i8>));
                                <basic_string<i8>>::ctor_0(
                                    a_3.add(1),
                                    __Cr_array_b7f31::<i8, 100>::data(line_buffer),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_2.live()
                            } as *const basic_string<i8>,
                            __size_: 2,
                        },
                    );
                    !ScopedLoggerInitializer::ContainsLine(logger, t_1.live(), 0)
                },
                V8_Fatal,
                c"logger.ContainsLine({\"v8-version,\", std::string(line_buffer.data())})"
            );
        }
    }
}

pub static LogTest_LogVersion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LogTest_LogVersion_Test_test_info_() {
    *LogTest_LogVersion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8624);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LogTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LogVersion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    439,
                );
                t_2.live()
            },
            GetTypeId_LogTest(),
            SuiteApiResolver::<LogTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_2623b(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                439,
            ),
            SuiteApiResolver::<LogTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                439,
            ),
            unique_ptr_8624::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LogTest_LogVersion_Test>>(TestFactoryImpl::<
                    LogTest_LogVersion_Test,
                >::internal_new_aca1f(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogTest_LogVersion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LogTest::dtor(this as *mut LogTest); }
}

/// https://crbug.com/539892
/// CodeCreateEvents with really large names should not crash.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTest_Issue539892_Test {
    pub base: LogTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTest_Issue539892_Test_vtable {
    pub destroy: unsafe fn(*mut LogTest_Issue539892_Test),
    pub delete: unsafe fn(*mut LogTest_Issue539892_Test),
    pub SetUp: unsafe fn(*mut LogTest_Issue539892_Test),
    pub TearDown: unsafe fn(*mut LogTest_Issue539892_Test),
    pub TestBody: unsafe fn(*mut LogTest_Issue539892_Test),
    pub Setup: unsafe fn(*mut LogTest_Issue539892_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogTest_Issue539892_Test_VTABLE: rt::Const<(rt::VTable<LogTest_Issue539892_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LogTest_Issue539892_Test_vtable {
            destroy: LogTest_Issue539892_Test::dtor,
            delete: |p0| unsafe {
                LogTest_Issue539892_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LogTest_Issue539892_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LogTest_Issue539892_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogTest::ctor(this as *mut LogTest);
        *(this as *mut *const rt::Table) = &raw const LogTest_Issue539892_Test_VTABLE.0.0.slots as *const rt::Table;
        // https://crbug.com/539892
        // CodeCreateEvents with really large names should not crash.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(code_event_logger, FakeCodeEventLogger);
        FakeCodeEventLogger::ctor(code_event_logger, TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let _code_event_logger = rt::guard(code_event_logger);
        {
            rt::local!(logger, ScopedLoggerInitializer);
            ScopedLoggerInitializer::ctor(logger, TestWithIsolate::isolate(this as *const TestWithIsolate));
            let _logger = rt::guard(logger);
            Logger::AddListener(ScopedLoggerInitializer::logger(logger), &raw mut (*code_event_logger).base.base);
            // Function with a really large name.
            let source_text: *const i8 = c"(function baaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac(){})();".as_ptr();
            TestWithIsolate::RunJS(this as *mut TestWithIsolate, source_text);
            // Must not crash.
            ScopedLoggerInitializer::LogCompiledFunctions(logger);
            Logger::RemoveListener(ScopedLoggerInitializer::logger(logger), &raw mut (*code_event_logger).base.base);
        }
    }
}

pub static LogTest_Issue539892_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LogTest_Issue539892_Test_test_info_() {
    *LogTest_Issue539892_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1c7d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LogTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Issue539892".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    455,
                );
                t_2.live()
            },
            GetTypeId_LogTest(),
            SuiteApiResolver::<LogTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_2623b(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                455,
            ),
            SuiteApiResolver::<LogTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                455,
            ),
            unique_ptr_1c7d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LogTest_Issue539892_Test>>(TestFactoryImpl::<
                    LogTest_Issue539892_Test,
                >::internal_new_cd78b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogTest_Issue539892_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LogTest::dtor(this as *mut LogTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogAllTest {
    pub base: LogTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogAllTest_vtable {
    pub destroy: unsafe fn(*mut LogAllTest),
    pub delete: unsafe fn(*mut LogAllTest),
    pub SetUp: unsafe fn(*mut LogAllTest),
    pub TearDown: unsafe fn(*mut LogAllTest),
    pub TestBody: unsafe fn(*mut LogAllTest),
    pub Setup: unsafe fn(*mut LogAllTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogAllTest_VTABLE: rt::Const<(rt::VTable<LogAllTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogAllTest_vtable {
        destroy: LogAllTest::dtor,
        delete: |p0| unsafe {
            LogAllTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogAllTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogTest::ctor(this as *mut LogTest);
        *(this as *mut *const rt::Table) = &raw const LogAllTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LogTest::dtor(this as *mut LogTest); }

    #[inline]
    pub unsafe fn SetUpTestSuite() {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).log_all, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).log_deopt, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).turbo_inlining, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).log_timer_events, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        LogTest::SetUpTestSuite();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogAllTest_LogAll_Test {
    pub base: LogAllTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogAllTest_LogAll_Test_vtable {
    pub destroy: unsafe fn(*mut LogAllTest_LogAll_Test),
    pub delete: unsafe fn(*mut LogAllTest_LogAll_Test),
    pub SetUp: unsafe fn(*mut LogAllTest_LogAll_Test),
    pub TearDown: unsafe fn(*mut LogAllTest_LogAll_Test),
    pub TestBody: unsafe fn(*mut LogAllTest_LogAll_Test),
    pub Setup: unsafe fn(*mut LogAllTest_LogAll_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogAllTest_LogAll_Test_VTABLE: rt::Const<(rt::VTable<LogAllTest_LogAll_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LogAllTest_LogAll_Test_vtable {
            destroy: LogAllTest_LogAll_Test::dtor,
            delete: |p0| unsafe {
                LogAllTest_LogAll_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LogAllTest_LogAll_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LogAllTest_LogAll_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogAllTest::ctor(this as *mut LogAllTest);
        *(this as *mut *const rt::Table) = &raw const LogAllTest_LogAll_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::local!(logger, ScopedLoggerInitializer);
            ScopedLoggerInitializer::ctor(logger, TestWithIsolate::isolate(this as *const TestWithIsolate));
            let _logger = rt::guard(logger);
            let source_text: *const i8 = c"\n        function testAddFn(a,b) {\n          return a + b\n        };\n        let result;\n\n        // Warm up the ICs.\n        %PrepareFunctionForOptimization(testAddFn);\n        for (let i = 0; i < 100000; i++) {\n          result = testAddFn(i, i);\n        };\n\n        // Enforce optimization.\n        %OptimizeFunctionOnNextCall(testAddFn);\n        result = testAddFn(1, 1);\n\n        // Cause deopt.\n        testAddFn('1', 1)\n        for (let i = 0; i < 100000; i++) {\n          result = testAddFn('1', i);\n        }\n      ".as_ptr();
            TestWithIsolate::RunJS(this as *mut TestWithIsolate, source_text);
            ScopedLoggerInitializer::StopLogging(logger);
            // We should find at least one code-creation even for testAddFn();
            rt::check!(
                !{
                    rt::temp!(t_2, [basic_string<i8>; 2]);
                    rt::temp!(t_1, vector_string);
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_1.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                let a_3 = t_2.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(
                                    a_3,
                                    c"timer-event-start".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::ctor_0(
                                    a_3.add(1),
                                    c"V8.CompileCode".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_2.live()
                            } as *const basic_string<i8>,
                            __size_: 2,
                        },
                    );
                    !ScopedLoggerInitializer::ContainsLine(logger, t_1.live(), 0)
                },
                V8_Fatal,
                c"logger.ContainsLine({\"timer-event-start\", \"V8.CompileCode\"})"
            );
            rt::check!(
                !{
                    rt::temp!(t_5, [basic_string<i8>; 2]);
                    rt::temp!(t_4, vector_string);
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_4.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                let a_6 = t_5.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(
                                    a_6,
                                    c"timer-event-end".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::ctor_0(
                                    a_6.add(1),
                                    c"V8.CompileCode".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_5.live()
                            } as *const basic_string<i8>,
                            __size_: 2,
                        },
                    );
                    !ScopedLoggerInitializer::ContainsLine(logger, t_4.live(), 0)
                },
                V8_Fatal,
                c"logger.ContainsLine({\"timer-event-end\", \"V8.CompileCode\"})"
            );
            rt::check!(
                !{
                    rt::temp!(t_8, [basic_string<i8>; 2]);
                    rt::temp!(t_7, vector_string);
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_7.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                let a_9 = t_8.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(
                                    a_9,
                                    c"code-creation,Script".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::ctor_0(a_9.add(1), c":1:1".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_8.live()
                            } as *const basic_string<i8>,
                            __size_: 2,
                        },
                    );
                    !ScopedLoggerInitializer::ContainsLine(logger, t_7.live(), 0)
                },
                V8_Fatal,
                c"logger.ContainsLine({\"code-creation,Script\", \":1:1\"})"
            );
            rt::check!(
                !{
                    rt::temp!(t_11, [basic_string<i8>; 2]);
                    rt::temp!(t_10, vector_string);
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_10.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                let a_12 = t_11.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(
                                    a_12,
                                    c"code-creation,JS,".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::ctor_0(
                                    a_12.add(1),
                                    c"testAddFn".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_11.live()
                            } as *const basic_string<i8>,
                            __size_: 2,
                        },
                    );
                    !ScopedLoggerInitializer::ContainsLine(logger, t_10.live(), 0)
                },
                V8_Fatal,
                c"logger.ContainsLine({\"code-creation,JS,\", \"testAddFn\"})"
            );
            if (*v8_flags.p()).turbofan.to_bool() {
                rt::check!(
                    !{
                        rt::temp!(t_14, [basic_string<i8>; 2]);
                        rt::temp!(t_13, vector_string);
                        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                            t_13.p(),
                            initializer_list::<basic_string<i8>> {
                                __begin_: {
                                    let a_15 = t_14.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::ctor_0(
                                        a_15,
                                        c"code-deopt,".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    <basic_string<i8>>::ctor_0(
                                        a_15.add(1),
                                        c"not a Smi".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_14.live()
                                } as *const basic_string<i8>,
                                __size_: 2,
                            },
                        );
                        !ScopedLoggerInitializer::ContainsLine(logger, t_13.live(), 0)
                    },
                    V8_Fatal,
                    c"logger.ContainsLine({\"code-deopt,\", \"not a Smi\"})"
                );
                rt::check!(
                    !{
                        rt::temp!(t_17, [basic_string<i8>; 2]);
                        rt::temp!(t_16, vector_string);
                        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                            t_16.p(),
                            initializer_list::<basic_string<i8>> {
                                __begin_: {
                                    let a_18 = t_17.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::ctor_0(
                                        a_18,
                                        c"timer-event-start".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    <basic_string<i8>>::ctor_0(
                                        a_18.add(1),
                                        c"V8.DeoptimizeCode".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_17.live()
                                } as *const basic_string<i8>,
                                __size_: 2,
                            },
                        );
                        !ScopedLoggerInitializer::ContainsLine(logger, t_16.live(), 0)
                    },
                    V8_Fatal,
                    c"logger.ContainsLine({\"timer-event-start\", \"V8.DeoptimizeCode\"})"
                );
                rt::check!(
                    !{
                        rt::temp!(t_20, [basic_string<i8>; 2]);
                        rt::temp!(t_19, vector_string);
                        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                            t_19.p(),
                            initializer_list::<basic_string<i8>> {
                                __begin_: {
                                    let a_21 = t_20.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::ctor_0(
                                        a_21,
                                        c"timer-event-end".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    <basic_string<i8>>::ctor_0(
                                        a_21.add(1),
                                        c"V8.DeoptimizeCode".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_20.live()
                                } as *const basic_string<i8>,
                                __size_: 2,
                            },
                        );
                        !ScopedLoggerInitializer::ContainsLine(logger, t_19.live(), 0)
                    },
                    V8_Fatal,
                    c"logger.ContainsLine({\"timer-event-end\", \"V8.DeoptimizeCode\"})"
                );
            }
        }
    }
}

pub static LogAllTest_LogAll_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LogAllTest_LogAll_Test_test_info_() {
    *LogAllTest_LogAll_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_510c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LogAllTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LogAll".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    504,
                );
                t_2.live()
            },
            GetTypeId_LogAllTest(),
            SuiteApiResolver::<LogAllTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_004c2(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                504,
            ),
            SuiteApiResolver::<LogAllTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                504,
            ),
            unique_ptr_510c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LogAllTest_LogAll_Test>>(TestFactoryImpl::<
                    LogAllTest_LogAll_Test,
                >::internal_new_d823a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogAllTest_LogAll_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LogAllTest::dtor(this as *mut LogAllTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogInterpretedFramesNativeStackTest {
    pub base: LogTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogInterpretedFramesNativeStackTest_vtable {
    pub destroy: unsafe fn(*mut LogInterpretedFramesNativeStackTest),
    pub delete: unsafe fn(*mut LogInterpretedFramesNativeStackTest),
    pub SetUp: unsafe fn(*mut LogInterpretedFramesNativeStackTest),
    pub TearDown: unsafe fn(*mut LogInterpretedFramesNativeStackTest),
    pub TestBody: unsafe fn(*mut LogInterpretedFramesNativeStackTest),
    pub Setup: unsafe fn(*mut LogInterpretedFramesNativeStackTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogInterpretedFramesNativeStackTest_VTABLE: rt::Const<(
    rt::VTable<LogInterpretedFramesNativeStackTest_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogInterpretedFramesNativeStackTest_vtable {
        destroy: LogInterpretedFramesNativeStackTest::dtor,
        delete: |p0| unsafe {
            LogInterpretedFramesNativeStackTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogInterpretedFramesNativeStackTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogTest::ctor(this as *mut LogTest);
        *(this as *mut *const rt::Table) =
            &raw const LogInterpretedFramesNativeStackTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LogTest::dtor(this as *mut LogTest); }

    #[inline]
    pub unsafe fn SetUpTestSuite() {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).interpreted_frames_native_stack, true);
        LogTest::SetUpTestSuite();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test {
    pub base: LogInterpretedFramesNativeStackTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test_vtable {
    pub destroy: unsafe fn(*mut LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test),
    pub delete: unsafe fn(*mut LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test),
    pub SetUp: unsafe fn(*mut LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test),
    pub TearDown: unsafe fn(*mut LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test),
    pub TestBody: unsafe fn(*mut LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test),
    pub Setup: unsafe fn(
        *mut LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test_VTABLE: rt::Const<(
    rt::VTable<LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test_vtable {
        destroy: LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test::dtor,
        delete: |p0| unsafe {
            LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogInterpretedFramesNativeStackTest::ctor(this as *mut LogInterpretedFramesNativeStackTest);
        *(this as *mut *const rt::Table) =
            &raw const LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::local!(logger, ScopedLoggerInitializer);
            ScopedLoggerInitializer::ctor(logger, TestWithIsolate::isolate(this as *const TestWithIsolate));
            let _logger = rt::guard(logger);
            let source_text: *const i8 = c"function testLogInterpretedFramesNativeStack(a,b) { return a + b };testLogInterpretedFramesNativeStack('1', 1);".as_ptr();
            TestWithIsolate::RunJS(this as *mut TestWithIsolate, source_text);
            ScopedLoggerInitializer::StopLogging(logger);
            rt::check!(!{
                rt::temp!(t_4, [basic_string<i8>; 2]);
                rt::temp!(t_6, [basic_string<i8>; 2]);
                rt::temp!(t_2, [vector_string; 2]);
                rt::temp!(t_1, vector_vector_string);
                vector_vector_string::ctor_initializer_list_vector_string(t_1.p(), initializer_list::<vector_string> { __begin_: {
                    let a_3 = t_2.p() as *mut vector_string;
                    let a_5 = t_4.p() as *mut basic_string<i8>;
                    <basic_string<i8>>::ctor_0(a_5, c"JS".as_ptr(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::ctor_0(a_5.add(1), c"testLogInterpretedFramesNativeStack".as_ptr(), rt::zeroed!(allocator<i8>));
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(a_3, initializer_list::<basic_string<i8>> { __begin_: t_4.live() as *const basic_string<i8>, __size_: 2 });
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(a_3.add(1), initializer_list::<basic_string<i8>> { __begin_: {
                        let a_7 = t_6.p() as *mut basic_string<i8>;
                        <basic_string<i8>>::ctor_0(a_7, c"JS".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::ctor_0(a_7.add(1), c"testLogInterpretedFramesNativeStack".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    } as *const basic_string<i8>, __size_: 2 });
                    t_2.live()
                } as *const vector_string, __size_: 2 });
                !ScopedLoggerInitializer::ContainsLinesInOrder(logger, t_1.live(), 0)
            }, V8_Fatal, c"logger.ContainsLinesInOrder( {{\"JS\", \"testLogInterpretedFramesNativeStack\"}, {\"JS\", \"testLogInterpretedFramesNativeStack\"}})");
        }
    }
}

pub static LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test_test_info_() {
    *LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1685);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"LogInterpretedFramesNativeStackTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LogInterpretedFramesNativeStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            GetTypeId_eaf3(),
            SuiteApiResolver::<LogInterpretedFramesNativeStackTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_8787b(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<LogInterpretedFramesNativeStackTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                556,
            ),
            unique_ptr_1685::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test>,
                >(TestFactoryImpl::<
                    LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test,
                >::internal_new_6abcf01127b73d2f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogInterpretedFramesNativeStackTest_LogInterpretedFramesNativeStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LogInterpretedFramesNativeStackTest::dtor(this as *mut LogInterpretedFramesNativeStackTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogInterpretedFramesNativeStackWithSerializationTest {
    pub base: WithDefaultPlatformMixin<Test>,
    pub array_buffer_allocator_: unique_ptr_Allocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogInterpretedFramesNativeStackWithSerializationTest_vtable {
    pub destroy: unsafe fn(*mut LogInterpretedFramesNativeStackWithSerializationTest),
    pub delete: unsafe fn(*mut LogInterpretedFramesNativeStackWithSerializationTest),
    pub SetUp: unsafe fn(*mut LogInterpretedFramesNativeStackWithSerializationTest),
    pub TearDown: unsafe fn(*mut LogInterpretedFramesNativeStackWithSerializationTest),
    pub TestBody: unsafe fn(*mut LogInterpretedFramesNativeStackWithSerializationTest),
    pub Setup:
        unsafe fn(*mut LogInterpretedFramesNativeStackWithSerializationTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogInterpretedFramesNativeStackWithSerializationTest_VTABLE: rt::Const<(
    rt::VTable<LogInterpretedFramesNativeStackWithSerializationTest_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogInterpretedFramesNativeStackWithSerializationTest_vtable {
        destroy: LogInterpretedFramesNativeStackWithSerializationTest::dtor,
        delete: |p0| unsafe {
            LogInterpretedFramesNativeStackWithSerializationTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogInterpretedFramesNativeStackWithSerializationTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const LogInterpretedFramesNativeStackWithSerializationTest_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_Allocator::__Cr_dtor_9c596(&raw mut (*this).array_buffer_allocator_);
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const LogInterpretedFramesNativeStackWithSerializationTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).array_buffer_allocator_ = unique_ptr_Allocator::new_165(ArrayBuffer_Allocator::NewDefaultAllocator());
    }

    #[inline]
    pub unsafe fn SetUpTestSuite() {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).log, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).prof, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).log_code, true);
        FlagValue::<*const i8>::Set_i8_ptr(&raw mut (*v8_flags.p()).logfile, *LogFile_kLogToTemporaryFile.p());
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).logfile_per_isolate, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).interpreted_frames_native_stack, true);
    }

    #[inline]
    pub unsafe fn NewString(this: *mut Self, source: *const i8) -> Local<String_> {
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            Isolate::GetCurrent(),
            source,
            new_string_type::kNormal,
            -1,
        ))
    }

    #[inline]
    pub unsafe fn array_buffer_allocator(this: *mut Self) -> *mut ArrayBuffer_Allocator {
        (*this).array_buffer_allocator_.get()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test {
    pub base: LogInterpretedFramesNativeStackWithSerializationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test_vtable
{
    pub destroy: unsafe fn(
        *mut LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test,
    ),
    pub delete: unsafe fn(
        *mut LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test,
    ),
    pub SetUp: unsafe fn(
        *mut LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test,
    ),
    pub TearDown: unsafe fn(
        *mut LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test,
    ),
    pub TestBody: unsafe fn(
        *mut LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test,
    ),
    pub Setup: unsafe fn(
        *mut LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test_VTABLE: rt::Const<(rt::VTable<LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test_vtable { destroy: LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test::dtor, delete: |p0| unsafe {
        LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test::dtor(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) }, TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) }, TestBody: LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test::TestBody, Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) } } },
));

impl LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogInterpretedFramesNativeStackWithSerializationTest::ctor(
            this as *mut LogInterpretedFramesNativeStackWithSerializationTest,
        );
        *(this as *mut *const rt::Table) = &raw const LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator =
            LogInterpretedFramesNativeStackWithSerializationTest::array_buffer_allocator(
                this as *mut LogInterpretedFramesNativeStackWithSerializationTest,
            );
        let mut cache: *mut ScriptCompiler_CachedData = std::ptr::null_mut::<ScriptCompiler_CachedData>();
        let mut has_cache = !cache.is_null();
        // NOTE(mmarchini): Runs the test two times. The first time it will compile
        // our script and will create a code cache for it. The second time we'll
        // deserialize the cache and check if our function was logged correctly.
        // We disallow compilation on the second run to ensure we're loading from
        // cache.
        loop {
            let isolate = Isolate::New(create_params);
            {
                rt::local!(logger, ScopedLoggerInitializer);
                ScopedLoggerInitializer::ctor(logger, isolate);
                let _logger = rt::guard(logger);
                has_cache = !cache.is_null();
                let options: ScriptCompiler_CompileOptions =
                    if has_cache { ScriptCompiler::kConsumeCodeCache } else { ScriptCompiler::kEagerCompile };
                let _scope = rt::scoped(HandleScope::new(isolate));
                let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
                let context = Context::New(
                    isolate,
                    std::ptr::null_mut::<ExtensionConfiguration>(),
                    MaybeLocal::<ObjectTemplate>::new(),
                    MaybeLocal::<Value>::new(),
                    DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    std::ptr::null_mut::<MicrotaskQueue>(),
                    DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                );
                let source = LogInterpretedFramesNativeStackWithSerializationTest::NewString(
                    this as *mut LogInterpretedFramesNativeStackWithSerializationTest,
                    c"function eyecatcher() { return a * a; } return eyecatcher();".as_ptr(),
                );
                let mut arg_str = LogInterpretedFramesNativeStackWithSerializationTest::NewString(
                    this as *mut LogInterpretedFramesNativeStackWithSerializationTest,
                    c"a".as_ptr(),
                );
                rt::local!(origin, ScriptOrigin);
                ScriptOrigin::ctor(
                    origin,
                    Local::<Value>::new_T_373::<String_>(
                        LogInterpretedFramesNativeStackWithSerializationTest::NewString(
                            this as *mut LogInterpretedFramesNativeStackWithSerializationTest,
                            c"filename".as_ptr(),
                        ),
                    ),
                    0,
                    0,
                    false,
                    -1,
                    Local::<Value>::new(),
                    false,
                    false,
                    false,
                    Local::<Data>::new(),
                );
                let no_compile_expected: *mut DisallowCompilation = if has_cache {
                    let p_1 = rt::operator_new(size_of::<DisallowCompilation>()) as *mut DisallowCompilation;
                    DisallowCompilation::ctor_Isolate_ptr(p_1, isolate as *mut crate::src::execution::isolate::Isolate);
                    p_1
                } else {
                    std::ptr::null_mut::<DisallowCompilation>()
                };
                let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                    source,
                    origin,
                    cache,
                    std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
                );
                let _script_source = rt::guard(&raw mut script_source);
                let fun = MaybeLocal::<Function>::ToLocalChecked(&mut ScriptCompiler::CompileFunction(
                    context,
                    &raw mut script_source,
                    1,
                    &raw mut arg_str,
                    0,
                    std::ptr::null_mut::<Local<Object>>(),
                    options,
                    ScriptCompiler::kNoCacheNoReason,
                ));
                if has_cache {
                    ScopedLoggerInitializer::StopLogging(logger);
                    ScopedLoggerInitializer::PrintLog(logger);
                    // Function is logged twice: once as interpreted, and once as the
                    // interpreter entry trampoline builtin.
                    rt::check!(
                        !{
                            rt::temp!(t_5, [basic_string<i8>; 2]);
                            rt::temp!(t_7, [basic_string<i8>; 2]);
                            rt::temp!(t_3, [vector_string; 2]);
                            rt::temp!(t_2, vector_vector_string);
                            vector_vector_string::ctor_initializer_list_vector_string(
                                t_2.p(),
                                initializer_list::<vector_string> {
                                    __begin_: {
                                        let a_4 = t_3.p() as *mut vector_string;
                                        let a_6 = t_5.p() as *mut basic_string<i8>;
                                        <basic_string<i8>>::ctor_0(a_6, c"JS".as_ptr(), rt::zeroed!(allocator<i8>));
                                        <basic_string<i8>>::ctor_0(
                                            a_6.add(1),
                                            c"eyecatcher".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                                            a_4,
                                            initializer_list::<basic_string<i8>> {
                                                __begin_: t_5.live() as *const basic_string<i8>,
                                                __size_: 2,
                                            },
                                        );
                                        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                                            a_4.add(1),
                                            initializer_list::<basic_string<i8>> {
                                                __begin_: {
                                                    let a_8 = t_7.p() as *mut basic_string<i8>;
                                                    <basic_string<i8>>::ctor_0(
                                                        a_8,
                                                        c"JS".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    <basic_string<i8>>::ctor_0(
                                                        a_8.add(1),
                                                        c"eyecatcher".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_7.live()
                                                }
                                                    as *const basic_string<i8>,
                                                __size_: 2,
                                            },
                                        );
                                        t_3.live()
                                    } as *const vector_string,
                                    __size_: 2,
                                },
                            );
                            !ScopedLoggerInitializer::ContainsLinesInOrder(logger, t_2.live(), 0)
                        },
                        V8_Fatal,
                        c"logger.ContainsLinesInOrder( {{\"JS\", \"eyecatcher\"}, {\"JS\", \"eyecatcher\"}})"
                    );
                }
                let mut arg = Local::<Value>::new_T_373::<Number>(Number::New_i32(isolate, 3));
                let result = MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
                    Local::<Function>::op_arrow(&raw const fun),
                    context,
                    Local::<Value>::new_T_373::<Primitive>(Undefined(isolate)),
                    1,
                    &raw mut arg,
                ));
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    9,
                    Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                        Local::<Value>::op_arrow(&raw const result),
                        context,
                    )),
                );
                rt::check!(_cmp, V8_Fatal, c"9 == result->Int32Value(context).FromJust()");
                cache = ScriptCompiler::CreateCodeCacheForFunction(fun);
                if !no_compile_expected.is_null() {
                    if !no_compile_expected.is_null() {
                        DisallowCompilation::dtor(no_compile_expected);
                        rt::operator_delete(no_compile_expected as *mut rt::c_void);
                    }
                }
            }
            Isolate::Dispose(isolate);
            if has_cache {
                break;
            }
        }
        if !cache.is_null() {
            ScriptCompiler_CachedData::dtor(cache);
            rt::operator_delete(cache as *mut rt::c_void);
        }
    }
}

pub static LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test_test_info_()
 {
    *LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8a45);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LogInterpretedFramesNativeStackWithSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"LogInterpretedFramesNativeStackWithSerialization".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/logging/log-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 603);
            t_2.live()
        }, GetTypeId_d1aa(), SuiteApiResolver::<LogInterpretedFramesNativeStackWithSerializationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_9abe2(c"../../test/unittests/logging/log-unittest.cc".as_ptr(), 603), SuiteApiResolver::<LogInterpretedFramesNativeStackWithSerializationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/logging/log-unittest.cc".as_ptr(), 603), unique_ptr_8a45::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test>>(TestFactoryImpl::<LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test>::internal_new_2733c());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl LogInterpretedFramesNativeStackWithSerializationTest_LogInterpretedFramesNativeStackWithSerialization_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LogInterpretedFramesNativeStackWithSerializationTest::dtor(
            this as *mut LogInterpretedFramesNativeStackWithSerializationTest,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalLogEventListenerTest {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalLogEventListenerTest_vtable {
    pub destroy: unsafe fn(*mut LogExternalLogEventListenerTest),
    pub delete: unsafe fn(*mut LogExternalLogEventListenerTest),
    pub SetUp: unsafe fn(*mut LogExternalLogEventListenerTest),
    pub TearDown: unsafe fn(*mut LogExternalLogEventListenerTest),
    pub TestBody: unsafe fn(*mut LogExternalLogEventListenerTest),
    pub Setup: unsafe fn(*mut LogExternalLogEventListenerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogExternalLogEventListenerTest_VTABLE: rt::Const<(rt::VTable<LogExternalLogEventListenerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LogExternalLogEventListenerTest_vtable {
            destroy: LogExternalLogEventListenerTest::dtor,
            delete: |p0| unsafe {
                LogExternalLogEventListenerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LogExternalLogEventListenerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LogExternalLogEventListenerTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }

    #[inline]
    pub unsafe fn SetUpTestSuite() {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).log, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).prof, false);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalLogEventListenerTest_ExternalLogEventListener_Test {
    pub base: LogExternalLogEventListenerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalLogEventListenerTest_ExternalLogEventListener_Test_vtable {
    pub destroy: unsafe fn(*mut LogExternalLogEventListenerTest_ExternalLogEventListener_Test),
    pub delete: unsafe fn(*mut LogExternalLogEventListenerTest_ExternalLogEventListener_Test),
    pub SetUp: unsafe fn(*mut LogExternalLogEventListenerTest_ExternalLogEventListener_Test),
    pub TearDown: unsafe fn(*mut LogExternalLogEventListenerTest_ExternalLogEventListener_Test),
    pub TestBody: unsafe fn(*mut LogExternalLogEventListenerTest_ExternalLogEventListener_Test),
    pub Setup: unsafe fn(
        *mut LogExternalLogEventListenerTest_ExternalLogEventListener_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogExternalLogEventListenerTest_ExternalLogEventListener_Test_VTABLE: rt::Const<(
    rt::VTable<LogExternalLogEventListenerTest_ExternalLogEventListener_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogExternalLogEventListenerTest_ExternalLogEventListener_Test_vtable {
        destroy: LogExternalLogEventListenerTest_ExternalLogEventListener_Test::dtor,
        delete: |p0| unsafe {
            LogExternalLogEventListenerTest_ExternalLogEventListener_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LogExternalLogEventListenerTest_ExternalLogEventListener_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogExternalLogEventListenerTest_ExternalLogEventListener_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogExternalLogEventListenerTest::ctor(this as *mut LogExternalLogEventListenerTest);
        *(this as *mut *const rt::Table) =
            &raw const LogExternalLogEventListenerTest_ExternalLogEventListener_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            let _isolate_scope =
                rt::scoped(Isolate_Scope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            let context = Context::New(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context);
            let _context_scope = rt::guard(context_scope);
            rt::local!(code_event_handler, TestCodeEventHandler);
            TestCodeEventHandler::ctor(code_event_handler, TestWithIsolate::isolate(this as *const TestWithIsolate));
            let _code_event_handler = rt::guard(code_event_handler);
            let source_text_before_start: *const i8 = c"function testLogEventListenerBeforeStart(a,b) { return a + b };testLogEventListenerBeforeStart('1', 1);".as_ptr();
            TestWithIsolate::RunJS(this as *mut TestWithIsolate, source_text_before_start);
            let _cmp: bool = {
                rt::temp!(t_1, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), c"Function".as_ptr(), rt::zeroed!(allocator<i8>));
                CmpEQImpl_usize_i32(
                    TestCodeEventHandler::CountLines(code_event_handler, t_1.live(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            c"testLogEventListenerBeforeStart".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    }),
                    0,
                )
            };
            rt::check!(
                _cmp,
                V8_Fatal,
                c"code_event_handler.CountLines(\"Function\", \"testLogEventListenerBeforeStart\") == 0"
            );
            // We no longer log LazyCompile.
            let _cmp: bool = {
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_3.p(), c"LazyCompile".as_ptr(), rt::zeroed!(allocator<i8>));
                CmpEQImpl_usize_i32(
                    TestCodeEventHandler::CountLines(code_event_handler, t_3.live(), {
                        <basic_string<i8>>::ctor_0(
                            t_4.p(),
                            c"testLogEventListenerBeforeStart".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_4.live()
                    }),
                    0,
                )
            };
            rt::check!(
                _cmp,
                V8_Fatal,
                c"code_event_handler.CountLines(\"LazyCompile\", \"testLogEventListenerBeforeStart\") == 0"
            );
            CodeEventHandler::Enable(code_event_handler as *mut CodeEventHandler);
            let _cmp: bool = {
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_5.p(), c"Function".as_ptr(), rt::zeroed!(allocator<i8>));
                CmpGEImpl_usize_i32(
                    TestCodeEventHandler::CountLines(code_event_handler, t_5.live(), {
                        <basic_string<i8>>::ctor_0(
                            t_6.p(),
                            c"testLogEventListenerBeforeStart".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_6.live()
                    }),
                    1,
                )
            };
            rt::check!(
                _cmp,
                V8_Fatal,
                c"code_event_handler.CountLines(\"Function\", \"testLogEventListenerBeforeStart\") >= 1"
            );
            let source_text_after_start: *const i8 = c"function testLogEventListenerAfterStart(a,b) { return a + b };testLogEventListenerAfterStart('1', 1);".as_ptr();
            TestWithIsolate::RunJS(this as *mut TestWithIsolate, source_text_after_start);
            let _cmp: bool = {
                rt::temp!(t_7, basic_string<i8>);
                rt::temp!(t_8, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_7.p(), c"Function".as_ptr(), rt::zeroed!(allocator<i8>));
                CmpGEImpl_usize_i32(
                    TestCodeEventHandler::CountLines(code_event_handler, t_7.live(), {
                        <basic_string<i8>>::ctor_0(
                            t_8.p(),
                            c"testLogEventListenerAfterStart".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_8.live()
                    }),
                    1,
                )
            };
            rt::check!(
                _cmp,
                V8_Fatal,
                c"code_event_handler.CountLines(\"Function\", \"testLogEventListenerAfterStart\") >= 1"
            );
            // We no longer log LazyCompile.
            let _cmp: bool = {
                rt::temp!(t_9, basic_string<i8>);
                rt::temp!(t_10, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_9.p(), c"LazyCompile".as_ptr(), rt::zeroed!(allocator<i8>));
                CmpGEImpl_usize_i32(
                    TestCodeEventHandler::CountLines(code_event_handler, t_9.live(), {
                        <basic_string<i8>>::ctor_0(
                            t_10.p(),
                            c"testLogEventListenerAfterStart".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_10.live()
                    }),
                    0,
                )
            };
            rt::check!(
                _cmp,
                V8_Fatal,
                c"code_event_handler.CountLines(\"LazyCompile\", \"testLogEventListenerAfterStart\") >= 0"
            );
        }
    }
}

pub static LogExternalLogEventListenerTest_ExternalLogEventListener_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LogExternalLogEventListenerTest_ExternalLogEventListener_Test_test_info_() {
    *LogExternalLogEventListenerTest_ExternalLogEventListener_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_76fc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LogExternalLogEventListenerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ExternalLogEventListener".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    675,
                );
                t_2.live()
            },
            GetTypeId_LogExternalLogEventListenerTest(),
            SuiteApiResolver::<LogExternalLogEventListenerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_b1ff3(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                675,
            ),
            SuiteApiResolver::<LogExternalLogEventListenerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                675,
            ),
            unique_ptr_76fc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LogExternalLogEventListenerTest_ExternalLogEventListener_Test>,
                >(TestFactoryImpl::<
                    LogExternalLogEventListenerTest_ExternalLogEventListener_Test,
                >::internal_new_3c5cf());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogExternalLogEventListenerTest_ExternalLogEventListener_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LogExternalLogEventListenerTest::dtor(this as *mut LogExternalLogEventListenerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalLogEventListenerInnerFunctionTest {
    pub base: WithDefaultPlatformMixin<Test>,
    pub array_buffer_allocator_: unique_ptr_Allocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalLogEventListenerInnerFunctionTest_vtable {
    pub destroy: unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTest),
    pub delete: unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTest),
    pub SetUp: unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTest),
    pub TearDown: unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTest),
    pub TestBody: unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTest),
    pub Setup: unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogExternalLogEventListenerInnerFunctionTest_VTABLE: rt::Const<(
    rt::VTable<LogExternalLogEventListenerInnerFunctionTest_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogExternalLogEventListenerInnerFunctionTest_vtable {
        destroy: LogExternalLogEventListenerInnerFunctionTest::dtor,
        delete: |p0| unsafe {
            LogExternalLogEventListenerInnerFunctionTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogExternalLogEventListenerInnerFunctionTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const LogExternalLogEventListenerInnerFunctionTest_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_Allocator::__Cr_dtor_9c596(&raw mut (*this).array_buffer_allocator_);
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const LogExternalLogEventListenerInnerFunctionTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).array_buffer_allocator_ = unique_ptr_Allocator::new_165(ArrayBuffer_Allocator::NewDefaultAllocator());
    }

    #[inline]
    pub unsafe fn SetUpTestSuite() {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).log, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).prof, false);
    }

    #[inline]
    pub unsafe fn array_buffer_allocator(this: *mut Self) -> *mut ArrayBuffer_Allocator {
        (*this).array_buffer_allocator_.get()
    }

    #[inline]
    pub unsafe fn NewString(this: *mut Self, source: *const i8) -> Local<String_> {
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            Isolate::GetCurrent(),
            source,
            new_string_type::kNormal,
            -1,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test {
    pub base: LogExternalLogEventListenerInnerFunctionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test_vtable {
    pub destroy:
        unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test),
    pub delete:
        unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test),
    pub SetUp: unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test),
    pub TearDown:
        unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test),
    pub TestBody:
        unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test),
    pub Setup: unsafe fn(
        *mut LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test_VTABLE: rt::Const<
    (rt::VTable<LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test_vtable {
        destroy: LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test::dtor,
        delete: |p0| unsafe {
            LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogExternalLogEventListenerInnerFunctionTest::ctor(this as *mut LogExternalLogEventListenerInnerFunctionTest);
        *(this as *mut *const rt::Table) =
            &raw const LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = LogExternalLogEventListenerInnerFunctionTest::array_buffer_allocator(
            this as *mut LogExternalLogEventListenerInnerFunctionTest,
        );
        let isolate1 = Isolate::New(create_params);
        let cache: *mut ScriptCompiler_CachedData = {
            // Test that we emit the correct code events from eagerly compiling.
            let _scope = rt::scoped(HandleScope::new(isolate1));
            let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate1));
            let context = Context::New(
                isolate1,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context);
            let _context_scope = rt::guard(context_scope);
            rt::local!(code_event_handler, TestCodeEventHandler);
            TestCodeEventHandler::ctor(code_event_handler, isolate1);
            let _code_event_handler = rt::guard(code_event_handler);
            CodeEventHandler::Enable(code_event_handler as *mut CodeEventHandler);
            let source_string = LogExternalLogEventListenerInnerFunctionTest::NewString(this as *mut LogExternalLogEventListenerInnerFunctionTest, *LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test_TestBody_source_cstring.p());
            rt::local!(origin, ScriptOrigin);
            ScriptOrigin::ctor(
                origin,
                Local::<Value>::new_T_373::<String_>(LogExternalLogEventListenerInnerFunctionTest::NewString(
                    this as *mut LogExternalLogEventListenerInnerFunctionTest,
                    c"test".as_ptr(),
                )),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new(),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_string,
                origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let script = MaybeLocal::<UnboundScript>::ToLocalChecked(&mut ScriptCompiler::CompileUnboundScript(
                isolate1,
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let _cmp: bool = {
                rt::temp!(t_1, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), c"Function".as_ptr(), rt::zeroed!(allocator<i8>));
                CmpEQImpl_usize_i32(
                    TestCodeEventHandler::CountLines(code_event_handler, t_1.live(), {
                        <basic_string<i8>>::ctor_0(t_2.p(), c"f1".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    }),
                    1i32.wrapping_add(if (*v8_flags.p()).stress_background_compile.to_bool() { 1 } else { 0 })
                        .wrapping_add(if (*v8_flags.p()).always_sparkplug.to_bool() { 1 } else { 0 }),
                )
            };
            rt::check!(_cmp, V8_Fatal, c"code_event_handler.CountLines(\"Function\", \"f1\") == 1 + (i::v8_flags.stress_background_compile ? 1 : 0) + (i::v8_flags.always_sparkplug ? 1 : 0)");
            let _cmp: bool = {
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_3.p(), c"Function".as_ptr(), rt::zeroed!(allocator<i8>));
                CmpEQImpl_usize_i32(
                    TestCodeEventHandler::CountLines(code_event_handler, t_3.live(), {
                        <basic_string<i8>>::ctor_0(t_4.p(), c"f2".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    }),
                    1i32.wrapping_add(if (*v8_flags.p()).stress_background_compile.to_bool() { 1 } else { 0 })
                        .wrapping_add(if (*v8_flags.p()).always_sparkplug.to_bool() { 1 } else { 0 }),
                )
            };
            rt::check!(_cmp, V8_Fatal, c"code_event_handler.CountLines(\"Function\", \"f2\") == 1 + (i::v8_flags.stress_background_compile ? 1 : 0) + (i::v8_flags.always_sparkplug ? 1 : 0)");
            ScriptCompiler::CreateCodeCache(script)
        };
        Isolate::Dispose(isolate1);
        let isolate2 = Isolate::New(create_params);
        {
            // Test that we emit the correct code events from deserialization.
            let _scope_2 = rt::scoped(HandleScope::new(isolate2));
            let _isolate_scope_2 = rt::scoped(Isolate_Scope::new(isolate2));
            let context = Context::New(
                isolate2,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context);
            let _context_scope_2 = rt::guard(context_scope);
            rt::local!(code_event_handler, TestCodeEventHandler);
            TestCodeEventHandler::ctor(code_event_handler, isolate2);
            let _code_event_handler_2 = rt::guard(code_event_handler);
            CodeEventHandler::Enable(code_event_handler as *mut CodeEventHandler);
            let source_string = LogExternalLogEventListenerInnerFunctionTest::NewString(this as *mut LogExternalLogEventListenerInnerFunctionTest, *LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test_TestBody_source_cstring.p());
            rt::local!(origin, ScriptOrigin);
            ScriptOrigin::ctor(
                origin,
                Local::<Value>::new_T_373::<String_>(LogExternalLogEventListenerInnerFunctionTest::NewString(
                    this as *mut LogExternalLogEventListenerInnerFunctionTest,
                    c"test".as_ptr(),
                )),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new(),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                source_string,
                origin,
                cache,
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source_2 = rt::guard(&raw mut source);
            {
                rt::local!(no_compile_expected, DisallowCompilation);
                DisallowCompilation::ctor_Isolate_ptr(
                    no_compile_expected,
                    isolate2 as *mut crate::src::execution::isolate::Isolate,
                );
                let _no_compile_expected = rt::guard(no_compile_expected);
                MaybeLocal::<UnboundScript>::ToLocalChecked(&mut ScriptCompiler::CompileUnboundScript(
                    isolate2,
                    &raw mut source,
                    ScriptCompiler::kConsumeCodeCache,
                    ScriptCompiler::kNoCacheNoReason,
                ));
            }
            let _cmp: bool = {
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_5.p(), c"Function".as_ptr(), rt::zeroed!(allocator<i8>));
                CmpEQImpl_usize_i32(
                    TestCodeEventHandler::CountLines(code_event_handler, t_5.live(), {
                        <basic_string<i8>>::ctor_0(t_6.p(), c"f1".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    }),
                    1,
                )
            };
            rt::check!(_cmp, V8_Fatal, c"code_event_handler.CountLines(\"Function\", \"f1\") == 1");
            let _cmp: bool = {
                rt::temp!(t_7, basic_string<i8>);
                rt::temp!(t_8, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_7.p(), c"Function".as_ptr(), rt::zeroed!(allocator<i8>));
                CmpEQImpl_usize_i32(
                    TestCodeEventHandler::CountLines(code_event_handler, t_7.live(), {
                        <basic_string<i8>>::ctor_0(t_8.p(), c"f2".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_8.live()
                    }),
                    1,
                )
            };
            rt::check!(_cmp, V8_Fatal, c"code_event_handler.CountLines(\"Function\", \"f2\") == 1");
        }
        Isolate::Dispose(isolate2);
    }
}

pub static LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test_test_info_()
 {
    *LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6972);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"LogExternalLogEventListenerInnerFunctionTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(t_1.live(), c"ExternalLogEventListenerInnerFunctions".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/logging/log-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 742);
            t_2.live()
        }, GetTypeId_623c(), SuiteApiResolver::<LogExternalLogEventListenerInnerFunctionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_09cfe(c"../../test/unittests/logging/log-unittest.cc".as_ptr(), 742), SuiteApiResolver::<LogExternalLogEventListenerInnerFunctionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/logging/log-unittest.cc".as_ptr(), 742), unique_ptr_6972::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test>>(TestFactoryImpl::<LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test>::internal_new_1098b());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LogExternalLogEventListenerInnerFunctionTest::dtor(this as *mut LogExternalLogEventListenerInnerFunctionTest);
    }
}

pub static LogExternalLogEventListenerInnerFunctionTest_ExternalLogEventListenerInnerFunctions_Test_TestBody_source_cstring: rt::Global<*const i8> = rt::Global::new(c"(function f1() { return (function f2() {}); })()".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalInterpretedFramesNativeStackTest {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalInterpretedFramesNativeStackTest_vtable {
    pub destroy: unsafe fn(*mut LogExternalInterpretedFramesNativeStackTest),
    pub delete: unsafe fn(*mut LogExternalInterpretedFramesNativeStackTest),
    pub SetUp: unsafe fn(*mut LogExternalInterpretedFramesNativeStackTest),
    pub TearDown: unsafe fn(*mut LogExternalInterpretedFramesNativeStackTest),
    pub TestBody: unsafe fn(*mut LogExternalInterpretedFramesNativeStackTest),
    pub Setup: unsafe fn(*mut LogExternalInterpretedFramesNativeStackTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogExternalInterpretedFramesNativeStackTest_VTABLE: rt::Const<(
    rt::VTable<LogExternalInterpretedFramesNativeStackTest_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogExternalInterpretedFramesNativeStackTest_vtable {
        destroy: LogExternalInterpretedFramesNativeStackTest::dtor,
        delete: |p0| unsafe {
            LogExternalInterpretedFramesNativeStackTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogExternalInterpretedFramesNativeStackTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LogExternalInterpretedFramesNativeStackTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }

    #[inline]
    pub unsafe fn SetUpTestSuite() {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).log, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).prof, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).interpreted_frames_native_stack, true);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test {
    pub base: LogExternalInterpretedFramesNativeStackTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test_vtable
{
    pub destroy: unsafe fn(
        *mut LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test,
    ),
    pub delete: unsafe fn(
        *mut LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test,
    ),
    pub SetUp: unsafe fn(
        *mut LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test,
    ),
    pub TearDown: unsafe fn(
        *mut LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test,
    ),
    pub TestBody: unsafe fn(
        *mut LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test,
    ),
    pub Setup: unsafe fn(
        *mut LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test_VTABLE: rt::Const<(rt::VTable<LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test_vtable { destroy: LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test::dtor, delete: |p0| unsafe {
        LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test::dtor(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) }, TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) }, TestBody: LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test::TestBody, Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) } } },
));

impl LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogExternalInterpretedFramesNativeStackTest::ctor(this as *mut LogExternalInterpretedFramesNativeStackTest);
        *(this as *mut *const rt::Table) = &raw const LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            let _isolate_scope =
                rt::scoped(Isolate_Scope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            let context = Context::New(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            Context::Enter(Local::<Context>::op_arrow(&raw const context));
            rt::local!(code_event_logger, FakeCodeEventLogger);
            FakeCodeEventLogger::ctor(code_event_logger, TestWithIsolate::i_isolate(this as *const TestWithIsolate));
            let _code_event_logger = rt::guard(code_event_logger);
            rt::check!(
                Logger::AddListener(
                    crate::src::execution::isolate::Isolate::logger(TestWithIsolate::i_isolate(
                        this as *const TestWithIsolate
                    )),
                    &raw mut (*code_event_logger).base.base
                ),
                V8_Fatal,
                c"i_isolate()->logger()->AddListener(&code_event_logger)"
            );
            rt::local!(code_event_handler, TestCodeEventHandler);
            TestCodeEventHandler::ctor(code_event_handler, TestWithIsolate::isolate(this as *const TestWithIsolate));
            let _code_event_handler = rt::guard(code_event_handler);
            let source_text_before_start: *const i8 = c"function testLogEventListenerBeforeStart(a,b) { return a + b };testLogEventListenerBeforeStart('1', 1);".as_ptr();
            TestWithIsolate::RunJS(this as *mut TestWithIsolate, source_text_before_start);
            let _cmp: bool = {
                rt::temp!(t_1, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), c"Function".as_ptr(), rt::zeroed!(allocator<i8>));
                CmpEQImpl_usize_i32(
                    TestCodeEventHandler::CountLines(code_event_handler, t_1.live(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            c"testLogEventListenerBeforeStart".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    }),
                    0,
                )
            };
            rt::check!(
                _cmp,
                V8_Fatal,
                c"code_event_handler.CountLines(\"Function\", \"testLogEventListenerBeforeStart\") == 0"
            );
            CodeEventHandler::Enable(code_event_handler as *mut CodeEventHandler);
            let _cmp: bool = {
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_3.p(), c"Function".as_ptr(), rt::zeroed!(allocator<i8>));
                CmpGEImpl_usize_i32(
                    TestCodeEventHandler::CountLines(code_event_handler, t_3.live(), {
                        <basic_string<i8>>::ctor_0(
                            t_4.p(),
                            c"testLogEventListenerBeforeStart".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_4.live()
                    }),
                    2,
                )
            };
            rt::check!(
                _cmp,
                V8_Fatal,
                c"code_event_handler.CountLines(\"Function\", \"testLogEventListenerBeforeStart\") >= 2"
            );
            let source_text_after_start: *const i8 = c"function testLogEventListenerAfterStart(a,b) { return a + b };testLogEventListenerAfterStart('1', 1);".as_ptr();
            TestWithIsolate::RunJS(this as *mut TestWithIsolate, source_text_after_start);
            let _cmp: bool = {
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_5.p(), c"Function".as_ptr(), rt::zeroed!(allocator<i8>));
                CmpGEImpl_usize_i32(
                    TestCodeEventHandler::CountLines(code_event_handler, t_5.live(), {
                        <basic_string<i8>>::ctor_0(
                            t_6.p(),
                            c"testLogEventListenerAfterStart".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_6.live()
                    }),
                    2,
                )
            };
            rt::check!(
                _cmp,
                V8_Fatal,
                c"code_event_handler.CountLines(\"Function\", \"testLogEventListenerAfterStart\") >= 2"
            );
            let _cmp: bool = {
                rt::temp!(t_7, basic_string<i8>);
                rt::temp!(t_8, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_7.p(), c"Builtin".as_ptr(), rt::zeroed!(allocator<i8>));
                CmpEQImpl_usize_i32(
                    TestCodeEventHandler::CountLines(code_event_handler, t_7.live(), {
                        <basic_string<i8>>::ctor_0(
                            t_8.p(),
                            c"InterpreterEntryTrampoline".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_8.live()
                    }),
                    1,
                )
            };
            rt::check!(
                _cmp,
                V8_Fatal,
                c"code_event_handler.CountLines(\"Builtin\", \"InterpreterEntryTrampoline\") == 1"
            );
            Context::Exit(Local::<Context>::op_arrow(&raw const context));
            rt::check!(
                Logger::RemoveListener(
                    crate::src::execution::isolate::Isolate::logger(TestWithIsolate::i_isolate(
                        this as *const TestWithIsolate
                    )),
                    &raw mut (*code_event_logger).base.base
                ),
                V8_Fatal,
                c"i_isolate()->logger()->RemoveListener(&code_event_logger)"
            );
        }
    }
}

pub static LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test_test_info_()
 {
    *LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9ee9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LogExternalInterpretedFramesNativeStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"ExternalLogEventListenerWithInterpretedFramesNativeStack".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/logging/log-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 814);
            t_2.live()
        }, GetTypeId_be17(), SuiteApiResolver::<LogExternalInterpretedFramesNativeStackTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7b954(c"../../test/unittests/logging/log-unittest.cc".as_ptr(), 814), SuiteApiResolver::<LogExternalInterpretedFramesNativeStackTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/logging/log-unittest.cc".as_ptr(), 814), unique_ptr_9ee9::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test>>(TestFactoryImpl::<LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test>::internal_new_25d87());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl LogExternalInterpretedFramesNativeStackTest_ExternalLogEventListenerWithInterpretedFramesNativeStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LogExternalInterpretedFramesNativeStackTest::dtor(this as *mut LogExternalInterpretedFramesNativeStackTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsTest {
    pub base: LogTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsTest_vtable {
    pub destroy: unsafe fn(*mut LogMapsTest),
    pub delete: unsafe fn(*mut LogMapsTest),
    pub SetUp: unsafe fn(*mut LogMapsTest),
    pub TearDown: unsafe fn(*mut LogMapsTest),
    pub TestBody: unsafe fn(*mut LogMapsTest),
    pub Setup: unsafe fn(*mut LogMapsTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogMapsTest_VTABLE: rt::Const<(rt::VTable<LogMapsTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogMapsTest_vtable {
        destroy: LogMapsTest::dtor,
        delete: |p0| unsafe {
            LogMapsTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogMapsTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogTest::ctor(this as *mut LogTest);
        *(this as *mut *const rt::Table) = &raw const LogMapsTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LogTest::dtor(this as *mut LogTest); }

    #[inline]
    pub unsafe fn SetUpTestSuite() {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).log_maps, true);
        LogTest::SetUpTestSuite();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsTest_TraceMaps_Test {
    pub base: LogMapsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsTest_TraceMaps_Test_vtable {
    pub destroy: unsafe fn(*mut LogMapsTest_TraceMaps_Test),
    pub delete: unsafe fn(*mut LogMapsTest_TraceMaps_Test),
    pub SetUp: unsafe fn(*mut LogMapsTest_TraceMaps_Test),
    pub TearDown: unsafe fn(*mut LogMapsTest_TraceMaps_Test),
    pub TestBody: unsafe fn(*mut LogMapsTest_TraceMaps_Test),
    pub Setup: unsafe fn(*mut LogMapsTest_TraceMaps_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogMapsTest_TraceMaps_Test_VTABLE: rt::Const<(rt::VTable<LogMapsTest_TraceMaps_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LogMapsTest_TraceMaps_Test_vtable {
            destroy: LogMapsTest_TraceMaps_Test::dtor,
            delete: |p0| unsafe {
                LogMapsTest_TraceMaps_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LogMapsTest_TraceMaps_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LogMapsTest_TraceMaps_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogMapsTest::ctor(this as *mut LogMapsTest);
        *(this as *mut *const rt::Table) = &raw const LogMapsTest_TraceMaps_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::local!(logger, ScopedLoggerInitializer);
            ScopedLoggerInitializer::ctor(logger, TestWithIsolate::isolate(this as *const TestWithIsolate));
            let _logger = rt::guard(logger);
            // Try to create many different kind of maps to make sure the logging won't
            // crash. More detailed tests are implemented separately.
            let source_text: *const i8 = c"\n      let a = {};\n      for (let i = 0; i < 500; i++) {\n        a['p'+i] = i\n      };\n      class Test {\n        constructor(i) {\n          this.a = 1;\n          this['p'+i] = 1;\n        }\n      };\n      let t = new Test();\n      t.b = 1; t.c = 1; t.d = 3;\n      for (let i = 0; i < 100; i++) {\n        t = new Test(i)\n      };\n      t.b = {};\n    ".as_ptr();
            TestWithIsolate::RunJS(this as *mut TestWithIsolate, source_text);
            ScopedLoggerInitializer::StopLogging(logger);
            // Mostly superficial checks.
            rt::check!(
                !{
                    rt::temp!(t_2, [basic_string<i8>; 2]);
                    rt::temp!(t_1, vector_string);
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_1.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                let a_3 = t_2.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(a_3, c"map,InitialMap".as_ptr(), rt::zeroed!(allocator<i8>));
                                <basic_string<i8>>::ctor_0(a_3.add(1), c",0x".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_2.live()
                            } as *const basic_string<i8>,
                            __size_: 2,
                        },
                    );
                    !ScopedLoggerInitializer::ContainsLine(logger, t_1.live(), 0)
                },
                V8_Fatal,
                c"logger.ContainsLine({\"map,InitialMap\", \",0x\"})"
            );
            rt::check!(
                !{
                    rt::temp!(t_5, [basic_string<i8>; 2]);
                    rt::temp!(t_4, vector_string);
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_4.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                let a_6 = t_5.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(a_6, c"map,Transition".as_ptr(), rt::zeroed!(allocator<i8>));
                                <basic_string<i8>>::ctor_0(a_6.add(1), c",0x".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_5.live()
                            } as *const basic_string<i8>,
                            __size_: 2,
                        },
                    );
                    !ScopedLoggerInitializer::ContainsLine(logger, t_4.live(), 0)
                },
                V8_Fatal,
                c"logger.ContainsLine({\"map,Transition\", \",0x\"})"
            );
            rt::check!(
                !{
                    rt::temp!(t_8, [basic_string<i8>; 2]);
                    rt::temp!(t_7, vector_string);
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_7.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                let a_9 = t_8.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(a_9, c"map-details".as_ptr(), rt::zeroed!(allocator<i8>));
                                <basic_string<i8>>::ctor_0(a_9.add(1), c",0x".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_8.live()
                            } as *const basic_string<i8>,
                            __size_: 2,
                        },
                    );
                    !ScopedLoggerInitializer::ContainsLine(logger, t_7.live(), 0)
                },
                V8_Fatal,
                c"logger.ContainsLine({\"map-details\", \",0x\"})"
            );
        }
    }
}

pub static LogMapsTest_TraceMaps_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LogMapsTest_TraceMaps_Test_test_info_() {
    *LogMapsTest_TraceMaps_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fa83);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LogMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TraceMaps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    867,
                );
                t_2.live()
            },
            GetTypeId_LogMapsTest(),
            SuiteApiResolver::<LogMapsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_f06c6(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                867,
            ),
            SuiteApiResolver::<LogMapsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                867,
            ),
            unique_ptr_fa83::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LogMapsTest_TraceMaps_Test>>(TestFactoryImpl::<
                    LogMapsTest_TraceMaps_Test,
                >::internal_new_32624(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogMapsTest_TraceMaps_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LogMapsTest::dtor(this as *mut LogMapsTest); }
}

/// Ensure that all Maps found on the heap have a single corresponding map-create
/// and map-details entry in the v8.log.
pub unsafe fn ValidateMapDetailsLogging(isolate: *mut Isolate, logger: *mut ScopedLoggerInitializer) {
    // map-create might have duplicates if a Map address is reused after a gc.
    let mut map_create_addresses = rt::room!(unordered_set_usize);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"map-create".as_ptr(), rt::zeroed!(allocator<i8>));
        ScopedLoggerInitializer::ExtractLogAddresses(&raw mut map_create_addresses, logger, t_1.live(), 2, true);
    }
    let _map_create_addresses = rt::guard(&raw mut map_create_addresses);
    let mut map_details_addresses = rt::room!(unordered_set_usize);
    {
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_2.p(), c"map-details".as_ptr(), rt::zeroed!(allocator<i8>));
        ScopedLoggerInitializer::ExtractLogAddresses(&raw mut map_details_addresses, logger, t_2.live(), 2, false);
    }
    let _map_details_addresses = rt::guard(&raw mut map_details_addresses);
    // Iterate over all maps on the heap.
    let heap = crate::src::execution::isolate::Isolate::heap(isolate as *mut crate::src::execution::isolate::Isolate);
    rt::local!(iterator, HeapObjectIterator);
    HeapObjectIterator::ctor(iterator, heap, HeapObjectIterator::kNoFiltering);
    let _iterator = rt::guard(iterator);
    let mut i: usize = 0;
    let mut obj = HeapObjectIterator::Next(iterator);
    while !obj.is_null() {
        'next: {
            if !IsMap_Tagged_HeapObject(obj) {
                break 'next;
            }
            i = i.wrapping_add(1);
            let address = obj.base.ptr();
            if __Cr_op_eq_T_T_6fbb5::<usize, usize>(
                unordered_set_usize::find_usize_ref(&raw mut map_create_addresses, &raw const address),
                unordered_set_usize::__Cr_end_58833(&raw mut map_create_addresses),
            ) {
                // logger->PrintLog();
                Print_1_usize(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                        obj,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base
                    .base,
                );
                V8_Fatal(c"Map (%p, #%zu) creation not logged during startup with --log-maps!\n# Expected Log Line: map-create, ... %p".as_ptr(), rt::va!(obj.base.ptr() as *mut rt::c_void, i, obj.base.ptr() as *mut rt::c_void));
            } else if __Cr_op_eq_T_T_6fbb5::<usize, usize>(
                unordered_set_usize::find_usize_ref(&raw mut map_details_addresses, &raw const address),
                unordered_set_usize::__Cr_end_58833(&raw mut map_details_addresses),
            ) {
                // logger->PrintLog();
                Print_1_usize(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                        obj,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base
                    .base,
                );
                V8_Fatal(c"Map (%p, #%zu) details not logged during startup with --log-maps!\n# Expected Log Line: map-details, ... %p".as_ptr(), rt::va!(obj.base.ptr() as *mut rt::c_void, i, obj.base.ptr() as *mut rt::c_void));
            }
        }
        obj = HeapObjectIterator::Next(iterator);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsTest_LogMapsDetailsStartup_Test {
    pub base: LogMapsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsTest_LogMapsDetailsStartup_Test_vtable {
    pub destroy: unsafe fn(*mut LogMapsTest_LogMapsDetailsStartup_Test),
    pub delete: unsafe fn(*mut LogMapsTest_LogMapsDetailsStartup_Test),
    pub SetUp: unsafe fn(*mut LogMapsTest_LogMapsDetailsStartup_Test),
    pub TearDown: unsafe fn(*mut LogMapsTest_LogMapsDetailsStartup_Test),
    pub TestBody: unsafe fn(*mut LogMapsTest_LogMapsDetailsStartup_Test),
    pub Setup: unsafe fn(*mut LogMapsTest_LogMapsDetailsStartup_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogMapsTest_LogMapsDetailsStartup_Test_VTABLE: rt::Const<(
    rt::VTable<LogMapsTest_LogMapsDetailsStartup_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogMapsTest_LogMapsDetailsStartup_Test_vtable {
        destroy: LogMapsTest_LogMapsDetailsStartup_Test::dtor,
        delete: |p0| unsafe {
            LogMapsTest_LogMapsDetailsStartup_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LogMapsTest_LogMapsDetailsStartup_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogMapsTest_LogMapsDetailsStartup_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogMapsTest::ctor(this as *mut LogMapsTest);
        *(this as *mut *const rt::Table) =
            &raw const LogMapsTest_LogMapsDetailsStartup_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Reusing map addresses might cause these tests to fail.
        if (*v8_flags.p()).gc_global.to_bool()
            || (*v8_flags.p()).stress_compaction.to_bool()
            || (*v8_flags.p()).stress_incremental_marking.to_bool()
        {
            return;
        }
        // Test that all Map details from Maps in the snapshot are logged properly.
        {
            rt::local!(logger, ScopedLoggerInitializer);
            ScopedLoggerInitializer::ctor(logger, TestWithIsolate::isolate(this as *const TestWithIsolate));
            let _logger = rt::guard(logger);
            ScopedLoggerInitializer::StopLogging(logger);
            ValidateMapDetailsLogging(TestWithIsolate::isolate(this as *const TestWithIsolate), logger);
        }
    }
}

pub static LogMapsTest_LogMapsDetailsStartup_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LogMapsTest_LogMapsDetailsStartup_Test_test_info_() {
    *LogMapsTest_LogMapsDetailsStartup_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ea87);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LogMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"LogMapsDetailsStartup".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        947,
                    );
                    t_2.live()
                },
                GetTypeId_LogMapsTest(),
                SuiteApiResolver::<LogMapsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_f06c6(
                    c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                    947,
                ),
                SuiteApiResolver::<LogMapsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                    947,
                ),
                unique_ptr_ea87::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LogMapsTest_LogMapsDetailsStartup_Test>>(
                        TestFactoryImpl::<LogMapsTest_LogMapsDetailsStartup_Test>::internal_new_3d338(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LogMapsTest_LogMapsDetailsStartup_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LogMapsTest::dtor(this as *mut LogMapsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsCodeTest {
    pub base: LogTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsCodeTest_vtable {
    pub destroy: unsafe fn(*mut LogMapsCodeTest),
    pub delete: unsafe fn(*mut LogMapsCodeTest),
    pub SetUp: unsafe fn(*mut LogMapsCodeTest),
    pub TearDown: unsafe fn(*mut LogMapsCodeTest),
    pub TestBody: unsafe fn(*mut LogMapsCodeTest),
    pub Setup: unsafe fn(*mut LogMapsCodeTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogMapsCodeTest_VTABLE: rt::Const<(rt::VTable<LogMapsCodeTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogMapsCodeTest_vtable {
        destroy: LogMapsCodeTest::dtor,
        delete: |p0| unsafe {
            LogMapsCodeTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogMapsCodeTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogTest::ctor(this as *mut LogTest);
        *(this as *mut *const rt::Table) = &raw const LogMapsCodeTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LogTest::dtor(this as *mut LogTest); }

    #[inline]
    pub unsafe fn SetUpTestSuite() {
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).retain_maps_for_n_gc, 0xFFFFFFF);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).log_maps, true);
        LogTest::SetUpTestSuite();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsCodeTest_LogMapsDetailsCode_Test {
    pub base: LogMapsCodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsCodeTest_LogMapsDetailsCode_Test_vtable {
    pub destroy: unsafe fn(*mut LogMapsCodeTest_LogMapsDetailsCode_Test),
    pub delete: unsafe fn(*mut LogMapsCodeTest_LogMapsDetailsCode_Test),
    pub SetUp: unsafe fn(*mut LogMapsCodeTest_LogMapsDetailsCode_Test),
    pub TearDown: unsafe fn(*mut LogMapsCodeTest_LogMapsDetailsCode_Test),
    pub TestBody: unsafe fn(*mut LogMapsCodeTest_LogMapsDetailsCode_Test),
    pub Setup: unsafe fn(*mut LogMapsCodeTest_LogMapsDetailsCode_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogMapsCodeTest_LogMapsDetailsCode_Test_VTABLE: rt::Const<(
    rt::VTable<LogMapsCodeTest_LogMapsDetailsCode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogMapsCodeTest_LogMapsDetailsCode_Test_vtable {
        destroy: LogMapsCodeTest_LogMapsDetailsCode_Test::dtor,
        delete: |p0| unsafe {
            LogMapsCodeTest_LogMapsDetailsCode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LogMapsCodeTest_LogMapsDetailsCode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogMapsCodeTest_LogMapsDetailsCode_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogMapsCodeTest::ctor(this as *mut LogMapsCodeTest);
        *(this as *mut *const rt::Table) =
            &raw const LogMapsCodeTest_LogMapsDetailsCode_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Reusing map addresses might cause these tests to fail.
        if (*v8_flags.p()).gc_global.to_bool()
            || (*v8_flags.p()).stress_compaction.to_bool()
            || (*v8_flags.p()).stress_incremental_marking.to_bool()
        {
            return;
        }
        let source: *const i8 = c"\n    // Normal properties overflowing into dict-mode.\n    let a = {};\n    for (let i = 0; i < 500; i++) {\n      a['p'+i] = i\n    };\n    // Constructor / initial maps\n    function Constructor(dictElements=false) {\n      this.a = 1;\n      this.b = 2;\n      this.c = 3;\n      if (dictElements) {\n        this[0xFFFFF] = 1;\n      }\n      this.d = 4;\n      this.e = 5;\n      this.f = 5;\n    }\n    // Keep objects and their maps alive to avoid reusing map addresses.\n    let instances = [];\n    let instance;\n    for (let i =0; i < 500; i++) {\n      instances.push(new Constructor());\n    }\n    // Map deprecation.\n    for (let i =0; i < 500; i++) {\n      instance = new Constructor();\n      instance.d = 1.1;\n      instances.push(instance);\n    }\n    for (let i =0; i < 500; i++) {\n      instance = new Constructor();\n      instance.b = 1.1;\n      instances.push(instance);\n    }\n    for (let i =0; i < 500; i++) {\n      instance = new Constructor();\n      instance.c = Object;\n      instances.push(instance);\n    }\n    // Create instance with dict-elements.\n    instances.push(new Constructor(true));\n\n    // Class\n    class Test {\n      constructor(i) {\n        this.a = 1;\n        this['p'+i] = 1;\n      }\n    };\n    let t = new Test();\n    t.b = 1; t.c = 1; t.d = 3;\n    for (let i = 0; i < 100; i++) {\n      t = new Test(i);\n      instances.push(t);\n    }\n    t.b = {};\n\n    // Anonymous classes\n    function create(value) {\n      return new class {\n        constructor() {\n          this.value = value;\n        }\n      }\n    }\n    for (let i = 0; i < 100; i++) {\n      instances.push(create(i));\n    };\n\n    // Modifying some protoypes.\n    Array.prototype.helper = () => 1;\n    [1,2,3].helper();\n  ".as_ptr();
        {
            rt::local!(logger, ScopedLoggerInitializer);
            ScopedLoggerInitializer::ctor(logger, TestWithIsolate::isolate(this as *const TestWithIsolate));
            let _logger = rt::guard(logger);
            TestWithIsolate::RunJS(this as *mut TestWithIsolate, source);
            ScopedLoggerInitializer::StopLogging(logger);
            ValidateMapDetailsLogging(TestWithIsolate::isolate(this as *const TestWithIsolate), logger);
        }
    }
}

pub static LogMapsCodeTest_LogMapsDetailsCode_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LogMapsCodeTest_LogMapsDetailsCode_Test_test_info_() {
    *LogMapsCodeTest_LogMapsDetailsCode_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_9bbb);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LogMapsCodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"LogMapsDetailsCode".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        970,
                    );
                    t_2.live()
                },
                GetTypeId_LogMapsCodeTest(),
                SuiteApiResolver::<LogMapsCodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_eaff6(
                    c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                    970,
                ),
                SuiteApiResolver::<LogMapsCodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                    970,
                ),
                unique_ptr_9bbb::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LogMapsCodeTest_LogMapsDetailsCode_Test>>(
                        TestFactoryImpl::<LogMapsCodeTest_LogMapsDetailsCode_Test>::internal_new_d8d62(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LogMapsCodeTest_LogMapsDetailsCode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LogMapsCodeTest::dtor(this as *mut LogMapsCodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsTest_LogMapsDetailsContexts_Test {
    pub base: LogMapsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsTest_LogMapsDetailsContexts_Test_vtable {
    pub destroy: unsafe fn(*mut LogMapsTest_LogMapsDetailsContexts_Test),
    pub delete: unsafe fn(*mut LogMapsTest_LogMapsDetailsContexts_Test),
    pub SetUp: unsafe fn(*mut LogMapsTest_LogMapsDetailsContexts_Test),
    pub TearDown: unsafe fn(*mut LogMapsTest_LogMapsDetailsContexts_Test),
    pub TestBody: unsafe fn(*mut LogMapsTest_LogMapsDetailsContexts_Test),
    pub Setup: unsafe fn(*mut LogMapsTest_LogMapsDetailsContexts_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogMapsTest_LogMapsDetailsContexts_Test_VTABLE: rt::Const<(
    rt::VTable<LogMapsTest_LogMapsDetailsContexts_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogMapsTest_LogMapsDetailsContexts_Test_vtable {
        destroy: LogMapsTest_LogMapsDetailsContexts_Test::dtor,
        delete: |p0| unsafe {
            LogMapsTest_LogMapsDetailsContexts_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LogMapsTest_LogMapsDetailsContexts_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogMapsTest_LogMapsDetailsContexts_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogMapsTest::ctor(this as *mut LogMapsTest);
        *(this as *mut *const rt::Table) =
            &raw const LogMapsTest_LogMapsDetailsContexts_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Reusing map addresses might cause these tests to fail.
        if (*v8_flags.p()).gc_global.to_bool()
            || (*v8_flags.p()).stress_compaction.to_bool()
            || (*v8_flags.p()).stress_incremental_marking.to_bool()
        {
            return;
        }
        // Test that all Map details from Maps in the snapshot are logged properly.
        {
            rt::local!(logger, ScopedLoggerInitializer);
            ScopedLoggerInitializer::ctor(logger, TestWithIsolate::isolate(this as *const TestWithIsolate));
            let _logger = rt::guard(logger);
            // Use the default context.
            TestWithIsolate::RunJS(this as *mut TestWithIsolate, c"{a:1}".as_ptr());
            // Create additional contexts.
            let env1 = Context::New(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            Context::Enter(Local::<Context>::op_arrow(&raw const env1));
            TestWithIsolate::RunJS(this as *mut TestWithIsolate, c"{b:1}".as_ptr());
            let env2 = Context::New(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            Context::Enter(Local::<Context>::op_arrow(&raw const env2));
            TestWithIsolate::RunJS(this as *mut TestWithIsolate, c"{c:1}".as_ptr());
            Context::Exit(Local::<Context>::op_arrow(&raw const env2));
            Context::Exit(Local::<Context>::op_arrow(&raw const env1));
            ScopedLoggerInitializer::StopLogging(logger);
            ValidateMapDetailsLogging(TestWithIsolate::isolate(this as *const TestWithIsolate), logger);
        }
    }
}

pub static LogMapsTest_LogMapsDetailsContexts_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LogMapsTest_LogMapsDetailsContexts_Test_test_info_() {
    *LogMapsTest_LogMapsDetailsContexts_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_555a);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LogMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"LogMapsDetailsContexts".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1059,
                    );
                    t_2.live()
                },
                GetTypeId_LogMapsTest(),
                SuiteApiResolver::<LogMapsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_f06c6(
                    c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                    1059,
                ),
                SuiteApiResolver::<LogMapsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                    1059,
                ),
                unique_ptr_555a::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LogMapsTest_LogMapsDetailsContexts_Test>>(
                        TestFactoryImpl::<LogMapsTest_LogMapsDetailsContexts_Test>::internal_new_c80a6(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LogMapsTest_LogMapsDetailsContexts_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LogMapsTest::dtor(this as *mut LogMapsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTimerTest {
    pub base: LogTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTimerTest_vtable {
    pub destroy: unsafe fn(*mut LogTimerTest),
    pub delete: unsafe fn(*mut LogTimerTest),
    pub SetUp: unsafe fn(*mut LogTimerTest),
    pub TearDown: unsafe fn(*mut LogTimerTest),
    pub TestBody: unsafe fn(*mut LogTimerTest),
    pub Setup: unsafe fn(*mut LogTimerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogTimerTest_VTABLE: rt::Const<(rt::VTable<LogTimerTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogTimerTest_vtable {
        destroy: LogTimerTest::dtor,
        delete: |p0| unsafe {
            LogTimerTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogTimerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogTest::ctor(this as *mut LogTest);
        *(this as *mut *const rt::Table) = &raw const LogTimerTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LogTest::dtor(this as *mut LogTest); }

    #[inline]
    pub unsafe fn SetUpTestSuite() {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).log_timer_events, true);
        LogTest::SetUpTestSuite();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTimerTest_ConsoleTimeEvents_Test {
    pub base: LogTimerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTimerTest_ConsoleTimeEvents_Test_vtable {
    pub destroy: unsafe fn(*mut LogTimerTest_ConsoleTimeEvents_Test),
    pub delete: unsafe fn(*mut LogTimerTest_ConsoleTimeEvents_Test),
    pub SetUp: unsafe fn(*mut LogTimerTest_ConsoleTimeEvents_Test),
    pub TearDown: unsafe fn(*mut LogTimerTest_ConsoleTimeEvents_Test),
    pub TestBody: unsafe fn(*mut LogTimerTest_ConsoleTimeEvents_Test),
    pub Setup: unsafe fn(*mut LogTimerTest_ConsoleTimeEvents_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogTimerTest_ConsoleTimeEvents_Test_VTABLE: rt::Const<(
    rt::VTable<LogTimerTest_ConsoleTimeEvents_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogTimerTest_ConsoleTimeEvents_Test_vtable {
        destroy: LogTimerTest_ConsoleTimeEvents_Test::dtor,
        delete: |p0| unsafe {
            LogTimerTest_ConsoleTimeEvents_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LogTimerTest_ConsoleTimeEvents_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogTimerTest_ConsoleTimeEvents_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogTimerTest::ctor(this as *mut LogTimerTest);
        *(this as *mut *const rt::Table) =
            &raw const LogTimerTest_ConsoleTimeEvents_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::local!(logger, ScopedLoggerInitializer);
            ScopedLoggerInitializer::ctor(logger, TestWithIsolate::isolate(this as *const TestWithIsolate));
            let _logger = rt::guard(logger);
            {
                // setup console global.
                let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
                let name = String_::NewFromUtf8Literal_i8_array_ref::<8, 8>(
                    TestWithIsolate::isolate(this as *const TestWithIsolate),
                    c"console".as_ptr() as *const [i8; 8],
                    new_string_type::kInternalized,
                );
                let context = Isolate::GetCurrentContext(TestWithIsolate::isolate(this as *const TestWithIsolate));
                let console = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                    Local::<Object>::op_arrow(&Context::GetExtrasBindingObject(Local::<Context>::op_arrow(
                        &raw const context,
                    ))),
                    context,
                    Local::<Value>::new_T_373::<String_>(name),
                ));
                Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                    Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
                    context,
                    Local::<Value>::new_T_373::<String_>(name),
                    console,
                ));
            }
            // Test that console time events are properly logged
            let source_text: *const i8 = c"console.time();console.timeEnd();console.timeLog();console.time('timerEvent1');console.timeEnd('timerEvent1');console.timeLog('timerEvent2');console.timeLog('timerEvent3');".as_ptr();
            TestWithIsolate::RunJS(this as *mut TestWithIsolate, source_text);
            ScopedLoggerInitializer::StopLogging(logger);
            rt::local!(lines, vector_vector_string);
            {
                rt::temp!(t_3, [basic_string<i8>; 1]);
                rt::temp!(t_5, [basic_string<i8>; 1]);
                rt::temp!(t_7, [basic_string<i8>; 1]);
                rt::temp!(t_9, [basic_string<i8>; 1]);
                rt::temp!(t_11, [basic_string<i8>; 1]);
                rt::temp!(t_13, [basic_string<i8>; 1]);
                rt::temp!(t_15, [basic_string<i8>; 1]);
                rt::temp!(t_1, [vector_string; 7]);
                let a_2 = t_1.p() as *mut vector_string;
                <basic_string<i8>>::ctor_0(
                    t_3.p() as *mut basic_string<i8>,
                    c"timer-event-start,default,".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2,
                    initializer_list::<basic_string<i8>> {
                        __begin_: t_3.live() as *const basic_string<i8>,
                        __size_: 1,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(1),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            <basic_string<i8>>::ctor_0(
                                t_5.p() as *mut basic_string<i8>,
                                c"timer-event-end,default,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_5.live()
                        } as *const basic_string<i8>,
                        __size_: 1,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(2),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            <basic_string<i8>>::ctor_0(
                                t_7.p() as *mut basic_string<i8>,
                                c"timer-event,default,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_7.live()
                        } as *const basic_string<i8>,
                        __size_: 1,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(3),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            <basic_string<i8>>::ctor_0(
                                t_9.p() as *mut basic_string<i8>,
                                c"timer-event-start,timerEvent1,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_9.live()
                        } as *const basic_string<i8>,
                        __size_: 1,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(4),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            <basic_string<i8>>::ctor_0(
                                t_11.p() as *mut basic_string<i8>,
                                c"timer-event-end,timerEvent1,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_11.live()
                        } as *const basic_string<i8>,
                        __size_: 1,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(5),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            <basic_string<i8>>::ctor_0(
                                t_13.p() as *mut basic_string<i8>,
                                c"timer-event,timerEvent2,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_13.live()
                        } as *const basic_string<i8>,
                        __size_: 1,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(6),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            <basic_string<i8>>::ctor_0(
                                t_15.p() as *mut basic_string<i8>,
                                c"timer-event,timerEvent3,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_15.live()
                        } as *const basic_string<i8>,
                        __size_: 1,
                    },
                );
                vector_vector_string::ctor_initializer_list_vector_string(
                    lines,
                    initializer_list::<vector_string> { __begin_: t_1.live() as *const vector_string, __size_: 7 },
                );
            }
            let _lines = rt::guard(lines);
            rt::check!(
                ScopedLoggerInitializer::ContainsLinesInOrder(logger, lines, 0),
                V8_Fatal,
                c"logger.ContainsLinesInOrder(lines)"
            );
        }
    }
}

pub static LogTimerTest_ConsoleTimeEvents_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LogTimerTest_ConsoleTimeEvents_Test_test_info_() {
    *LogTimerTest_ConsoleTimeEvents_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a685);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LogTimerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConsoleTimeEvents".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1094,
                );
                t_2.live()
            },
            GetTypeId_LogTimerTest(),
            SuiteApiResolver::<LogTimerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_072ad(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                1094,
            ),
            SuiteApiResolver::<LogTimerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                1094,
            ),
            unique_ptr_a685::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LogTimerTest_ConsoleTimeEvents_Test>>(TestFactoryImpl::<
                        LogTimerTest_ConsoleTimeEvents_Test,
                    >::internal_new_1acac(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogTimerTest_ConsoleTimeEvents_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LogTimerTest::dtor(this as *mut LogTimerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogFunctionEventsTest {
    pub base: LogTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogFunctionEventsTest_vtable {
    pub destroy: unsafe fn(*mut LogFunctionEventsTest),
    pub delete: unsafe fn(*mut LogFunctionEventsTest),
    pub SetUp: unsafe fn(*mut LogFunctionEventsTest),
    pub TearDown: unsafe fn(*mut LogFunctionEventsTest),
    pub TestBody: unsafe fn(*mut LogFunctionEventsTest),
    pub Setup: unsafe fn(*mut LogFunctionEventsTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogFunctionEventsTest_VTABLE: rt::Const<(rt::VTable<LogFunctionEventsTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LogFunctionEventsTest_vtable {
            destroy: LogFunctionEventsTest::dtor,
            delete: |p0| unsafe {
                LogFunctionEventsTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LogFunctionEventsTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogTest::ctor(this as *mut LogTest);
        *(this as *mut *const rt::Table) = &raw const LogFunctionEventsTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LogTest::dtor(this as *mut LogTest); }

    #[inline]
    pub unsafe fn SetUpTestSuite() {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).log_function_events, true);
        LogTest::SetUpTestSuite();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogFunctionEventsTest_LogFunctionEvents_Test {
    pub base: LogFunctionEventsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogFunctionEventsTest_LogFunctionEvents_Test_vtable {
    pub destroy: unsafe fn(*mut LogFunctionEventsTest_LogFunctionEvents_Test),
    pub delete: unsafe fn(*mut LogFunctionEventsTest_LogFunctionEvents_Test),
    pub SetUp: unsafe fn(*mut LogFunctionEventsTest_LogFunctionEvents_Test),
    pub TearDown: unsafe fn(*mut LogFunctionEventsTest_LogFunctionEvents_Test),
    pub TestBody: unsafe fn(*mut LogFunctionEventsTest_LogFunctionEvents_Test),
    pub Setup: unsafe fn(*mut LogFunctionEventsTest_LogFunctionEvents_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogFunctionEventsTest_LogFunctionEvents_Test_VTABLE: rt::Const<(
    rt::VTable<LogFunctionEventsTest_LogFunctionEvents_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogFunctionEventsTest_LogFunctionEvents_Test_vtable {
        destroy: LogFunctionEventsTest_LogFunctionEvents_Test::dtor,
        delete: |p0| unsafe {
            LogFunctionEventsTest_LogFunctionEvents_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LogFunctionEventsTest_LogFunctionEvents_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogFunctionEventsTest_LogFunctionEvents_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogFunctionEventsTest::ctor(this as *mut LogFunctionEventsTest);
        *(this as *mut *const rt::Table) =
            &raw const LogFunctionEventsTest_LogFunctionEvents_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::local!(logger, ScopedLoggerInitializer);
            ScopedLoggerInitializer::ctor(logger, TestWithIsolate::isolate(this as *const TestWithIsolate));
            let _logger = rt::guard(logger);
            // Run some warmup code to help ignoring existing log entries.
            TestWithIsolate::RunJS(this as *mut TestWithIsolate, c"function warmUp(a) { let b = () => 1; return function(c) { return a+b+c; };};warmUp(1)(2);(function warmUpEndMarkerFunction(){})();".as_ptr());
            let source_text: *const i8 = c"function lazyNotExecutedFunction() { return 'lazy' };function lazyFunction() {   function lazyInnerFunction() { return 'lazy' };  return lazyInnerFunction;};let innerFn = lazyFunction();innerFn();(function eagerFunction(){ return 'eager' })();function Foo() { this.foo = function(){}; };let i = new Foo(); i.foo();".as_ptr();
            TestWithIsolate::RunJS(this as *mut TestWithIsolate, source_text);
            ScopedLoggerInitializer::StopLogging(logger);
            // TODO(cbruni): Reimplement first-execution logging if needed.
            // Create a new script
            // Step 1: parsing top-level script, preparsing functions
            // Missing name for preparsing lazyInnerFunction
            // {"function,preparse-", nullptr},
            // Missing name for inner preparsing of Foo.foo
            // {"function,preparse-", nullptr},
            // Missing name for top-level script.
            // Step 2: compiling top-level script and eager functions
            // - Compiling script without name.
            // Step 3: start executing script
            // Step 4. - lazy parse, lazy compiling and execute skipped functions
            //         - execute eager functions.
            rt::local!(lines, vector_vector_string);
            {
                rt::temp!(t_3, [basic_string<i8>; 1]);
                rt::temp!(t_5, [basic_string<i8>; 1]);
                rt::temp!(t_7, [basic_string<i8>; 2]);
                rt::temp!(t_9, [basic_string<i8>; 2]);
                rt::temp!(t_11, [basic_string<i8>; 2]);
                rt::temp!(t_13, [basic_string<i8>; 2]);
                rt::temp!(t_15, [basic_string<i8>; 1]);
                rt::temp!(t_17, [basic_string<i8>; 1]);
                rt::temp!(t_19, [basic_string<i8>; 2]);
                rt::temp!(t_21, [basic_string<i8>; 2]);
                rt::temp!(t_23, [basic_string<i8>; 2]);
                rt::temp!(t_25, [basic_string<i8>; 2]);
                rt::temp!(t_27, [basic_string<i8>; 2]);
                rt::temp!(t_29, [basic_string<i8>; 2]);
                rt::temp!(t_31, [basic_string<i8>; 2]);
                rt::temp!(t_33, [basic_string<i8>; 2]);
                rt::temp!(t_35, [basic_string<i8>; 2]);
                rt::temp!(t_1, [vector_string; 17]);
                let a_2 = t_1.p() as *mut vector_string;
                <basic_string<i8>>::ctor_0(
                    t_3.p() as *mut basic_string<i8>,
                    c"script,create".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2,
                    initializer_list::<basic_string<i8>> {
                        __begin_: t_3.live() as *const basic_string<i8>,
                        __size_: 1,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(1),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            <basic_string<i8>>::ctor_0(
                                t_5.p() as *mut basic_string<i8>,
                                c"script-details".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_5.live()
                        } as *const basic_string<i8>,
                        __size_: 1,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(2),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_8 = t_7.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(a_8, c"function,preparse-".as_ptr(), rt::zeroed!(allocator<i8>));
                            <basic_string<i8>>::ctor_0(
                                a_8.add(1),
                                c",lazyNotExecutedFunction".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_7.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(3),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_10 = t_9.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_10,
                                c"function,preparse-".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_10.add(1),
                                c",lazyFunction".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_9.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(4),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_12 = t_11.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_12,
                                c"function,full-parse,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_12.add(1),
                                c",eagerFunction".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_11.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(5),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_14 = t_13.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_14,
                                c"function,preparse-".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(a_14.add(1), c",Foo".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_13.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(6),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            <basic_string<i8>>::ctor_0(
                                t_15.p() as *mut basic_string<i8>,
                                c"function,parse-script,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_15.live()
                        } as *const basic_string<i8>,
                        __size_: 1,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(7),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            <basic_string<i8>>::ctor_0(
                                t_17.p() as *mut basic_string<i8>,
                                c"function,interpreter,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_17.live()
                        } as *const basic_string<i8>,
                        __size_: 1,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(8),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_20 = t_19.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_20,
                                c"function,interpreter,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_20.add(1),
                                c",eagerFunction".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_19.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(9),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_22 = t_21.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_22,
                                c"function,parse-function,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_22.add(1),
                                c",lazyFunction".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_21.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(10),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_24 = t_23.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_24,
                                c"function,interpreter,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_24.add(1),
                                c",lazyFunction".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_23.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(11),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_26 = t_25.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_26,
                                c"function,parse-function,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_26.add(1),
                                c",lazyInnerFunction".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_25.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(12),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_28 = t_27.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_28,
                                c"function,interpreter,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_28.add(1),
                                c",lazyInnerFunction".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_27.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(13),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_30 = t_29.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_30,
                                c"function,parse-function,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(a_30.add(1), c",Foo".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_29.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(14),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_32 = t_31.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_32,
                                c"function,interpreter,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(a_32.add(1), c",Foo".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_31.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(15),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_34 = t_33.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_34,
                                c"function,parse-function,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(a_34.add(1), c",Foo.foo".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_33.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                );
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    a_2.add(16),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_36 = t_35.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_36,
                                c"function,interpreter,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(a_36.add(1), c",Foo.foo".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_35.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                );
                vector_vector_string::ctor_initializer_list_vector_string(
                    lines,
                    initializer_list::<vector_string> { __begin_: t_1.live() as *const vector_string, __size_: 17 },
                );
            }
            let _lines = rt::guard(lines);
            rt::check!(
                ScopedLoggerInitializer::ContainsLinesInOrder(logger, lines, 0),
                V8_Fatal,
                c"logger.ContainsLinesInOrder(lines)"
            );
        }
    }
}

pub static LogFunctionEventsTest_LogFunctionEvents_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LogFunctionEventsTest_LogFunctionEvents_Test_test_info_() {
    *LogFunctionEventsTest_LogFunctionEvents_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2ff4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LogFunctionEventsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LogFunctionEvents".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1138,
                );
                t_2.live()
            },
            GetTypeId_LogFunctionEventsTest(),
            SuiteApiResolver::<LogFunctionEventsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_35fb5(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                1138,
            ),
            SuiteApiResolver::<LogFunctionEventsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                1138,
            ),
            unique_ptr_2ff4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LogFunctionEventsTest_LogFunctionEvents_Test>>(
                    TestFactoryImpl::<LogFunctionEventsTest_LogFunctionEvents_Test>::internal_new_a2c30(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogFunctionEventsTest_LogFunctionEvents_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LogFunctionEventsTest::dtor(this as *mut LogFunctionEventsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTest_BuiltinsNotLoggedAsLazyCompile_Test {
    pub base: LogTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTest_BuiltinsNotLoggedAsLazyCompile_Test_vtable {
    pub destroy: unsafe fn(*mut LogTest_BuiltinsNotLoggedAsLazyCompile_Test),
    pub delete: unsafe fn(*mut LogTest_BuiltinsNotLoggedAsLazyCompile_Test),
    pub SetUp: unsafe fn(*mut LogTest_BuiltinsNotLoggedAsLazyCompile_Test),
    pub TearDown: unsafe fn(*mut LogTest_BuiltinsNotLoggedAsLazyCompile_Test),
    pub TestBody: unsafe fn(*mut LogTest_BuiltinsNotLoggedAsLazyCompile_Test),
    pub Setup: unsafe fn(*mut LogTest_BuiltinsNotLoggedAsLazyCompile_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LogTest_BuiltinsNotLoggedAsLazyCompile_Test_VTABLE: rt::Const<(
    rt::VTable<LogTest_BuiltinsNotLoggedAsLazyCompile_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogTest_BuiltinsNotLoggedAsLazyCompile_Test_vtable {
        destroy: LogTest_BuiltinsNotLoggedAsLazyCompile_Test::dtor,
        delete: |p0| unsafe {
            LogTest_BuiltinsNotLoggedAsLazyCompile_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LogTest_BuiltinsNotLoggedAsLazyCompile_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LogTest_BuiltinsNotLoggedAsLazyCompile_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LogTest::ctor(this as *mut LogTest);
        *(this as *mut *const rt::Table) =
            &raw const LogTest_BuiltinsNotLoggedAsLazyCompile_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::local!(logger, ScopedLoggerInitializer);
            ScopedLoggerInitializer::ctor(logger, TestWithIsolate::isolate(this as *const TestWithIsolate));
            let _logger = rt::guard(logger);
            ScopedLoggerInitializer::LogCodeObjects(logger);
            ScopedLoggerInitializer::LogCompiledFunctions(logger);
            ScopedLoggerInitializer::StopLogging(logger);
            let i_isolate = ScopedLoggerInitializer::i_isolate(logger);
            let builtin = DirectHandle::<Code>::internal_new_T_674_f08ef(Builtins::code_handle(
                crate::src::execution::isolate::Isolate::builtins(i_isolate),
                builtin::BooleanConstructor,
            ));
            rt::local!(buffer, __Cr_array_b7f31<i8, 100>);
            // Should only be logged as "Builtin" with a name, never as "Function".
            SNPrintF(
                <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<100>(buffer),
                c",0x%lx,%d,BooleanConstructor".as_ptr(),
                rt::va!(
                    Code::instruction_start(builtin.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    Code::instruction_size(builtin.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                ),
            );
            const { assert!(code_kind::BUILTIN as i32 == 3, "Update ',3,' below to proper value") };
            rt::check!(
                !{
                    rt::temp!(t_2, [basic_string<i8>; 2]);
                    rt::temp!(t_1, vector_string);
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_1.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                let a_3 = t_2.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(
                                    a_3,
                                    c"code-creation,Builtin,3,".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::ctor_0(
                                    a_3.add(1),
                                    __Cr_array_b7f31::<i8, 100>::data(buffer),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_2.live()
                            } as *const basic_string<i8>,
                            __size_: 2,
                        },
                    );
                    !ScopedLoggerInitializer::ContainsLine(logger, t_1.live(), 0)
                },
                V8_Fatal,
                c"logger.ContainsLine( {\"code-creation,Builtin,3,\", std::string(buffer.data())})"
            );
            SNPrintF(
                <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<100>(buffer),
                c",0x%lx,%d,".as_ptr(),
                rt::va!(
                    Code::instruction_start(builtin.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    Code::instruction_size(builtin.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                ),
            );
            rt::check!(
                !{
                    rt::temp!(t_5, [basic_string<i8>; 2]);
                    rt::temp!(t_4, vector_string);
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_4.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                let a_6 = t_5.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(
                                    a_6,
                                    c"code-creation,JS,3,".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::ctor_0(
                                    a_6.add(1),
                                    __Cr_array_b7f31::<i8, 100>::data(buffer),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_5.live()
                            } as *const basic_string<i8>,
                            __size_: 2,
                        },
                    );
                    ScopedLoggerInitializer::ContainsLine(logger, t_4.live(), 0)
                },
                V8_Fatal,
                c"!logger.ContainsLine( {\"code-creation,JS,3,\", std::string(buffer.data())})"
            );
        }
    }
}

pub static LogTest_BuiltinsNotLoggedAsLazyCompile_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LogTest_BuiltinsNotLoggedAsLazyCompile_Test_test_info_() {
    *LogTest_BuiltinsNotLoggedAsLazyCompile_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ab7b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LogTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BuiltinsNotLoggedAsLazyCompile".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1207,
                );
                t_2.live()
            },
            GetTypeId_LogTest(),
            SuiteApiResolver::<LogTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_2623b(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                1207,
            ),
            SuiteApiResolver::<LogTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                1207,
            ),
            unique_ptr_ab7b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LogTest_BuiltinsNotLoggedAsLazyCompile_Test>>(
                    TestFactoryImpl::<LogTest_BuiltinsNotLoggedAsLazyCompile_Test>::internal_new_403a3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogTest_BuiltinsNotLoggedAsLazyCompile_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LogTest::dtor(this as *mut LogTest); }
}
