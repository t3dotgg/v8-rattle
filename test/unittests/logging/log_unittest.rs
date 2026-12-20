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
use crate::copies::lib::istream::{basic_istream, getline_with_dlm};
use crate::imports::{fclose, rewind, strtoull};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{DONT_DELETE, NONE, Object, SideEffectType};
use crate::include::v8_primitive::{
    Boolean, ExternalStringResource, ExternalStringResourceBase, Name, NewStringType, Number,
    SharedMemoryUsageRecorder, String, WriteFlags, undefined,
};
use crate::include::v8_profiler::{CodeEvent, CodeEventHandler};
use crate::include::v8_script::{
    CachedData, ConsumeCodeCacheTask, NoCacheReason, Script, ScriptCompiler, ScriptCompilerCompileOptions,
    ScriptCompilerSource, UnboundScript,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::hash_table::{HashIteratorUsizeHashValueTypeHashNodePtr, eq_hash_const_iterator};
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::memory::{
    UniquePtrArrayBufferAllocator, UniquePtrLogAllTestLogAllTest,
    UniquePtrLogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest,
    UniquePtrLogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest,
    UniquePtrLogExternalLogEventListenerTestExternalLogEventListenerTest,
    UniquePtrLogFunctionEventsTestLogFunctionEventsTest,
    UniquePtrLogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest,
    UniquePtrLogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest,
    UniquePtrLogMapsCodeTestLogMapsDetailsCodeTest, UniquePtrLogMapsTestLogMapsDetailsContextsTest,
    UniquePtrLogMapsTestLogMapsDetailsStartupTest, UniquePtrLogMapsTestTraceMapsTest,
    UniquePtrLogTestBuiltinsNotLoggedAsLazyCompileTest, UniquePtrLogTestIssue539892Test,
    UniquePtrLogTestLogAccessorCallbacksTest, UniquePtrLogTestLogCallbacksTest, UniquePtrLogTestLogVersionTest,
    UniquePtrLogTimerTestConsoleTimeEventsTest, UniquePtrTestWithIsolateIssue23768Test, allocator, make_unique,
};
use crate::lib::ostream::{basic_ostream, flush, print_string};
use crate::lib::span::span;
use crate::lib::string::basic_string;
use crate::lib::unordered_map::{UnorderedMapStringBasicStringUsize, __hash_map_iterator, eq};
use crate::lib::unordered_set::UnorderedSetUsize;
use crate::lib::utility::PairUsizeConstString;
use crate::lib::vector::{VectorStringAllocator, VectorStringVectorAllocator};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::api::api::{Utils, validate_callback_info_value};
use crate::src::base::logging::{check, check_2, check_eq, check_gt_3, cmp_eq_impl_13, cmp_ge_impl_i32_usize, v8_fatal};
use crate::src::base::strings::sn_print_f;
use crate::src::base::unique_array::UniqueArray;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::assert_scope::DisallowCompilation;
use crate::src::copies::lib::sstream::basic_istringstream;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap::{HeapObjectIterator, HeapObjectsFiltering};
use crate::src::logging::code_events::Logger;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::log_file::LOG_TO_TEMPORARY_FILE;
use crate::src::objects::string;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::heap_object::{HeapObject, is_map_heap_object};
use crate::src::objects::map::Map;
use crate::src::objects::string::{ExternalString, ExternalTwoByteString};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::objects::tagged_impl::print;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::read_file_io_file;
use crate::src::utils::version::Version;
use crate::test_::unittests::copies::lib::algorithm::copy_str;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_log_all_test, get_type_id_log_external_interpreted_frames_native_stack_test,
    get_type_id_log_external_log_event_listener_inner_function_test, get_type_id_log_external_log_event_listener_test,
    get_type_id_log_function_events_test, get_type_id_log_interpreted_frames_native_stack_test,
    get_type_id_log_interpreted_frames_native_stack_with_serialization_test, get_type_id_log_maps_code_test,
    get_type_id_log_maps_test, get_type_id_log_test, get_type_id_log_timer_test,
    get_type_id_test_with_isolate_with_isolate_scope_mixin,
};
use crate::test_::unittests::test_utils::{
    FakeCodeEventLogger, WithDefaultPlatformMixinVtable,
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl LogTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const LOG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).log, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).prof, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).log_code, true);
        FlagValue::<*const i8>::set(&raw mut (*V8_FLAGS.p()).logfile, *LOG_TO_TEMPORARY_FILE.p());
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).logfile_per_isolate, false);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTestVtable {
    pub destroy: unsafe fn(*mut LogTest),
    pub delete: unsafe fn(*mut LogTest),
    pub set_up: unsafe fn(*mut LogTest),
    pub tear_down: unsafe fn(*mut LogTest),
    pub test_body: unsafe fn(*mut LogTest),
    pub setup: unsafe fn(*mut LogTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_TEST_VTABLE: rt::Const<(rt::VTable<LogTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogTestVtable {
        destroy: LogTest::destroy,
        delete: |p0| unsafe {
            LogTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn split(ret: *mut VectorStringAllocator, s: *const basic_string<i8>, delimiter: i8) {
    *ret = VectorStringAllocator::new();
    let _result = rt::guard(ret);
    rt::object!(basic_string<i8>, line = <basic_string<i8>>::construct());
    rt::object!(stream = basic_istringstream::construct(s, ios_base::IN));
    while basic_ios::to_bool(rt::virtual_base_const::<basic_istream, basic_ios>(
        getline_with_dlm(stream as *mut basic_istream, line, delimiter),
        -3,
    )) {
        VectorStringAllocator::push_back_string_basic_string_2(ret, line);
    }
    core::mem::forget(_result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedLoggerInitializer {
    pub temp_file: *mut IOFILE,
    pub isolate: *mut Isolate,
    pub isolate_scope: IsolateScope,
    pub scope: HandleScope,
    pub env: Local<Context>,
    pub raw_log: basic_string<i8>,
    pub log: VectorStringAllocator,
}

impl ScopedLoggerInitializer {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).temp_file = std::ptr::null_mut::<IOFILE>();
        (*this).isolate = isolate;
        (*this).isolate_scope = IsolateScope::new(isolate);
        (*this).scope = HandleScope::new(isolate);
        (*this).env = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        <basic_string<i8>>::construct(&raw mut (*this).raw_log);
        (*this).log = VectorStringAllocator::new();
        Context::enter(Local::<Context>::arrow(&raw const (*this).env));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Context::exit(Local::<Context>::arrow(&raw const (*this).env));
        let log_file = V8FileLogger::tear_down_and_get_log_file(Self::v8_file_logger(this));
        if !log_file.is_null() {
            fclose(log_file);
        }
        VectorStringAllocator::destroy_2(&raw mut (*this).log);
        <basic_string<i8>>::destroy(&raw mut (*this).raw_log);
        HandleScope::destroy(&raw mut (*this).scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
    }

    #[inline]
    pub unsafe fn env(this: *mut Self) -> *mut Local<Context> { &raw mut (*this).env }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn i_isolate(this: *mut Self) -> *mut isolate::Isolate { Self::isolate(this) as *mut isolate::Isolate }

    #[inline]
    pub unsafe fn v8_file_logger(this: *mut Self) -> *mut V8FileLogger {
        isolate::Isolate::v8_file_logger(Self::i_isolate(this))
    }

    #[inline]
    pub unsafe fn logger(this: *mut Self) -> *mut Logger { isolate::Isolate::logger(Self::i_isolate(this)) }

    #[inline]
    pub unsafe fn print_log(this: *mut Self) {
        rt::object!(os = StdoutStream::construct());
        basic_ostream::shl(print_string(os as *mut basic_ostream, &raw const (*this).raw_log), Some(flush));
    }

    #[inline]
    pub unsafe fn stop_logging(this: *mut Self) {
        let mut exists = false;
        {
            rt::temp!(t, basic_string<i8>);
            read_file_io_file(t.p(), Self::stop_logging_get_temp_file(this), &raw mut exists, true);
            <basic_string<i8>>::assign_move(&raw mut (*this).raw_log, t.live());
        }
        {
            rt::temp!(t, VectorStringAllocator);
            split(t.p(), &raw const (*this).raw_log, b'\n' as i8);
            VectorStringAllocator::assign_move_move(&raw mut (*this).log, t.live());
        }
        check!(exists, c"exists");
    }

    /// Searches |log| for a line which contains all the strings in |search_terms|
    /// as substrings, starting from the index |start|, and returns the index of
    /// the found line. Returns std::string::npos if no line is found.
    #[inline]
    pub unsafe fn index_of_line(this: *mut Self, search_terms: *const VectorStringAllocator, start: usize) -> usize {
        let mut i = start;
        while i < VectorStringAllocator::size(&raw const (*this).log) {
            let line = VectorStringAllocator::at(&raw mut (*this).log, i) as *const basic_string<i8>;
            let mut all_terms_found = true;
            for term in rt::each(
                VectorStringAllocator::begin_const(search_terms).__i,
                VectorStringAllocator::end_const(search_terms).__i,
            ) {
                all_terms_found &= <basic_string<i8>>::find(line, term, 0) != usize::MAX;
            }
            if all_terms_found {
                return i;
            }
            i += 1;
        }
        usize::MAX
    }

    #[inline]
    pub unsafe fn contains_line(this: *mut Self, search_terms: *const VectorStringAllocator, start: usize) -> bool {
        Self::index_of_line(this, search_terms, start) != usize::MAX
    }

    /// Calls index_of_line for each set of substring terms in
    /// |all_line_search_terms|, in order. Returns true if they're all found.
    #[inline]
    pub unsafe fn contains_lines_in_order(
        this: *mut Self,
        all_line_search_terms: *const VectorStringVectorAllocator,
        mut start: usize,
    ) -> bool {
        check_gt_3!(VectorStringAllocator::size(&raw const (*this).log), 0, c"log_.size() > 0");
        for search_terms in rt::each(
            VectorStringVectorAllocator::begin_const(all_line_search_terms).__i,
            VectorStringVectorAllocator::end_const(all_line_search_terms).__i,
        ) {
            let next = Self::index_of_line(this, search_terms, start);
            if next == usize::MAX {
                let mut i: usize = 0;
                while i < VectorStringAllocator::size(search_terms) {
                    rt::printf(
                        c"%s ".as_ptr(),
                        rt::va!(<basic_string<i8>>::c_str(VectorStringAllocator::index_const(search_terms, i))),
                    );
                    i += 1;
                }
                rt::printf(c" -- mismatch\n".as_ptr(), rt::va!());
                rt::printf(c"Log contents:\n".as_ptr(), rt::va!());
                let mut i = start;
                while i < VectorStringAllocator::size(&raw const (*this).log) {
                    rt::printf(
                        c"%s\n".as_ptr(),
                        rt::va!(<basic_string<i8>>::c_str(VectorStringAllocator::at(&raw mut (*this).log, start))),
                    );
                    i += 1;
                }
                return false;
            }
            start = next + 1; // Skip the found line.
        }
        true
    }

    #[inline]
    pub unsafe fn extract_log_addresses(
        ret: *mut UnorderedSetUsize,
        this: *mut Self,
        search_term: *mut basic_string<i8>,
        address_column: usize,
        allow_duplicates: bool,
    ) {
        check_gt_3!(VectorStringAllocator::size(&raw const (*this).log), 0, c"log_.size() > 0");
        // Map addresses of Maps to log_lines.
        rt::scoped!(UnorderedMapStringBasicStringUsize, map = UnorderedMapStringBasicStringUsize::new());
        let mut current: usize = 0;
        loop {
            {
                rt::temp!(t, [basic_string<i8>; 1]);
                rt::temp!(t_2, VectorStringAllocator);
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    t_2.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            <basic_string<i8>>::construct_copy(t.p() as *mut basic_string<i8>, search_term);
                            t.live()
                        } as *const basic_string<i8>,
                        __size: 1,
                    },
                );
                current = Self::index_of_line(this, t_2.live(), current);
            }
            if current == usize::MAX {
                break;
            }
            rt::object!(
                basic_string<i8>,
                current_line =
                    <basic_string<i8>>::construct_copy(VectorStringAllocator::at(&raw mut (*this).log, current))
            );
            rt::object!(VectorStringAllocator, columns = split(current_line, b',' as i8));
            current += 1; // Skip the found line.
            // TODO(crbug.com/v8/8084): These two continue lines should really be
            // errors. But on Windows the log is sometimes mysteriously cut off at the
            // end. If the cut-off point happens to fall in the address field, the
            // conditions will be triggered.
            if address_column >= VectorStringAllocator::size(columns) {
                continue;
            }
            let address = strtoull(
                <basic_string<i8>>::c_str(VectorStringAllocator::at(columns, address_column)),
                std::ptr::null_mut::<*mut i8>(),
                16,
            ) as usize;
            if address == 0 {
                continue;
            }
            if !allow_duplicates {
                let match_ = UnorderedMapStringBasicStringUsize::find_usize(&raw mut map, &raw const address);
                // Ignore same address but different log line.
                if !eq::<usize, basic_string<i8>>(match_, UnorderedMapStringBasicStringUsize::end(&raw mut map))
                    && <basic_string<i8>>::compare(&raw const (*match_.arrow()).second, current_line) == 0
                {
                    for i in 0..current {
                        rt::printf(
                            c"%s\n".as_ptr(),
                            rt::va!(<basic_string<i8>>::c_str(VectorStringAllocator::at(&raw mut (*this).log, i))),
                        );
                    }
                    rt::printf(c"%zu\n".as_ptr(), rt::va!(current));
                    v8_fatal(
                        c"%s, ... %p apperead twice:\n    %s".as_ptr(),
                        rt::va!(
                            <basic_string<i8>>::c_str(search_term),
                            address as *mut rt::c_void,
                            <basic_string<i8>>::c_str(current_line)
                        ),
                    );
                }
            }
            {
                rt::temp!(t, PairUsizeConstString);
                PairUsizeConstString::construct_with_u1_ref_2::<0>(t.p(), address, current_line);
                UnorderedMapStringBasicStringUsize::insert_move_usize(&raw mut map, t.live());
            }
        }
        // Extract all keys.
        *ret = UnorderedSetUsize::new();
        let _result = rt::guard(ret);
        let mut begin = UnorderedMapStringBasicStringUsize::begin(&raw mut map);
        let end = UnorderedMapStringBasicStringUsize::end(&raw mut map);
        while !eq::<usize, basic_string<i8>>(begin, end) {
            {
                rt::object!(key_value = PairUsizeConstString::construct_copy_pair_2(begin.deref()));
                UnorderedSetUsize::insert_x(ret, &raw const (*key_value).first);
            }
            __hash_map_iterator::<HashIteratorUsizeHashValueTypeHashNodePtr>::inc(&raw mut begin);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn log_code_objects(this: *mut Self) { V8FileLogger::log_code_objects(Self::v8_file_logger(this)); }

    #[inline]
    pub unsafe fn log_compiled_functions(this: *mut Self) {
        V8FileLogger::log_compiled_functions(Self::v8_file_logger(this), true);
    }

    #[inline]
    pub unsafe fn stop_logging_get_temp_file(this: *mut Self) -> *mut IOFILE {
        (*this).temp_file = V8FileLogger::tear_down_and_get_log_file(Self::v8_file_logger(this));
        check_2!((*this).temp_file, c"temp_file_");
        rewind((*this).temp_file);
        (*this).temp_file
    }
}

impl rt::Destroy for ScopedLoggerInitializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedLoggerInitializer) { ScopedLoggerInitializer::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeEventHandler {
    pub base: CodeEventHandler,
    pub event_log: VectorStringAllocator,
    pub isolate: *mut Isolate,
}

impl TestCodeEventHandler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TEST_CODE_EVENT_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        VectorStringAllocator::destroy_2(&raw mut (*this).event_log);
        CodeEventHandler::destroy(this as *mut CodeEventHandler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        CodeEventHandler::construct(this as *mut CodeEventHandler, isolate);
        (*this).base.vptr = &raw const TEST_CODE_EVENT_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        (*this).event_log = VectorStringAllocator::new();
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn count_lines(this: *mut Self, prefix: *mut basic_string<i8>, suffix: *mut basic_string<i8>) -> usize {
        if VectorStringAllocator::empty(&raw const (*this).event_log) {
            return 0;
        }
        let mut match_: usize = 0;
        for line in rt::each(
            VectorStringAllocator::begin(&raw mut (*this).event_log).__i,
            VectorStringAllocator::end(&raw mut (*this).event_log).__i,
        ) {
            let prefix_pos = <basic_string<i8>>::find(line, prefix, 0);
            if prefix_pos == usize::MAX {
                continue;
            }
            let suffix_pos = <basic_string<i8>>::rfind(line, suffix, usize::MAX);
            if suffix_pos == usize::MAX {
                continue;
            }
            if suffix_pos != <basic_string<i8>>::length(line).wrapping_sub(<basic_string<i8>>::length(suffix)) {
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
    pub unsafe fn handle(this: *mut Self, code_event: *mut CodeEvent) {
        rt::object!(
            basic_string<i8>,
            log_line = <basic_string<i8>>::construct_with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))
        );
        <basic_string<i8>>::add_assign_2(
            log_line,
            CodeEvent::get_code_event_type_name(CodeEvent::get_code_type(code_event)),
        );
        <basic_string<i8>>::add_assign_2(log_line, c" ".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            Self::format_name(t.p(), this, code_event);
            <basic_string<i8>>::add_assign(log_line, t.live());
        }
        VectorStringAllocator::push_back_string_basic_string_2(&raw mut (*this).event_log, log_line);
    }

    #[inline]
    pub unsafe fn format_name(ret: *mut basic_string<i8>, this: *mut Self, code_event: *mut CodeEvent) {
        <basic_string<i8>>::construct_with_s(ret, CodeEvent::get_comment(code_event), rt::zeroed!(allocator<i8>));
        let _name = rt::guard(ret);
        if <basic_string<i8>>::empty(ret) {
            let function_name = CodeEvent::get_function_name(code_event);
            let buffer_size =
                String::utf8_length(Local::<String>::arrow(&raw const function_name), (*this).isolate).wrapping_add(1);
            rt::object!(
                basic_string<i8>,
                buffer = <basic_string<i8>>::construct_with_n(buffer_size, 0, rt::zeroed!(allocator<i8>))
            );
            String::write_utf8(
                Local::<String>::arrow(&raw const function_name),
                (*this).isolate,
                <basic_string<i8>>::index_mut(buffer, 0),
                buffer_size,
                WriteFlags::NULL_TERMINATE as i32,
                std::ptr::null_mut::<usize>(),
            );
            // Sanitize name, removing unwanted \0 resulted from write_utf8
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    <basic_string<i8>>::c_str(buffer),
                    rt::zeroed!(allocator<i8>),
                );
                <basic_string<i8>>::assign_move(ret, t.live());
            }
        }
        core::mem::forget(_name);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeEventHandlerVtable {
    pub destroy: unsafe fn(*mut TestCodeEventHandler),
    pub delete: unsafe fn(*mut TestCodeEventHandler),
    pub handle: unsafe fn(*mut TestCodeEventHandler, *mut CodeEvent),
}

impl rt::Destroy for TestCodeEventHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestCodeEventHandler) { TestCodeEventHandler::destroy(this) }
}

pub static TEST_CODE_EVENT_HANDLER_VTABLE: rt::Const<(rt::VTable<TestCodeEventHandlerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestCodeEventHandlerVtable {
            destroy: TestCodeEventHandler::destroy,
            delete: |p0| unsafe {
                TestCodeEventHandler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            handle: TestCodeEventHandler::handle,
        },
    },));

// Test for issue http://crbug.com/23768 in Chromium.
// Heap can contain scripts with already disposed external sources.
// We need to verify that log_compiled_functions doesn't crash on them.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleExternalString {
    pub base: ExternalStringResource,
    pub utf_source: UniqueArray<u16>,
}

impl SimpleExternalString {
    #[inline]
    pub unsafe fn construct(this: *mut Self, source: *const i8) {
        *(this as *mut ExternalStringResource) = ExternalStringResource::new();
        (*this).base.base.vptr = &raw const SIMPLE_EXTERNAL_STRING_VTABLE.0.0.slots as *const rt::Table;
        (*this).utf_source = <UniqueArray<u16>>::new();
        let len: usize = rt::strlen(source);
        {
            rt::temp!(t, UniqueArray<u16>);
            <UniqueArray<u16>>::new_for_overwrite(t.p(), len);
            <UniqueArray<u16>>::assign(&raw mut (*this).utf_source, t.live());
        }
        copy_str(source, source.add(len), <UniqueArray<u16>>::data(&raw const (*this).utf_source));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const SIMPLE_EXTERNAL_STRING_VTABLE.0.0.slots as *const rt::Table;
        <UniqueArray<u16>>::destroy(&raw mut (*this).utf_source);
        ExternalStringResource::destroy(this as *mut ExternalStringResource);
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { <UniqueArray<u16>>::size(&raw const (*this).utf_source) }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { <UniqueArray<u16>>::begin(&raw const (*this).utf_source) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleExternalStringVtable {
    pub destroy: unsafe fn(*mut SimpleExternalString),
    pub delete: unsafe fn(*mut SimpleExternalString),
    pub is_cacheable: unsafe fn(*const SimpleExternalString) -> bool,
    pub unaccount: unsafe fn(*mut SimpleExternalString, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const SimpleExternalString) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const SimpleExternalString, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut SimpleExternalString),
    pub lock: unsafe fn(*const SimpleExternalString),
    pub unlock: unsafe fn(*const SimpleExternalString),
    pub data: unsafe fn(*const SimpleExternalString) -> *const u16,
    pub length: unsafe fn(*const SimpleExternalString) -> usize,
}

impl rt::Destroy for SimpleExternalString {
    #[inline(always)]
    unsafe fn destroy(this: *mut SimpleExternalString) { SimpleExternalString::destroy(this) }
}

pub static SIMPLE_EXTERNAL_STRING_VTABLE: rt::Const<(rt::VTable<SimpleExternalStringVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimpleExternalStringVtable {
            destroy: SimpleExternalString::destroy,
            delete: |p0| unsafe {
                SimpleExternalString::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: |p0| unsafe {
                ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase)
            },
            unaccount: |p0, p1| unsafe {
                ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
            },
            estimate_memory_usage: |p0| unsafe {
                ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
            },
            dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
            lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
            unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
            data: SimpleExternalString::data,
            length: SimpleExternalString::length,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithIsolateIssue23768Test {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl TestWithIsolateIssue23768Test {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let env = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::enter(Local::<Context>::arrow(&raw const env));
        rt::object!(source_ext_str = SimpleExternalString::construct(c"(function ext() {})();".as_ptr()));
        let source = MaybeLocal::<String>::to_local_checked(&mut String::new_external_two_byte(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            source_ext_str as *mut ExternalStringResource,
        ));
        // Script needs to have a name in order to trigger init_line_ends execution.
        let origin = String::new_from_utf8_literal_with_type::<17, 17>(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            rt::literal(b"issue-23768-test\0"),
            NewStringType::Normal,
        );
        let evil_script = WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::compile_with_origin(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            source,
            origin,
            false,
        );
        check!(!evil_script.base.base.is_empty(), c"!evil_script.IsEmpty()");
        check!(
            !Script::run(Local::<Script>::arrow(&raw const evil_script), env).is_empty(),
            c"!evil_script->Run(env).IsEmpty()"
        );
        let i_source = DirectHandle::<ExternalTwoByteString>::with_object(cast::<Tagged<string::String>, Tagged<ExternalTwoByteString>, ExternalTwoByteString, string::String>(Utils::open_direct_handle_string(Local::<String>::deref(&raw const source)).deref()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        // This situation can happen if source was an external string disposed
        // by its owner.
        ExternalString::release_resource_for_testing(i_source.arrow().arrow().arrow() as *mut ExternalString, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        // Must not crash.
        V8FileLogger::log_compiled_functions(
            isolate::Isolate::v8_file_logger(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            true,
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTestWithIsolateIssue23768Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"TestWithIsolate".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Issue23768".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/logging/log-unittest.cc".as_ptr(), 316),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/logging/log-unittest.cc".as_ptr(), 316),
            UniquePtrTestWithIsolateIssue23768Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TestWithIsolateIssue23768Test>>(
                    TestFactoryImplVtable::<TestWithIsolateIssue23768Test>::new_test_with_isolate_issue23768_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithIsolateIssue23768Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const TEST_WITH_ISOLATE_ISSUE23768_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithIsolateIssue23768TestVtable {
    pub destroy: unsafe fn(*mut TestWithIsolateIssue23768Test),
    pub delete: unsafe fn(*mut TestWithIsolateIssue23768Test),
    pub set_up: unsafe fn(*mut TestWithIsolateIssue23768Test),
    pub tear_down: unsafe fn(*mut TestWithIsolateIssue23768Test),
    pub test_body: unsafe fn(*mut TestWithIsolateIssue23768Test),
    pub setup: unsafe fn(*mut TestWithIsolateIssue23768Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_ISOLATE_ISSUE23768_TEST_VTABLE: rt::Const<(rt::VTable<TestWithIsolateIssue23768TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithIsolateIssue23768TestVtable {
            destroy: TestWithIsolateIssue23768Test::destroy,
            delete: |p0| unsafe {
                TestWithIsolateIssue23768Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TestWithIsolateIssue23768Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn obj_method1(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTestLogCallbacksTest {
    pub base: LogTest,
}

impl LogTestLogCallbacksTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(
                logger = ScopedLoggerInitializer::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            let obj = Local::<FunctionTemplate>::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), FunctionTemplate::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), None, Local::<Data>::new(), Local::<Signature>::new(), 0, ConstructorBehavior::Allow, SideEffectType::HasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0));
            FunctionTemplate::set_class_name(Local::<FunctionTemplate>::arrow(&raw const obj), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"Obj".as_ptr()));
            let proto = FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(&raw const obj));
            let signature = Signature::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), obj);
            Template::set(Local::<ObjectTemplate>::arrow(&raw const proto) as *mut Template, Local::<Name>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"method1".as_ptr())), Local::<Data>::from_local_function_template(FunctionTemplate::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Some(obj_method1), Local::<Data>::from_local_value(Local::<Value>::new()), signature, 0, ConstructorBehavior::Allow, SideEffectType::HasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0)), DONT_DELETE);
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(ScopedLoggerInitializer::env(logger)))),
                *ScopedLoggerInitializer::env(logger),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"Obj".as_ptr(),
                )),
                Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
                    &mut FunctionTemplate::get_function(
                        Local::<FunctionTemplate>::arrow(&raw const obj),
                        *ScopedLoggerInitializer::env(logger),
                    ),
                )),
            ));
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"Obj.prototype.method1.toString();".as_ptr(),
            );
            ScopedLoggerInitializer::log_compiled_functions(logger);
            ScopedLoggerInitializer::stop_logging(logger);
            let obj_method1_entry: usize = rt::fn_address(obj_method1 as unsafe fn(*const FunctionCallbackInfo<Value>));
            rt::local!(suffix_buffer, array<i8, 100>);
            sn_print_f(
                <span<i8>>::from_array::<array<i8, 100>, 100>(suffix_buffer),
                c",0x%lx,1,method1".as_ptr(),
                rt::va!(obj_method1_entry),
            );
            rt::check!(
                !{
                    rt::temp!(t, [basic_string<i8>; 2]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    c"code-creation,Callback,-2,".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    array::<i8, 100>::data(suffix_buffer),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    !ScopedLoggerInitializer::contains_line(logger, t_2.live(), 0)
                },
                v8_fatal,
                c"logger.ContainsLine( {\"code-creation,Callback,-2,\", std::string(suffix_buffer.data())})"
            );
        }
    }
}

pub static LOG_TEST_LOG_CALLBACKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_log_test_log_callbacks_test_test_info() {
    *LOG_TEST_LOG_CALLBACKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLogTestLogCallbacksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LogTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LogCallbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_log_test(),
            SuiteApiResolver::<LogTest>::get_set_up_case_or_suite_log_test(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                346,
            ),
            SuiteApiResolver::<LogTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                346,
            ),
            UniquePtrLogTestLogCallbacksTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<LogTestLogCallbacksTest>>(TestFactoryImplVtable::<
                        LogTestLogCallbacksTest,
                    >::new_log_test_log_callbacks_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogTestLogCallbacksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogTest::construct(this as *mut LogTest);
        *(this as *mut *const rt::Table) = &raw const LOG_TEST_LOG_CALLBACKS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LogTest::destroy(this as *mut LogTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTestLogCallbacksTestVtable {
    pub destroy: unsafe fn(*mut LogTestLogCallbacksTest),
    pub delete: unsafe fn(*mut LogTestLogCallbacksTest),
    pub set_up: unsafe fn(*mut LogTestLogCallbacksTest),
    pub tear_down: unsafe fn(*mut LogTestLogCallbacksTest),
    pub test_body: unsafe fn(*mut LogTestLogCallbacksTest),
    pub setup: unsafe fn(*mut LogTestLogCallbacksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_TEST_LOG_CALLBACKS_TEST_VTABLE: rt::Const<(rt::VTable<LogTestLogCallbacksTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LogTestLogCallbacksTestVtable {
            destroy: LogTestLogCallbacksTest::destroy,
            delete: |p0| unsafe {
                LogTestLogCallbacksTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LogTestLogCallbacksTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn prop1_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    prop1_getter(rt::same_bytes(p0), p1)
}

pub unsafe fn prop1_getter(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {}

pub unsafe fn prop1_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
    prop1_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn prop1_setter(property: Local<Name>, value: Local<Value>, info: *const PropertyCallbackInfo<Boolean>) {}

pub unsafe fn prop2_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    prop2_getter(rt::same_bytes(p0), p1)
}

pub unsafe fn prop2_getter(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTestLogAccessorCallbacksTest {
    pub base: LogTest,
}

impl LogTestLogAccessorCallbacksTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(
                logger = ScopedLoggerInitializer::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            let obj = Local::<FunctionTemplate>::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), FunctionTemplate::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), None, Local::<Data>::new(), Local::<Signature>::new(), 0, ConstructorBehavior::Allow, SideEffectType::HasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0));
            FunctionTemplate::set_class_name(Local::<FunctionTemplate>::arrow(&raw const obj), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"Obj".as_ptr()));
            let inst = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const obj));
            Template::set_native_data_property(
                Local::<ObjectTemplate>::arrow(&raw const inst) as *mut Template,
                Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"prop1".as_ptr(),
                )),
                Some(prop1_getter_plain),
                Some(prop1_setter_plain),
                Local::<Data>::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect,
            );
            Template::set_native_data_property(
                Local::<ObjectTemplate>::arrow(&raw const inst) as *mut Template,
                Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"prop2".as_ptr(),
                )),
                Some(prop2_getter_plain),
                None,
                Local::<Data>::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect,
            );
            V8FileLogger::log_accessor_callbacks(ScopedLoggerInitializer::v8_file_logger(logger));
            ScopedLoggerInitializer::stop_logging(logger);
            let prop1_getter_entry: usize =
                rt::fn_address(prop1_getter_plain as unsafe fn(usize, *const PropertyCallbackInfo<Value>));
            rt::local!(prop1_getter_record, array<i8, 100>);
            sn_print_f(
                <span<i8>>::from_array::<array<i8, 100>, 100>(prop1_getter_record),
                c",0x%lx,1,get prop1".as_ptr(),
                rt::va!(prop1_getter_entry),
            );
            rt::check!(
                !{
                    rt::temp!(t, [basic_string<i8>; 2]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    c"code-creation,Callback,-2,".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    array::<i8, 100>::data(prop1_getter_record),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    !ScopedLoggerInitializer::contains_line(logger, t_2.live(), 0)
                },
                v8_fatal,
                c"logger.ContainsLine({\"code-creation,Callback,-2,\", std::string(prop1_getter_record.data())})"
            );
            let prop1_setter_entry: usize =
                rt::fn_address(prop1_setter_plain as unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>));
            rt::local!(prop1_setter_record, array<i8, 100>);
            sn_print_f(
                <span<i8>>::from_array::<array<i8, 100>, 100>(prop1_setter_record),
                c",0x%lx,1,set prop1".as_ptr(),
                rt::va!(prop1_setter_entry),
            );
            rt::check!(
                !{
                    rt::temp!(t, [basic_string<i8>; 2]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    c"code-creation,Callback,-2,".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    array::<i8, 100>::data(prop1_setter_record),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    !ScopedLoggerInitializer::contains_line(logger, t_2.live(), 0)
                },
                v8_fatal,
                c"logger.ContainsLine({\"code-creation,Callback,-2,\", std::string(prop1_setter_record.data())})"
            );
            let prop2_getter_entry: usize =
                rt::fn_address(prop2_getter_plain as unsafe fn(usize, *const PropertyCallbackInfo<Value>));
            rt::local!(prop2_getter_record, array<i8, 100>);
            sn_print_f(
                <span<i8>>::from_array::<array<i8, 100>, 100>(prop2_getter_record),
                c",0x%lx,1,get prop2".as_ptr(),
                rt::va!(prop2_getter_entry),
            );
            rt::check!(
                !{
                    rt::temp!(t, [basic_string<i8>; 2]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    c"code-creation,Callback,-2,".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    array::<i8, 100>::data(prop2_getter_record),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    !ScopedLoggerInitializer::contains_line(logger, t_2.live(), 0)
                },
                v8_fatal,
                c"logger.ContainsLine({\"code-creation,Callback,-2,\", std::string(prop2_getter_record.data())})"
            );
        }
    }
}

pub static LOG_TEST_LOG_ACCESSOR_CALLBACKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_log_test_log_accessor_callbacks_test_test_info() {
    *LOG_TEST_LOG_ACCESSOR_CALLBACKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLogTestLogAccessorCallbacksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LogTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LogAccessorCallbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_log_test(),
            SuiteApiResolver::<LogTest>::get_set_up_case_or_suite_log_test(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                392,
            ),
            SuiteApiResolver::<LogTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                392,
            ),
            UniquePtrLogTestLogAccessorCallbacksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LogTestLogAccessorCallbacksTest>>(
                    TestFactoryImplVtable::<LogTestLogAccessorCallbacksTest>::new_log_test_log_accessor_callbacks_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogTestLogAccessorCallbacksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogTest::construct(this as *mut LogTest);
        *(this as *mut *const rt::Table) =
            &raw const LOG_TEST_LOG_ACCESSOR_CALLBACKS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LogTest::destroy(this as *mut LogTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTestLogAccessorCallbacksTestVtable {
    pub destroy: unsafe fn(*mut LogTestLogAccessorCallbacksTest),
    pub delete: unsafe fn(*mut LogTestLogAccessorCallbacksTest),
    pub set_up: unsafe fn(*mut LogTestLogAccessorCallbacksTest),
    pub tear_down: unsafe fn(*mut LogTestLogAccessorCallbacksTest),
    pub test_body: unsafe fn(*mut LogTestLogAccessorCallbacksTest),
    pub setup: unsafe fn(*mut LogTestLogAccessorCallbacksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_TEST_LOG_ACCESSOR_CALLBACKS_TEST_VTABLE: rt::Const<
    (rt::VTable<LogTestLogAccessorCallbacksTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogTestLogAccessorCallbacksTestVtable {
        destroy: LogTestLogAccessorCallbacksTest::destroy,
        delete: |p0| unsafe {
            LogTestLogAccessorCallbacksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LogTestLogAccessorCallbacksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTestLogVersionTest {
    pub base: LogTest,
}

impl LogTestLogVersionTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(
                logger = ScopedLoggerInitializer::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            ScopedLoggerInitializer::stop_logging(logger);
            rt::local!(line_buffer, array<i8, 100>);
            sn_print_f(
                <span<i8>>::from_array::<array<i8, 100>, 100>(line_buffer),
                c"%d,%d,%d,%d,%d".as_ptr(),
                rt::va!(
                    Version::get_major(),
                    Version::get_minor(),
                    Version::get_build(),
                    Version::get_patch(),
                    Version::is_candidate() as i32
                ),
            );
            rt::check!(
                !{
                    rt::temp!(t, [basic_string<i8>; 2]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    c"v8-version,".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    array::<i8, 100>::data(line_buffer),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    !ScopedLoggerInitializer::contains_line(logger, t_2.live(), 0)
                },
                v8_fatal,
                c"logger.ContainsLine({\"v8-version,\", std::string(line_buffer.data())})"
            );
        }
    }
}

pub static LOG_TEST_LOG_VERSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_log_test_log_version_test_test_info() {
    *LOG_TEST_LOG_VERSION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLogTestLogVersionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LogTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LogVersion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_log_test(),
            SuiteApiResolver::<LogTest>::get_set_up_case_or_suite_log_test(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                439,
            ),
            SuiteApiResolver::<LogTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                439,
            ),
            UniquePtrLogTestLogVersionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LogTestLogVersionTest>>(TestFactoryImplVtable::<
                    LogTestLogVersionTest,
                >::new_log_test_log_version_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogTestLogVersionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogTest::construct(this as *mut LogTest);
        *(this as *mut *const rt::Table) = &raw const LOG_TEST_LOG_VERSION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LogTest::destroy(this as *mut LogTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTestLogVersionTestVtable {
    pub destroy: unsafe fn(*mut LogTestLogVersionTest),
    pub delete: unsafe fn(*mut LogTestLogVersionTest),
    pub set_up: unsafe fn(*mut LogTestLogVersionTest),
    pub tear_down: unsafe fn(*mut LogTestLogVersionTest),
    pub test_body: unsafe fn(*mut LogTestLogVersionTest),
    pub setup: unsafe fn(*mut LogTestLogVersionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_TEST_LOG_VERSION_TEST_VTABLE: rt::Const<(rt::VTable<LogTestLogVersionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LogTestLogVersionTestVtable {
            destroy: LogTestLogVersionTest::destroy,
            delete: |p0| unsafe {
                LogTestLogVersionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LogTestLogVersionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

/// https://crbug.com/539892
/// CodeCreateEvents with really large names should not crash.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTestIssue539892Test {
    pub base: LogTest,
}

impl LogTestIssue539892Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            code_event_logger = FakeCodeEventLogger::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        {
            rt::object!(
                logger = ScopedLoggerInitializer::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            Logger::add_listener(ScopedLoggerInitializer::logger(logger), &raw mut (*code_event_logger).base.base);
            // Function with a really large name.
            let source_text: *const i8 = c"(function baaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac(){})();".as_ptr();
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                source_text,
            );
            // Must not crash.
            ScopedLoggerInitializer::log_compiled_functions(logger);
            Logger::remove_listener(ScopedLoggerInitializer::logger(logger), &raw mut (*code_event_logger).base.base);
        }
    }
}

pub static LOG_TEST_ISSUE539892_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_log_test_issue539892_test_test_info() {
    *LOG_TEST_ISSUE539892_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLogTestIssue539892Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LogTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Issue539892".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_log_test(),
            SuiteApiResolver::<LogTest>::get_set_up_case_or_suite_log_test(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                455,
            ),
            SuiteApiResolver::<LogTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                455,
            ),
            UniquePtrLogTestIssue539892Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LogTestIssue539892Test>>(TestFactoryImplVtable::<
                    LogTestIssue539892Test,
                >::new_log_test_issue539892_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogTestIssue539892Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogTest::construct(this as *mut LogTest);
        *(this as *mut *const rt::Table) = &raw const LOG_TEST_ISSUE539892_TEST_VTABLE.0.0.slots as *const rt::Table;
        // https://crbug.com/539892
        // CodeCreateEvents with really large names should not crash.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LogTest::destroy(this as *mut LogTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTestIssue539892TestVtable {
    pub destroy: unsafe fn(*mut LogTestIssue539892Test),
    pub delete: unsafe fn(*mut LogTestIssue539892Test),
    pub set_up: unsafe fn(*mut LogTestIssue539892Test),
    pub tear_down: unsafe fn(*mut LogTestIssue539892Test),
    pub test_body: unsafe fn(*mut LogTestIssue539892Test),
    pub setup: unsafe fn(*mut LogTestIssue539892Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_TEST_ISSUE539892_TEST_VTABLE: rt::Const<(rt::VTable<LogTestIssue539892TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LogTestIssue539892TestVtable {
            destroy: LogTestIssue539892Test::destroy,
            delete: |p0| unsafe {
                LogTestIssue539892Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LogTestIssue539892Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogAllTest {
    pub base: LogTest,
}

impl LogAllTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogTest::construct(this as *mut LogTest);
        *(this as *mut *const rt::Table) = &raw const LOG_ALL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LogTest::destroy(this as *mut LogTest); }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).log_all, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).log_deopt, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).turbo_inlining, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).log_timer_events, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        LogTest::set_up_test_suite();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogAllTestVtable {
    pub destroy: unsafe fn(*mut LogAllTest),
    pub delete: unsafe fn(*mut LogAllTest),
    pub set_up: unsafe fn(*mut LogAllTest),
    pub tear_down: unsafe fn(*mut LogAllTest),
    pub test_body: unsafe fn(*mut LogAllTest),
    pub setup: unsafe fn(*mut LogAllTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_ALL_TEST_VTABLE: rt::Const<(rt::VTable<LogAllTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogAllTestVtable {
        destroy: LogAllTest::destroy,
        delete: |p0| unsafe {
            LogAllTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogAllTestLogAllTest {
    pub base: LogAllTest,
}

impl LogAllTestLogAllTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(
                logger = ScopedLoggerInitializer::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            let source_text: *const i8 = c"\n        function testAddFn(a,b) {\n          return a + b\n        };\n        let result;\n\n        // Warm up the ICs.\n        %PrepareFunctionForOptimization(testAddFn);\n        for (let i = 0; i < 100000; i++) {\n          result = testAddFn(i, i);\n        };\n\n        // Enforce optimization.\n        %OptimizeFunctionOnNextCall(testAddFn);\n        result = testAddFn(1, 1);\n\n        // Cause deopt.\n        testAddFn('1', 1)\n        for (let i = 0; i < 100000; i++) {\n          result = testAddFn('1', i);\n        }\n      ".as_ptr();
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                source_text,
            );
            ScopedLoggerInitializer::stop_logging(logger);
            // We should find at least one code-creation even for testAddFn();
            rt::check!(
                !{
                    rt::temp!(t, [basic_string<i8>; 2]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    c"timer-event-start".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"V8.CompileCode".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    !ScopedLoggerInitializer::contains_line(logger, t_2.live(), 0)
                },
                v8_fatal,
                c"logger.ContainsLine({\"timer-event-start\", \"V8.CompileCode\"})"
            );
            rt::check!(
                !{
                    rt::temp!(t, [basic_string<i8>; 2]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    c"timer-event-end".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"V8.CompileCode".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    !ScopedLoggerInitializer::contains_line(logger, t_2.live(), 0)
                },
                v8_fatal,
                c"logger.ContainsLine({\"timer-event-end\", \"V8.CompileCode\"})"
            );
            rt::check!(
                !{
                    rt::temp!(t, [basic_string<i8>; 2]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    c"code-creation,Script".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c":1:1".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    !ScopedLoggerInitializer::contains_line(logger, t_2.live(), 0)
                },
                v8_fatal,
                c"logger.ContainsLine({\"code-creation,Script\", \":1:1\"})"
            );
            rt::check!(
                !{
                    rt::temp!(t, [basic_string<i8>; 2]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    c"code-creation,JS,".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"testAddFn".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    !ScopedLoggerInitializer::contains_line(logger, t_2.live(), 0)
                },
                v8_fatal,
                c"logger.ContainsLine({\"code-creation,JS,\", \"testAddFn\"})"
            );
            if (*V8_FLAGS.p()).turbofan.to_bool() {
                rt::check!(
                    !{
                        rt::temp!(t, [basic_string<i8>; 2]);
                        rt::temp!(t_2, VectorStringAllocator);
                        VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                            t_2.p(),
                            initializer_list::<basic_string<i8>> {
                                __begin: {
                                    let a = t.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::construct_with_s(
                                        a,
                                        c"code-deopt,".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    <basic_string<i8>>::construct_with_s(
                                        a.add(1),
                                        c"not a Smi".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                } as *const basic_string<i8>,
                                __size: 2,
                            },
                        );
                        !ScopedLoggerInitializer::contains_line(logger, t_2.live(), 0)
                    },
                    v8_fatal,
                    c"logger.ContainsLine({\"code-deopt,\", \"not a Smi\"})"
                );
                rt::check!(
                    !{
                        rt::temp!(t, [basic_string<i8>; 2]);
                        rt::temp!(t_2, VectorStringAllocator);
                        VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                            t_2.p(),
                            initializer_list::<basic_string<i8>> {
                                __begin: {
                                    let a = t.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::construct_with_s(
                                        a,
                                        c"timer-event-start".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    <basic_string<i8>>::construct_with_s(
                                        a.add(1),
                                        c"V8.DeoptimizeCode".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                } as *const basic_string<i8>,
                                __size: 2,
                            },
                        );
                        !ScopedLoggerInitializer::contains_line(logger, t_2.live(), 0)
                    },
                    v8_fatal,
                    c"logger.ContainsLine({\"timer-event-start\", \"V8.DeoptimizeCode\"})"
                );
                rt::check!(
                    !{
                        rt::temp!(t, [basic_string<i8>; 2]);
                        rt::temp!(t_2, VectorStringAllocator);
                        VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                            t_2.p(),
                            initializer_list::<basic_string<i8>> {
                                __begin: {
                                    let a = t.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::construct_with_s(
                                        a,
                                        c"timer-event-end".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    <basic_string<i8>>::construct_with_s(
                                        a.add(1),
                                        c"V8.DeoptimizeCode".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                } as *const basic_string<i8>,
                                __size: 2,
                            },
                        );
                        !ScopedLoggerInitializer::contains_line(logger, t_2.live(), 0)
                    },
                    v8_fatal,
                    c"logger.ContainsLine({\"timer-event-end\", \"V8.DeoptimizeCode\"})"
                );
            }
        }
    }
}

pub static LOG_ALL_TEST_LOG_ALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_log_all_test_log_all_test_test_info() {
    *LOG_ALL_TEST_LOG_ALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLogAllTestLogAllTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LogAllTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LogAll".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_log_all_test(),
            SuiteApiResolver::<LogAllTest>::get_set_up_case_or_suite_log_all_test(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                504,
            ),
            SuiteApiResolver::<LogAllTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                504,
            ),
            UniquePtrLogAllTestLogAllTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LogAllTestLogAllTest>>(TestFactoryImplVtable::<
                    LogAllTestLogAllTest,
                >::new_log_all_test_log_all_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogAllTestLogAllTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogAllTest::construct(this as *mut LogAllTest);
        *(this as *mut *const rt::Table) = &raw const LOG_ALL_TEST_LOG_ALL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LogAllTest::destroy(this as *mut LogAllTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogAllTestLogAllTestVtable {
    pub destroy: unsafe fn(*mut LogAllTestLogAllTest),
    pub delete: unsafe fn(*mut LogAllTestLogAllTest),
    pub set_up: unsafe fn(*mut LogAllTestLogAllTest),
    pub tear_down: unsafe fn(*mut LogAllTestLogAllTest),
    pub test_body: unsafe fn(*mut LogAllTestLogAllTest),
    pub setup: unsafe fn(*mut LogAllTestLogAllTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_ALL_TEST_LOG_ALL_TEST_VTABLE: rt::Const<(rt::VTable<LogAllTestLogAllTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LogAllTestLogAllTestVtable {
            destroy: LogAllTestLogAllTest::destroy,
            delete: |p0| unsafe {
                LogAllTestLogAllTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LogAllTestLogAllTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogInterpretedFramesNativeStackTest {
    pub base: LogTest,
}

impl LogInterpretedFramesNativeStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogTest::construct(this as *mut LogTest);
        *(this as *mut *const rt::Table) =
            &raw const LOG_INTERPRETED_FRAMES_NATIVE_STACK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LogTest::destroy(this as *mut LogTest); }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).interpreted_frames_native_stack, true);
        LogTest::set_up_test_suite();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogInterpretedFramesNativeStackTestVtable {
    pub destroy: unsafe fn(*mut LogInterpretedFramesNativeStackTest),
    pub delete: unsafe fn(*mut LogInterpretedFramesNativeStackTest),
    pub set_up: unsafe fn(*mut LogInterpretedFramesNativeStackTest),
    pub tear_down: unsafe fn(*mut LogInterpretedFramesNativeStackTest),
    pub test_body: unsafe fn(*mut LogInterpretedFramesNativeStackTest),
    pub setup: unsafe fn(*mut LogInterpretedFramesNativeStackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_INTERPRETED_FRAMES_NATIVE_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<LogInterpretedFramesNativeStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogInterpretedFramesNativeStackTestVtable {
        destroy: LogInterpretedFramesNativeStackTest::destroy,
        delete: |p0| unsafe {
            LogInterpretedFramesNativeStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest {
    pub base: LogInterpretedFramesNativeStackTest,
}

impl LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(
                logger = ScopedLoggerInitializer::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            let source_text: *const i8 = c"function testLogInterpretedFramesNativeStack(a,b) { return a + b };testLogInterpretedFramesNativeStack('1', 1);".as_ptr();
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                source_text,
            );
            ScopedLoggerInitializer::stop_logging(logger);
            rt::check!(!{
                rt::temp!(t, [basic_string<i8>; 2]);
                rt::temp!(t_3, [basic_string<i8>; 2]);
                rt::temp!(t_2, [VectorStringAllocator; 2]);
                rt::temp!(t_4, VectorStringVectorAllocator);
                VectorStringVectorAllocator::construct_from_initializer_list_vector_initializer_list(t_4.p(), initializer_list::<VectorStringAllocator> { __begin: {
                    let a = t_2.p() as *mut VectorStringAllocator;
                    let a_2 = t.p() as *mut basic_string<i8>;
                    <basic_string<i8>>::construct_with_s(a_2, c"JS".as_ptr(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::construct_with_s(a_2.add(1), c"testLogInterpretedFramesNativeStack".as_ptr(), rt::zeroed!(allocator<i8>));
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(a, initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 2 });
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(a.add(1), initializer_list::<basic_string<i8>> { __begin: {
                        let a_3 = t_3.p() as *mut basic_string<i8>;
                        <basic_string<i8>>::construct_with_s(a_3, c"JS".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::construct_with_s(a_3.add(1), c"testLogInterpretedFramesNativeStack".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    } as *const basic_string<i8>, __size: 2 });
                    t_2.live()
                } as *const VectorStringAllocator, __size: 2 });
                !ScopedLoggerInitializer::contains_lines_in_order(logger, t_4.live(), 0)
            }, v8_fatal, c"logger.ContainsLinesInOrder( {{\"JS\", \"testLogInterpretedFramesNativeStack\"}, {\"JS\", \"testLogInterpretedFramesNativeStack\"}})");
        }
    }
}

pub static LOG_INTERPRETED_FRAMES_NATIVE_STACK_TEST_LOG_INTERPRETED_FRAMES_NATIVE_STACK_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_log_interpreted_frames_native_stack_test_log_interpreted_frames_native_stack_test_test_info() {
    *LOG_INTERPRETED_FRAMES_NATIVE_STACK_TEST_LOG_INTERPRETED_FRAMES_NATIVE_STACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"LogInterpretedFramesNativeStackTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"LogInterpretedFramesNativeStack".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/logging/log-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 556);
            t_2.live()
        }, get_type_id_log_interpreted_frames_native_stack_test(), SuiteApiResolver::<LogInterpretedFramesNativeStackTest>::get_set_up_case_or_suite_log_interpreted_frames_native_stack_test(c"../../test/unittests/logging/log-unittest.cc".as_ptr(), 556), SuiteApiResolver::<LogInterpretedFramesNativeStackTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/log-unittest.cc".as_ptr(), 556), UniquePtrLogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest>>(TestFactoryImplVtable::<LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest>::new_log_interpreted_frames_native_stack_test_log_interpreted_frames_native_stack_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogInterpretedFramesNativeStackTest::construct(this as *mut LogInterpretedFramesNativeStackTest);
        *(this as *mut *const rt::Table) =
            &raw const LOG_INTERPRETED_FRAMES_NATIVE_STACK_TEST_LOG_INTERPRETED_FRAMES_NATIVE_STACK_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LogInterpretedFramesNativeStackTest::destroy(this as *mut LogInterpretedFramesNativeStackTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTestVtable {
    pub destroy: unsafe fn(*mut LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest),
    pub delete: unsafe fn(*mut LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest),
    pub set_up: unsafe fn(*mut LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest),
    pub tear_down: unsafe fn(*mut LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest),
    pub test_body: unsafe fn(*mut LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest),
    pub setup: unsafe fn(
        *mut LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_INTERPRETED_FRAMES_NATIVE_STACK_TEST_LOG_INTERPRETED_FRAMES_NATIVE_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTestVtable {
        destroy: LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest::destroy,
        delete: |p0| unsafe {
            LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogInterpretedFramesNativeStackWithSerializationTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
    pub array_buffer_allocator: UniquePtrArrayBufferAllocator,
}

impl LogInterpretedFramesNativeStackWithSerializationTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const LOG_INTERPRETED_FRAMES_NATIVE_STACK_WITH_SERIALIZATION_TEST_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrArrayBufferAllocator::destroy::<(), (), ()>(&raw mut (*this).array_buffer_allocator);
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const LOG_INTERPRETED_FRAMES_NATIVE_STACK_WITH_SERIALIZATION_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).array_buffer_allocator =
            UniquePtrArrayBufferAllocator::with_p(ArrayBufferAllocator::new_default_allocator());
    }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).log, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).prof, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).log_code, true);
        FlagValue::<*const i8>::set(&raw mut (*V8_FLAGS.p()).logfile, *LOG_TO_TEMPORARY_FILE.p());
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).logfile_per_isolate, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).interpreted_frames_native_stack, true);
    }

    #[inline]
    pub unsafe fn new_string(this: *mut Self, source: *const i8) -> Local<String> {
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            Isolate::get_current(),
            source,
            NewStringType::Normal,
            -1,
        ))
    }

    #[inline]
    pub unsafe fn array_buffer_allocator(this: *mut Self) -> *mut ArrayBufferAllocator {
        (*this).array_buffer_allocator.get()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogInterpretedFramesNativeStackWithSerializationTestVtable {
    pub destroy: unsafe fn(*mut LogInterpretedFramesNativeStackWithSerializationTest),
    pub delete: unsafe fn(*mut LogInterpretedFramesNativeStackWithSerializationTest),
    pub set_up: unsafe fn(*mut LogInterpretedFramesNativeStackWithSerializationTest),
    pub tear_down: unsafe fn(*mut LogInterpretedFramesNativeStackWithSerializationTest),
    pub test_body: unsafe fn(*mut LogInterpretedFramesNativeStackWithSerializationTest),
    pub setup:
        unsafe fn(*mut LogInterpretedFramesNativeStackWithSerializationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_INTERPRETED_FRAMES_NATIVE_STACK_WITH_SERIALIZATION_TEST_VTABLE: rt::Const<(
    rt::VTable<LogInterpretedFramesNativeStackWithSerializationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogInterpretedFramesNativeStackWithSerializationTestVtable {
        destroy: LogInterpretedFramesNativeStackWithSerializationTest::destroy,
        delete: |p0| unsafe {
            LogInterpretedFramesNativeStackWithSerializationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest {
    pub base: LogInterpretedFramesNativeStackWithSerializationTest,
}

impl LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator =
            LogInterpretedFramesNativeStackWithSerializationTest::array_buffer_allocator(
                this as *mut LogInterpretedFramesNativeStackWithSerializationTest,
            );
        let mut cache: *mut CachedData = std::ptr::null_mut::<CachedData>();
        let mut has_cache = !cache.is_null();
        // NOTE(mmarchini): Runs the test two times. The first time it will compile
        // our script and will create a code cache for it. The second time we'll
        // deserialize the cache and check if our function was logged correctly.
        // We disallow compilation on the second run to ensure we're loading from
        // cache.
        loop {
            let isolate = Isolate::make(create_params);
            {
                rt::object!(logger = ScopedLoggerInitializer::construct(isolate));
                has_cache = !cache.is_null();
                let options: ScriptCompilerCompileOptions =
                    if has_cache { ScriptCompiler::CONSUME_CODE_CACHE } else { ScriptCompiler::EAGER_COMPILE };
                let _scope = rt::scoped(HandleScope::new(isolate));
                let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
                let context = Context::make(
                    isolate,
                    std::ptr::null_mut::<ExtensionConfiguration>(),
                    MaybeLocal::<ObjectTemplate>::new(),
                    MaybeLocal::<Value>::new(),
                    DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    std::ptr::null_mut::<MicrotaskQueue>(),
                    DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                );
                let source = LogInterpretedFramesNativeStackWithSerializationTest::new_string(
                    this as *mut LogInterpretedFramesNativeStackWithSerializationTest,
                    c"function eyecatcher() { return a * a; } return eyecatcher();".as_ptr(),
                );
                let mut arg_str = LogInterpretedFramesNativeStackWithSerializationTest::new_string(
                    this as *mut LogInterpretedFramesNativeStackWithSerializationTest,
                    c"a".as_ptr(),
                );
                rt::local!(
                    origin = ScriptOrigin::construct(
                        Local::<Value>::from_local(LogInterpretedFramesNativeStackWithSerializationTest::new_string(
                            this as *mut LogInterpretedFramesNativeStackWithSerializationTest,
                            c"filename".as_ptr()
                        )),
                        0,
                        0,
                        false,
                        -1,
                        Local::<Value>::new(),
                        false,
                        false,
                        false,
                        Local::<Data>::new()
                    )
                );
                let no_compile_expected: *mut DisallowCompilation = if has_cache {
                    let p = rt::operator_new(size_of::<DisallowCompilation>()) as *mut DisallowCompilation;
                    DisallowCompilation::construct_with_isolate(p, isolate as *mut isolate::Isolate);
                    p
                } else {
                    std::ptr::null_mut::<DisallowCompilation>()
                };
                rt::scoped!(
                    ScriptCompilerSource,
                    script_source = ScriptCompilerSource::with_origin(
                        source,
                        origin,
                        cache,
                        std::ptr::null_mut::<ConsumeCodeCacheTask>()
                    )
                );
                let fun = MaybeLocal::<Function>::to_local_checked(&mut ScriptCompiler::compile_function(
                    context,
                    &raw mut script_source,
                    1,
                    &raw mut arg_str,
                    0,
                    std::ptr::null_mut::<Local<Object>>(),
                    options,
                    NoCacheReason::NoCacheNoReason,
                ));
                if has_cache {
                    ScopedLoggerInitializer::stop_logging(logger);
                    ScopedLoggerInitializer::print_log(logger);
                    // Function is logged twice: once as interpreted, and once as the
                    // interpreter entry trampoline builtin.
                    rt::check!(
                        !{
                            rt::temp!(t, [basic_string<i8>; 2]);
                            rt::temp!(t_4, [basic_string<i8>; 2]);
                            rt::temp!(t_3, [VectorStringAllocator; 2]);
                            rt::temp!(t_2, VectorStringVectorAllocator);
                            VectorStringVectorAllocator::construct_from_initializer_list_vector_initializer_list(
                                t_2.p(),
                                initializer_list::<VectorStringAllocator> {
                                    __begin: {
                                        let a = t_3.p() as *mut VectorStringAllocator;
                                        let a_2 = t.p() as *mut basic_string<i8>;
                                        <basic_string<i8>>::construct_with_s(
                                            a_2,
                                            c"JS".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        <basic_string<i8>>::construct_with_s(
                                            a_2.add(1),
                                            c"eyecatcher".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                                            a,
                                            initializer_list::<basic_string<i8>> {
                                                __begin: t.live() as *const basic_string<i8>,
                                                __size: 2,
                                            },
                                        );
                                        VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                                            a.add(1),
                                            initializer_list::<basic_string<i8>> {
                                                __begin: {
                                                    let a_3 = t_4.p() as *mut basic_string<i8>;
                                                    <basic_string<i8>>::construct_with_s(
                                                        a_3,
                                                        c"JS".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    <basic_string<i8>>::construct_with_s(
                                                        a_3.add(1),
                                                        c"eyecatcher".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_4.live()
                                                }
                                                    as *const basic_string<i8>,
                                                __size: 2,
                                            },
                                        );
                                        t_3.live()
                                    } as *const VectorStringAllocator,
                                    __size: 2,
                                },
                            );
                            !ScopedLoggerInitializer::contains_lines_in_order(logger, t_2.live(), 0)
                        },
                        v8_fatal,
                        c"logger.ContainsLinesInOrder( {{\"JS\", \"eyecatcher\"}, {\"JS\", \"eyecatcher\"}})"
                    );
                }
                let mut arg = Local::<Value>::from_local_number(Number::make_i32(isolate, 3));
                let result = MaybeLocal::<Value>::to_local_checked(&mut Function::call(
                    Local::<Function>::arrow(&raw const fun),
                    context,
                    Local::<Value>::from_local_primitive(undefined(isolate)),
                    1,
                    &raw mut arg,
                ));
                check_eq!(
                    9,
                    Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                        Local::<Value>::arrow(&raw const result),
                        context
                    )),
                    c"9 == result->Int32Value(context).FromJust()"
                );
                cache = ScriptCompiler::create_code_cache_for_function(fun);
                if !no_compile_expected.is_null() {
                    if !no_compile_expected.is_null() {
                        DisallowCompilation::destroy(no_compile_expected);
                        rt::operator_delete(no_compile_expected as *mut rt::c_void);
                    }
                }
            }
            Isolate::dispose(isolate);
            if has_cache {
                break;
            }
        }
        if !cache.is_null() {
            CachedData::destroy(cache);
            rt::operator_delete(cache as *mut rt::c_void);
        }
    }
}

pub static LOG_INTERPRETED_FRAMES_NATIVE_STACK_WITH_SERIALIZATION_TEST_LOG_INTERPRETED_FRAMES_NATIVE_STACK_WITH_SERIALIZATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_log_interpreted_frames_native_stack_with_serialization_test_log_interpreted_frames_native_stack_with_serialization_test_test_info()
 {
    *LOG_INTERPRETED_FRAMES_NATIVE_STACK_WITH_SERIALIZATION_TEST_LOG_INTERPRETED_FRAMES_NATIVE_STACK_WITH_SERIALIZATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LogInterpretedFramesNativeStackWithSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"LogInterpretedFramesNativeStackWithSerialization".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/logging/log-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 603);
            t_2.live()
        }, get_type_id_log_interpreted_frames_native_stack_with_serialization_test(), SuiteApiResolver::<LogInterpretedFramesNativeStackWithSerializationTest>::get_set_up_case_or_suite_log_interpreted_frames_native_stack_with_serialization_test(c"../../test/unittests/logging/log-unittest.cc".as_ptr(), 603), SuiteApiResolver::<LogInterpretedFramesNativeStackWithSerializationTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/log-unittest.cc".as_ptr(), 603), UniquePtrLogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest>>(TestFactoryImplVtable::<LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest>::new_log_interpreted_frames_native_stack_with_serialization_test_log_interpreted_frames_native_stack_with_serialization_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogInterpretedFramesNativeStackWithSerializationTest::construct(
            this as *mut LogInterpretedFramesNativeStackWithSerializationTest,
        );
        *(this as *mut *const rt::Table) = &raw const LOG_INTERPRETED_FRAMES_NATIVE_STACK_WITH_SERIALIZATION_TEST_LOG_INTERPRETED_FRAMES_NATIVE_STACK_WITH_SERIALIZATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LogInterpretedFramesNativeStackWithSerializationTest::destroy(
            this as *mut LogInterpretedFramesNativeStackWithSerializationTest,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTestVtable
{
    pub destroy: unsafe fn(
        *mut LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest,
    ),
    pub delete: unsafe fn(
        *mut LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest,
    ),
    pub set_up: unsafe fn(
        *mut LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest,
    ),
    pub tear_down: unsafe fn(
        *mut LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest,
    ),
    pub test_body: unsafe fn(
        *mut LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest,
    ),
    pub setup: unsafe fn(
        *mut LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_INTERPRETED_FRAMES_NATIVE_STACK_WITH_SERIALIZATION_TEST_LOG_INTERPRETED_FRAMES_NATIVE_STACK_WITH_SERIALIZATION_TEST_VTABLE: rt::Const<(rt::VTable<LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTestVtable { destroy: LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest::destroy, delete: |p0| unsafe {
        LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalLogEventListenerTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl LogExternalLogEventListenerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const LOG_EXTERNAL_LOG_EVENT_LISTENER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).log, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).prof, false);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalLogEventListenerTestVtable {
    pub destroy: unsafe fn(*mut LogExternalLogEventListenerTest),
    pub delete: unsafe fn(*mut LogExternalLogEventListenerTest),
    pub set_up: unsafe fn(*mut LogExternalLogEventListenerTest),
    pub tear_down: unsafe fn(*mut LogExternalLogEventListenerTest),
    pub test_body: unsafe fn(*mut LogExternalLogEventListenerTest),
    pub setup: unsafe fn(*mut LogExternalLogEventListenerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_EXTERNAL_LOG_EVENT_LISTENER_TEST_VTABLE: rt::Const<
    (rt::VTable<LogExternalLogEventListenerTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogExternalLogEventListenerTestVtable {
        destroy: LogExternalLogEventListenerTest::destroy,
        delete: |p0| unsafe {
            LogExternalLogEventListenerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalLogEventListenerTestExternalLogEventListenerTest {
    pub base: LogExternalLogEventListenerTest,
}

impl LogExternalLogEventListenerTestExternalLogEventListenerTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            let _isolate_scope = rt::scoped(IsolateScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            let context = Context::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::new(), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
            rt::object!(context_scope = ContextScope::construct(context));
            rt::object!(
                code_event_handler = TestCodeEventHandler::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            let source_text_before_start: *const i8 = c"function testLogEventListenerBeforeStart(a,b) { return a + b };testLogEventListenerBeforeStart('1', 1);".as_ptr();
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                source_text_before_start,
            );
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Function".as_ptr(), rt::zeroed!(allocator<i8>));
                cmp_eq_impl_13::<usize, i32>(
                    TestCodeEventHandler::count_lines(code_event_handler, t.live(), {
                        <basic_string<i8>>::construct_with_s(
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
                v8_fatal,
                c"code_event_handler.CountLines(\"Function\", \"testLogEventListenerBeforeStart\") == 0"
            );
            // We no longer log LazyCompile.
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"LazyCompile".as_ptr(), rt::zeroed!(allocator<i8>));
                cmp_eq_impl_13::<usize, i32>(
                    TestCodeEventHandler::count_lines(code_event_handler, t.live(), {
                        <basic_string<i8>>::construct_with_s(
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
                v8_fatal,
                c"code_event_handler.CountLines(\"LazyCompile\", \"testLogEventListenerBeforeStart\") == 0"
            );
            CodeEventHandler::enable(code_event_handler as *mut CodeEventHandler);
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Function".as_ptr(), rt::zeroed!(allocator<i8>));
                cmp_ge_impl_i32_usize(
                    TestCodeEventHandler::count_lines(code_event_handler, t.live(), {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            c"testLogEventListenerBeforeStart".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    }),
                    1,
                )
            };
            rt::check!(
                _cmp,
                v8_fatal,
                c"code_event_handler.CountLines(\"Function\", \"testLogEventListenerBeforeStart\") >= 1"
            );
            let source_text_after_start: *const i8 = c"function testLogEventListenerAfterStart(a,b) { return a + b };testLogEventListenerAfterStart('1', 1);".as_ptr();
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                source_text_after_start,
            );
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Function".as_ptr(), rt::zeroed!(allocator<i8>));
                cmp_ge_impl_i32_usize(
                    TestCodeEventHandler::count_lines(code_event_handler, t.live(), {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            c"testLogEventListenerAfterStart".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    }),
                    1,
                )
            };
            rt::check!(
                _cmp,
                v8_fatal,
                c"code_event_handler.CountLines(\"Function\", \"testLogEventListenerAfterStart\") >= 1"
            );
            // We no longer log LazyCompile.
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"LazyCompile".as_ptr(), rt::zeroed!(allocator<i8>));
                cmp_ge_impl_i32_usize(
                    TestCodeEventHandler::count_lines(code_event_handler, t.live(), {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            c"testLogEventListenerAfterStart".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    }),
                    0,
                )
            };
            rt::check!(
                _cmp,
                v8_fatal,
                c"code_event_handler.CountLines(\"LazyCompile\", \"testLogEventListenerAfterStart\") >= 0"
            );
        }
    }
}

pub static LOG_EXTERNAL_LOG_EVENT_LISTENER_TEST_EXTERNAL_LOG_EVENT_LISTENER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_log_external_log_event_listener_test_external_log_event_listener_test_test_info() {
    *LOG_EXTERNAL_LOG_EVENT_LISTENER_TEST_EXTERNAL_LOG_EVENT_LISTENER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLogExternalLogEventListenerTestExternalLogEventListenerTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"LogExternalLogEventListenerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"ExternalLogEventListener".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/logging/log-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 675);
            t_2.live()
        }, get_type_id_log_external_log_event_listener_test(), SuiteApiResolver::<LogExternalLogEventListenerTest>::get_set_up_case_or_suite_log_external_log_event_listener_test(c"../../test/unittests/logging/log-unittest.cc".as_ptr(), 675), SuiteApiResolver::<LogExternalLogEventListenerTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/log-unittest.cc".as_ptr(), 675), UniquePtrLogExternalLogEventListenerTestExternalLogEventListenerTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<LogExternalLogEventListenerTestExternalLogEventListenerTest>>(TestFactoryImplVtable::<LogExternalLogEventListenerTestExternalLogEventListenerTest>::new_log_external_log_event_listener_test_external_log_event_listener_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl LogExternalLogEventListenerTestExternalLogEventListenerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogExternalLogEventListenerTest::construct(this as *mut LogExternalLogEventListenerTest);
        *(this as *mut *const rt::Table) =
            &raw const LOG_EXTERNAL_LOG_EVENT_LISTENER_TEST_EXTERNAL_LOG_EVENT_LISTENER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LogExternalLogEventListenerTest::destroy(this as *mut LogExternalLogEventListenerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalLogEventListenerTestExternalLogEventListenerTestVtable {
    pub destroy: unsafe fn(*mut LogExternalLogEventListenerTestExternalLogEventListenerTest),
    pub delete: unsafe fn(*mut LogExternalLogEventListenerTestExternalLogEventListenerTest),
    pub set_up: unsafe fn(*mut LogExternalLogEventListenerTestExternalLogEventListenerTest),
    pub tear_down: unsafe fn(*mut LogExternalLogEventListenerTestExternalLogEventListenerTest),
    pub test_body: unsafe fn(*mut LogExternalLogEventListenerTestExternalLogEventListenerTest),
    pub setup: unsafe fn(
        *mut LogExternalLogEventListenerTestExternalLogEventListenerTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_EXTERNAL_LOG_EVENT_LISTENER_TEST_EXTERNAL_LOG_EVENT_LISTENER_TEST_VTABLE: rt::Const<(
    rt::VTable<LogExternalLogEventListenerTestExternalLogEventListenerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogExternalLogEventListenerTestExternalLogEventListenerTestVtable {
        destroy: LogExternalLogEventListenerTestExternalLogEventListenerTest::destroy,
        delete: |p0| unsafe {
            LogExternalLogEventListenerTestExternalLogEventListenerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LogExternalLogEventListenerTestExternalLogEventListenerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalLogEventListenerInnerFunctionTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
    pub array_buffer_allocator: UniquePtrArrayBufferAllocator,
}

impl LogExternalLogEventListenerInnerFunctionTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const LOG_EXTERNAL_LOG_EVENT_LISTENER_INNER_FUNCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrArrayBufferAllocator::destroy::<(), (), ()>(&raw mut (*this).array_buffer_allocator);
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const LOG_EXTERNAL_LOG_EVENT_LISTENER_INNER_FUNCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).array_buffer_allocator =
            UniquePtrArrayBufferAllocator::with_p(ArrayBufferAllocator::new_default_allocator());
    }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).log, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).prof, false);
    }

    #[inline]
    pub unsafe fn array_buffer_allocator(this: *mut Self) -> *mut ArrayBufferAllocator {
        (*this).array_buffer_allocator.get()
    }

    #[inline]
    pub unsafe fn new_string(this: *mut Self, source: *const i8) -> Local<String> {
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            Isolate::get_current(),
            source,
            NewStringType::Normal,
            -1,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalLogEventListenerInnerFunctionTestVtable {
    pub destroy: unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTest),
    pub delete: unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTest),
    pub set_up: unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTest),
    pub tear_down: unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTest),
    pub test_body: unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTest),
    pub setup: unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_EXTERNAL_LOG_EVENT_LISTENER_INNER_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<LogExternalLogEventListenerInnerFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogExternalLogEventListenerInnerFunctionTestVtable {
        destroy: LogExternalLogEventListenerInnerFunctionTest::destroy,
        delete: |p0| unsafe {
            LogExternalLogEventListenerInnerFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest {
    pub base: LogExternalLogEventListenerInnerFunctionTest,
}

impl LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = LogExternalLogEventListenerInnerFunctionTest::array_buffer_allocator(
            this as *mut LogExternalLogEventListenerInnerFunctionTest,
        );
        let isolate1 = Isolate::make(create_params);
        let cache: *mut CachedData = {
            // Test that we emit the correct code events from eagerly compiling.
            let _scope = rt::scoped(HandleScope::new(isolate1));
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate1));
            let context = Context::make(
                isolate1,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::object!(context_scope = ContextScope::construct(context));
            rt::object!(code_event_handler = TestCodeEventHandler::construct(isolate1));
            CodeEventHandler::enable(code_event_handler as *mut CodeEventHandler);
            let source_string = LogExternalLogEventListenerInnerFunctionTest::new_string(
                this as *mut LogExternalLogEventListenerInnerFunctionTest,
                *SOURCE_CSTRING.p(),
            );
            rt::local!(
                origin = ScriptOrigin::construct(
                    Local::<Value>::from_local(LogExternalLogEventListenerInnerFunctionTest::new_string(
                        this as *mut LogExternalLogEventListenerInnerFunctionTest,
                        c"test".as_ptr()
                    )),
                    0,
                    0,
                    false,
                    -1,
                    Local::<Value>::new(),
                    false,
                    false,
                    false,
                    Local::<Data>::new()
                )
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_string,
                    origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let script = MaybeLocal::<UnboundScript>::to_local_checked(&mut ScriptCompiler::compile_unbound_script(
                isolate1,
                &raw mut source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Function".as_ptr(), rt::zeroed!(allocator<i8>));
                cmp_eq_impl_13::<usize, i32>(
                    TestCodeEventHandler::count_lines(code_event_handler, t.live(), {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"f1".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    }),
                    1 + if (*V8_FLAGS.p()).stress_background_compile.to_bool() { 1 } else { 0 }
                        + if (*V8_FLAGS.p()).always_sparkplug.to_bool() { 1 } else { 0 },
                )
            };
            rt::check!(_cmp, v8_fatal, c"code_event_handler.CountLines(\"Function\", \"f1\") == 1 + (i::v8_flags.stress_background_compile ? 1 : 0) + (i::v8_flags.always_sparkplug ? 1 : 0)");
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Function".as_ptr(), rt::zeroed!(allocator<i8>));
                cmp_eq_impl_13::<usize, i32>(
                    TestCodeEventHandler::count_lines(code_event_handler, t.live(), {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"f2".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    }),
                    1 + if (*V8_FLAGS.p()).stress_background_compile.to_bool() { 1 } else { 0 }
                        + if (*V8_FLAGS.p()).always_sparkplug.to_bool() { 1 } else { 0 },
                )
            };
            rt::check!(_cmp, v8_fatal, c"code_event_handler.CountLines(\"Function\", \"f2\") == 1 + (i::v8_flags.stress_background_compile ? 1 : 0) + (i::v8_flags.always_sparkplug ? 1 : 0)");
            ScriptCompiler::create_code_cache(script)
        };
        Isolate::dispose(isolate1);
        let isolate2 = Isolate::make(create_params);
        {
            // Test that we emit the correct code events from deserialization.
            let _scope = rt::scoped(HandleScope::new(isolate2));
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate2));
            let context = Context::make(
                isolate2,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::object!(context_scope = ContextScope::construct(context));
            rt::object!(code_event_handler = TestCodeEventHandler::construct(isolate2));
            CodeEventHandler::enable(code_event_handler as *mut CodeEventHandler);
            let source_string = LogExternalLogEventListenerInnerFunctionTest::new_string(
                this as *mut LogExternalLogEventListenerInnerFunctionTest,
                *SOURCE_CSTRING.p(),
            );
            rt::local!(
                origin = ScriptOrigin::construct(
                    Local::<Value>::from_local(LogExternalLogEventListenerInnerFunctionTest::new_string(
                        this as *mut LogExternalLogEventListenerInnerFunctionTest,
                        c"test".as_ptr()
                    )),
                    0,
                    0,
                    false,
                    -1,
                    Local::<Value>::new(),
                    false,
                    false,
                    false,
                    Local::<Data>::new()
                )
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    source_string,
                    origin,
                    cache,
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            {
                rt::object!(
                    no_compile_expected =
                        DisallowCompilation::construct_with_isolate(isolate2 as *mut isolate::Isolate)
                );
                MaybeLocal::<UnboundScript>::to_local_checked(&mut ScriptCompiler::compile_unbound_script(
                    isolate2,
                    &raw mut source,
                    ScriptCompiler::CONSUME_CODE_CACHE,
                    NoCacheReason::NoCacheNoReason,
                ));
            }
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Function".as_ptr(), rt::zeroed!(allocator<i8>));
                cmp_eq_impl_13::<usize, i32>(
                    TestCodeEventHandler::count_lines(code_event_handler, t.live(), {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"f1".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    }),
                    1,
                )
            };
            rt::check!(_cmp, v8_fatal, c"code_event_handler.CountLines(\"Function\", \"f1\") == 1");
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Function".as_ptr(), rt::zeroed!(allocator<i8>));
                cmp_eq_impl_13::<usize, i32>(
                    TestCodeEventHandler::count_lines(code_event_handler, t.live(), {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"f2".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    }),
                    1,
                )
            };
            rt::check!(_cmp, v8_fatal, c"code_event_handler.CountLines(\"Function\", \"f2\") == 1");
        }
        Isolate::dispose(isolate2);
    }
}

pub static LOG_EXTERNAL_LOG_EVENT_LISTENER_INNER_FUNCTION_TEST_EXTERNAL_LOG_EVENT_LISTENER_INNER_FUNCTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_log_external_log_event_listener_inner_function_test_external_log_event_listener_inner_functions_test_test_info()
 {
    *LOG_EXTERNAL_LOG_EVENT_LISTENER_INNER_FUNCTION_TEST_EXTERNAL_LOG_EVENT_LISTENER_INNER_FUNCTIONS_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"LogExternalLogEventListenerInnerFunctionTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"ExternalLogEventListenerInnerFunctions".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/logging/log-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 742);
            t_2.live()
        }, get_type_id_log_external_log_event_listener_inner_function_test(), SuiteApiResolver::<LogExternalLogEventListenerInnerFunctionTest>::get_set_up_case_or_suite_log_external_log_event_listener_inner_function_test(c"../../test/unittests/logging/log-unittest.cc".as_ptr(), 742), SuiteApiResolver::<LogExternalLogEventListenerInnerFunctionTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/log-unittest.cc".as_ptr(), 742), UniquePtrLogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest>>(TestFactoryImplVtable::<LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest>::new_log_external_log_event_listener_inner_function_test_external_log_event_listener_inner_functions_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

pub static SOURCE_CSTRING: rt::Global<*const i8> =
    rt::Global::new(c"(function f1() { return (function f2() {}); })()".as_ptr());

impl LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogExternalLogEventListenerInnerFunctionTest::construct(
            this as *mut LogExternalLogEventListenerInnerFunctionTest,
        );
        *(this as *mut *const rt::Table) = &raw const LOG_EXTERNAL_LOG_EVENT_LISTENER_INNER_FUNCTION_TEST_EXTERNAL_LOG_EVENT_LISTENER_INNER_FUNCTIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LogExternalLogEventListenerInnerFunctionTest::destroy(
            this as *mut LogExternalLogEventListenerInnerFunctionTest,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTestVtable {
    pub destroy: unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest),
    pub delete: unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest),
    pub set_up: unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest),
    pub tear_down:
        unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest),
    pub test_body:
        unsafe fn(*mut LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest),
    pub setup: unsafe fn(
        *mut LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_EXTERNAL_LOG_EVENT_LISTENER_INNER_FUNCTION_TEST_EXTERNAL_LOG_EVENT_LISTENER_INNER_FUNCTIONS_TEST_VTABLE: rt::Const<(rt::VTable<LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTestVtable { destroy: LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest::destroy, delete: |p0| unsafe {
        LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalInterpretedFramesNativeStackTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl LogExternalInterpretedFramesNativeStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const LOG_EXTERNAL_INTERPRETED_FRAMES_NATIVE_STACK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).log, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).prof, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).interpreted_frames_native_stack, true);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalInterpretedFramesNativeStackTestVtable {
    pub destroy: unsafe fn(*mut LogExternalInterpretedFramesNativeStackTest),
    pub delete: unsafe fn(*mut LogExternalInterpretedFramesNativeStackTest),
    pub set_up: unsafe fn(*mut LogExternalInterpretedFramesNativeStackTest),
    pub tear_down: unsafe fn(*mut LogExternalInterpretedFramesNativeStackTest),
    pub test_body: unsafe fn(*mut LogExternalInterpretedFramesNativeStackTest),
    pub setup: unsafe fn(*mut LogExternalInterpretedFramesNativeStackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_EXTERNAL_INTERPRETED_FRAMES_NATIVE_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<LogExternalInterpretedFramesNativeStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogExternalInterpretedFramesNativeStackTestVtable {
        destroy: LogExternalInterpretedFramesNativeStackTest::destroy,
        delete: |p0| unsafe {
            LogExternalInterpretedFramesNativeStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest {
    pub base: LogExternalInterpretedFramesNativeStackTest,
}

impl LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            let _isolate_scope = rt::scoped(IsolateScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            let context = Context::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::new(), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
            Context::enter(Local::<Context>::arrow(&raw const context));
            rt::object!(
                code_event_logger = FakeCodeEventLogger::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            check!(
                Logger::add_listener(
                    isolate::Isolate::logger(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    )),
                    &raw mut (*code_event_logger).base.base
                ),
                c"i_isolate()->logger()->AddListener(&code_event_logger)"
            );
            rt::object!(
                code_event_handler = TestCodeEventHandler::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            let source_text_before_start: *const i8 = c"function testLogEventListenerBeforeStart(a,b) { return a + b };testLogEventListenerBeforeStart('1', 1);".as_ptr();
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                source_text_before_start,
            );
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Function".as_ptr(), rt::zeroed!(allocator<i8>));
                cmp_eq_impl_13::<usize, i32>(
                    TestCodeEventHandler::count_lines(code_event_handler, t.live(), {
                        <basic_string<i8>>::construct_with_s(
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
                v8_fatal,
                c"code_event_handler.CountLines(\"Function\", \"testLogEventListenerBeforeStart\") == 0"
            );
            CodeEventHandler::enable(code_event_handler as *mut CodeEventHandler);
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Function".as_ptr(), rt::zeroed!(allocator<i8>));
                cmp_ge_impl_i32_usize(
                    TestCodeEventHandler::count_lines(code_event_handler, t.live(), {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            c"testLogEventListenerBeforeStart".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    }),
                    2,
                )
            };
            rt::check!(
                _cmp,
                v8_fatal,
                c"code_event_handler.CountLines(\"Function\", \"testLogEventListenerBeforeStart\") >= 2"
            );
            let source_text_after_start: *const i8 = c"function testLogEventListenerAfterStart(a,b) { return a + b };testLogEventListenerAfterStart('1', 1);".as_ptr();
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                source_text_after_start,
            );
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Function".as_ptr(), rt::zeroed!(allocator<i8>));
                cmp_ge_impl_i32_usize(
                    TestCodeEventHandler::count_lines(code_event_handler, t.live(), {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            c"testLogEventListenerAfterStart".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    }),
                    2,
                )
            };
            rt::check!(
                _cmp,
                v8_fatal,
                c"code_event_handler.CountLines(\"Function\", \"testLogEventListenerAfterStart\") >= 2"
            );
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Builtin".as_ptr(), rt::zeroed!(allocator<i8>));
                cmp_eq_impl_13::<usize, i32>(
                    TestCodeEventHandler::count_lines(code_event_handler, t.live(), {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            c"InterpreterEntryTrampoline".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    }),
                    1,
                )
            };
            rt::check!(
                _cmp,
                v8_fatal,
                c"code_event_handler.CountLines(\"Builtin\", \"InterpreterEntryTrampoline\") == 1"
            );
            Context::exit(Local::<Context>::arrow(&raw const context));
            check!(
                Logger::remove_listener(
                    isolate::Isolate::logger(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    )),
                    &raw mut (*code_event_logger).base.base
                ),
                c"i_isolate()->logger()->RemoveListener(&code_event_logger)"
            );
        }
    }
}

pub static LOG_EXTERNAL_INTERPRETED_FRAMES_NATIVE_STACK_TEST_EXTERNAL_LOG_EVENT_LISTENER_WITH_INTERPRETED_FRAMES_NATIVE_STACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_log_external_interpreted_frames_native_stack_test_external_log_event_listener_with_interpreted_frames_native_stack_test_test_info()
 {
    *LOG_EXTERNAL_INTERPRETED_FRAMES_NATIVE_STACK_TEST_EXTERNAL_LOG_EVENT_LISTENER_WITH_INTERPRETED_FRAMES_NATIVE_STACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LogExternalInterpretedFramesNativeStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"ExternalLogEventListenerWithInterpretedFramesNativeStack".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/logging/log-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 814);
            t_2.live()
        }, get_type_id_log_external_interpreted_frames_native_stack_test(), SuiteApiResolver::<LogExternalInterpretedFramesNativeStackTest>::get_set_up_case_or_suite_log_external_interpreted_frames_native_stack_test(c"../../test/unittests/logging/log-unittest.cc".as_ptr(), 814), SuiteApiResolver::<LogExternalInterpretedFramesNativeStackTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/log-unittest.cc".as_ptr(), 814), UniquePtrLogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest>>(TestFactoryImplVtable::<LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest>::new_log_external_interpreted_frames_native_stack_test_external_log_event_listener_with_interpreted_frames_native_stack_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogExternalInterpretedFramesNativeStackTest::construct(
            this as *mut LogExternalInterpretedFramesNativeStackTest,
        );
        *(this as *mut *const rt::Table) = &raw const LOG_EXTERNAL_INTERPRETED_FRAMES_NATIVE_STACK_TEST_EXTERNAL_LOG_EVENT_LISTENER_WITH_INTERPRETED_FRAMES_NATIVE_STACK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LogExternalInterpretedFramesNativeStackTest::destroy(this as *mut LogExternalInterpretedFramesNativeStackTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTestVtable
{
    pub destroy: unsafe fn(
        *mut LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest,
    ),
    pub delete: unsafe fn(
        *mut LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest,
    ),
    pub set_up: unsafe fn(
        *mut LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest,
    ),
    pub tear_down: unsafe fn(
        *mut LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest,
    ),
    pub test_body: unsafe fn(
        *mut LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest,
    ),
    pub setup: unsafe fn(
        *mut LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_EXTERNAL_INTERPRETED_FRAMES_NATIVE_STACK_TEST_EXTERNAL_LOG_EVENT_LISTENER_WITH_INTERPRETED_FRAMES_NATIVE_STACK_TEST_VTABLE: rt::Const<(rt::VTable<LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTestVtable { destroy: LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest::destroy, delete: |p0| unsafe {
        LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsTest {
    pub base: LogTest,
}

impl LogMapsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogTest::construct(this as *mut LogTest);
        *(this as *mut *const rt::Table) = &raw const LOG_MAPS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LogTest::destroy(this as *mut LogTest); }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).log_maps, true);
        LogTest::set_up_test_suite();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsTestVtable {
    pub destroy: unsafe fn(*mut LogMapsTest),
    pub delete: unsafe fn(*mut LogMapsTest),
    pub set_up: unsafe fn(*mut LogMapsTest),
    pub tear_down: unsafe fn(*mut LogMapsTest),
    pub test_body: unsafe fn(*mut LogMapsTest),
    pub setup: unsafe fn(*mut LogMapsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_MAPS_TEST_VTABLE: rt::Const<(rt::VTable<LogMapsTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogMapsTestVtable {
        destroy: LogMapsTest::destroy,
        delete: |p0| unsafe {
            LogMapsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsTestTraceMapsTest {
    pub base: LogMapsTest,
}

impl LogMapsTestTraceMapsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(
                logger = ScopedLoggerInitializer::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            // Try to create many different kind of maps to make sure the logging won't
            // crash. More detailed tests are implemented separately.
            let source_text: *const i8 = c"\n      let a = {};\n      for (let i = 0; i < 500; i++) {\n        a['p'+i] = i\n      };\n      class Test {\n        constructor(i) {\n          this.a = 1;\n          this['p'+i] = 1;\n        }\n      };\n      let t = new Test();\n      t.b = 1; t.c = 1; t.d = 3;\n      for (let i = 0; i < 100; i++) {\n        t = new Test(i)\n      };\n      t.b = {};\n    ".as_ptr();
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                source_text,
            );
            ScopedLoggerInitializer::stop_logging(logger);
            // Mostly superficial checks.
            rt::check!(
                !{
                    rt::temp!(t, [basic_string<i8>; 2]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    c"map,InitialMap".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c",0x".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    !ScopedLoggerInitializer::contains_line(logger, t_2.live(), 0)
                },
                v8_fatal,
                c"logger.ContainsLine({\"map,InitialMap\", \",0x\"})"
            );
            rt::check!(
                !{
                    rt::temp!(t, [basic_string<i8>; 2]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    c"map,Transition".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c",0x".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    !ScopedLoggerInitializer::contains_line(logger, t_2.live(), 0)
                },
                v8_fatal,
                c"logger.ContainsLine({\"map,Transition\", \",0x\"})"
            );
            rt::check!(
                !{
                    rt::temp!(t, [basic_string<i8>; 2]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    c"map-details".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c",0x".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    !ScopedLoggerInitializer::contains_line(logger, t_2.live(), 0)
                },
                v8_fatal,
                c"logger.ContainsLine({\"map-details\", \",0x\"})"
            );
        }
    }
}

pub static LOG_MAPS_TEST_TRACE_MAPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_log_maps_test_trace_maps_test_test_info() {
    *LOG_MAPS_TEST_TRACE_MAPS_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrLogMapsTestTraceMapsTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"LogMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"TraceMaps".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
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
                get_type_id_log_maps_test(),
                SuiteApiResolver::<LogMapsTest>::get_set_up_case_or_suite_log_maps_test(
                    c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                    867,
                ),
                SuiteApiResolver::<LogMapsTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                    867,
                ),
                UniquePtrLogMapsTestTraceMapsTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<LogMapsTestTraceMapsTest>>(
                        TestFactoryImplVtable::<LogMapsTestTraceMapsTest>::new_log_maps_test_trace_maps_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LogMapsTestTraceMapsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogMapsTest::construct(this as *mut LogMapsTest);
        *(this as *mut *const rt::Table) =
            &raw const LOG_MAPS_TEST_TRACE_MAPS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LogMapsTest::destroy(this as *mut LogMapsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsTestTraceMapsTestVtable {
    pub destroy: unsafe fn(*mut LogMapsTestTraceMapsTest),
    pub delete: unsafe fn(*mut LogMapsTestTraceMapsTest),
    pub set_up: unsafe fn(*mut LogMapsTestTraceMapsTest),
    pub tear_down: unsafe fn(*mut LogMapsTestTraceMapsTest),
    pub test_body: unsafe fn(*mut LogMapsTestTraceMapsTest),
    pub setup: unsafe fn(*mut LogMapsTestTraceMapsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_MAPS_TEST_TRACE_MAPS_TEST_VTABLE: rt::Const<(rt::VTable<LogMapsTestTraceMapsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LogMapsTestTraceMapsTestVtable {
            destroy: LogMapsTestTraceMapsTest::destroy,
            delete: |p0| unsafe {
                LogMapsTestTraceMapsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LogMapsTestTraceMapsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

/// Ensure that all Maps found on the heap have a single corresponding map-create
/// and map-details entry in the v8.log.
pub unsafe fn validate_map_details_logging(isolate: *mut Isolate, logger: *mut ScopedLoggerInitializer) {
    // map-create might have duplicates if a Map address is reused after a gc.
    let mut map_create_addresses = rt::room!(UnorderedSetUsize);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"map-create".as_ptr(), rt::zeroed!(allocator<i8>));
        ScopedLoggerInitializer::extract_log_addresses(&raw mut map_create_addresses, logger, t.live(), 2, true);
    }
    let _map_create_addresses = rt::guard(&raw mut map_create_addresses);
    let mut map_details_addresses = rt::room!(UnorderedSetUsize);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"map-details".as_ptr(), rt::zeroed!(allocator<i8>));
        ScopedLoggerInitializer::extract_log_addresses(&raw mut map_details_addresses, logger, t.live(), 2, false);
    }
    let _map_details_addresses = rt::guard(&raw mut map_details_addresses);
    // Iterate over all maps on the heap.
    let heap = isolate::Isolate::heap(isolate as *mut isolate::Isolate);
    rt::object!(iterator = HeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
    let mut i: usize = 0;
    let mut obj = HeapObjectIterator::next(iterator);
    while !obj.is_null() {
        'next: {
            if !is_map_heap_object(obj) {
                break 'next;
            }
            i = i.wrapping_add(1);
            let address = obj.base.ptr();
            if eq_hash_const_iterator::<usize, usize>(
                UnorderedSetUsize::find(&raw mut map_create_addresses, &raw const address),
                UnorderedSetUsize::end(&raw mut map_create_addresses),
            ) {
                // logger->print_log();
                print(cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(obj).base.base);
                v8_fatal(c"Map (%p, #%zu) creation not logged during startup with --log-maps!\n# Expected Log Line: map-create, ... %p".as_ptr(), rt::va!(obj.base.ptr() as *mut rt::c_void, i, obj.base.ptr() as *mut rt::c_void));
            } else if eq_hash_const_iterator::<usize, usize>(
                UnorderedSetUsize::find(&raw mut map_details_addresses, &raw const address),
                UnorderedSetUsize::end(&raw mut map_details_addresses),
            ) {
                // logger->print_log();
                print(cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(obj).base.base);
                v8_fatal(c"Map (%p, #%zu) details not logged during startup with --log-maps!\n# Expected Log Line: map-details, ... %p".as_ptr(), rt::va!(obj.base.ptr() as *mut rt::c_void, i, obj.base.ptr() as *mut rt::c_void));
            }
        }
        obj = HeapObjectIterator::next(iterator);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsTestLogMapsDetailsStartupTest {
    pub base: LogMapsTest,
}

impl LogMapsTestLogMapsDetailsStartupTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Reusing map addresses might cause these tests to fail.
        if (*V8_FLAGS.p()).gc_global.to_bool()
            || (*V8_FLAGS.p()).stress_compaction.to_bool()
            || (*V8_FLAGS.p()).stress_incremental_marking.to_bool()
        {
            return;
        }
        // Test that all Map details from Maps in the snapshot are logged properly.
        {
            rt::object!(
                logger = ScopedLoggerInitializer::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            ScopedLoggerInitializer::stop_logging(logger);
            validate_map_details_logging(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), logger);
        }
    }
}

pub static LOG_MAPS_TEST_LOG_MAPS_DETAILS_STARTUP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_log_maps_test_log_maps_details_startup_test_test_info() {
    *LOG_MAPS_TEST_LOG_MAPS_DETAILS_STARTUP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLogMapsTestLogMapsDetailsStartupTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LogMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LogMapsDetailsStartup".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_log_maps_test(),
            SuiteApiResolver::<LogMapsTest>::get_set_up_case_or_suite_log_maps_test(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                947,
            ),
            SuiteApiResolver::<LogMapsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                947,
            ),
            UniquePtrLogMapsTestLogMapsDetailsStartupTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LogMapsTestLogMapsDetailsStartupTest>>(TestFactoryImplVtable::<LogMapsTestLogMapsDetailsStartupTest>::new_log_maps_test_log_maps_details_startup_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogMapsTestLogMapsDetailsStartupTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogMapsTest::construct(this as *mut LogMapsTest);
        *(this as *mut *const rt::Table) =
            &raw const LOG_MAPS_TEST_LOG_MAPS_DETAILS_STARTUP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LogMapsTest::destroy(this as *mut LogMapsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsTestLogMapsDetailsStartupTestVtable {
    pub destroy: unsafe fn(*mut LogMapsTestLogMapsDetailsStartupTest),
    pub delete: unsafe fn(*mut LogMapsTestLogMapsDetailsStartupTest),
    pub set_up: unsafe fn(*mut LogMapsTestLogMapsDetailsStartupTest),
    pub tear_down: unsafe fn(*mut LogMapsTestLogMapsDetailsStartupTest),
    pub test_body: unsafe fn(*mut LogMapsTestLogMapsDetailsStartupTest),
    pub setup: unsafe fn(*mut LogMapsTestLogMapsDetailsStartupTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_MAPS_TEST_LOG_MAPS_DETAILS_STARTUP_TEST_VTABLE: rt::Const<(
    rt::VTable<LogMapsTestLogMapsDetailsStartupTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogMapsTestLogMapsDetailsStartupTestVtable {
        destroy: LogMapsTestLogMapsDetailsStartupTest::destroy,
        delete: |p0| unsafe {
            LogMapsTestLogMapsDetailsStartupTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LogMapsTestLogMapsDetailsStartupTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsCodeTest {
    pub base: LogTest,
}

impl LogMapsCodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogTest::construct(this as *mut LogTest);
        *(this as *mut *const rt::Table) = &raw const LOG_MAPS_CODE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LogTest::destroy(this as *mut LogTest); }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).retain_maps_for_n_gc, 0xFFFFFFF);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).log_maps, true);
        LogTest::set_up_test_suite();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsCodeTestVtable {
    pub destroy: unsafe fn(*mut LogMapsCodeTest),
    pub delete: unsafe fn(*mut LogMapsCodeTest),
    pub set_up: unsafe fn(*mut LogMapsCodeTest),
    pub tear_down: unsafe fn(*mut LogMapsCodeTest),
    pub test_body: unsafe fn(*mut LogMapsCodeTest),
    pub setup: unsafe fn(*mut LogMapsCodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_MAPS_CODE_TEST_VTABLE: rt::Const<(rt::VTable<LogMapsCodeTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogMapsCodeTestVtable {
        destroy: LogMapsCodeTest::destroy,
        delete: |p0| unsafe {
            LogMapsCodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsCodeTestLogMapsDetailsCodeTest {
    pub base: LogMapsCodeTest,
}

impl LogMapsCodeTestLogMapsDetailsCodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Reusing map addresses might cause these tests to fail.
        if (*V8_FLAGS.p()).gc_global.to_bool()
            || (*V8_FLAGS.p()).stress_compaction.to_bool()
            || (*V8_FLAGS.p()).stress_incremental_marking.to_bool()
        {
            return;
        }
        let source: *const i8 = c"\n    // Normal properties overflowing into dict-mode.\n    let a = {};\n    for (let i = 0; i < 500; i++) {\n      a['p'+i] = i\n    };\n    // Constructor / initial maps\n    function Constructor(dictElements=false) {\n      this.a = 1;\n      this.b = 2;\n      this.c = 3;\n      if (dictElements) {\n        this[0xFFFFF] = 1;\n      }\n      this.d = 4;\n      this.e = 5;\n      this.f = 5;\n    }\n    // Keep objects and their maps alive to avoid reusing map addresses.\n    let instances = [];\n    let instance;\n    for (let i =0; i < 500; i++) {\n      instances.push(new Constructor());\n    }\n    // Map deprecation.\n    for (let i =0; i < 500; i++) {\n      instance = new Constructor();\n      instance.d = 1.1;\n      instances.push(instance);\n    }\n    for (let i =0; i < 500; i++) {\n      instance = new Constructor();\n      instance.b = 1.1;\n      instances.push(instance);\n    }\n    for (let i =0; i < 500; i++) {\n      instance = new Constructor();\n      instance.c = Object;\n      instances.push(instance);\n    }\n    // Create instance with dict-elements.\n    instances.push(new Constructor(true));\n\n    // Class\n    class Test {\n      constructor(i) {\n        this.a = 1;\n        this['p'+i] = 1;\n      }\n    };\n    let t = new Test();\n    t.b = 1; t.c = 1; t.d = 3;\n    for (let i = 0; i < 100; i++) {\n      t = new Test(i);\n      instances.push(t);\n    }\n    t.b = {};\n\n    // Anonymous classes\n    function create(value) {\n      return new class {\n        constructor() {\n          this.value = value;\n        }\n      }\n    }\n    for (let i = 0; i < 100; i++) {\n      instances.push(create(i));\n    };\n\n    // Modifying some protoypes.\n    Array.prototype.helper = () => 1;\n    [1,2,3].helper();\n  ".as_ptr();
        {
            rt::object!(
                logger = ScopedLoggerInitializer::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                source,
            );
            ScopedLoggerInitializer::stop_logging(logger);
            validate_map_details_logging(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), logger);
        }
    }
}

pub static LOG_MAPS_CODE_TEST_LOG_MAPS_DETAILS_CODE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_log_maps_code_test_log_maps_details_code_test_test_info() {
    *LOG_MAPS_CODE_TEST_LOG_MAPS_DETAILS_CODE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLogMapsCodeTestLogMapsDetailsCodeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LogMapsCodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LogMapsDetailsCode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_log_maps_code_test(),
            SuiteApiResolver::<LogMapsCodeTest>::get_set_up_case_or_suite_log_maps_code_test(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                970,
            ),
            SuiteApiResolver::<LogMapsCodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                970,
            ),
            UniquePtrLogMapsCodeTestLogMapsDetailsCodeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LogMapsCodeTestLogMapsDetailsCodeTest>>(TestFactoryImplVtable::<LogMapsCodeTestLogMapsDetailsCodeTest>::new_log_maps_code_test_log_maps_details_code_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogMapsCodeTestLogMapsDetailsCodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogMapsCodeTest::construct(this as *mut LogMapsCodeTest);
        *(this as *mut *const rt::Table) =
            &raw const LOG_MAPS_CODE_TEST_LOG_MAPS_DETAILS_CODE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LogMapsCodeTest::destroy(this as *mut LogMapsCodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsCodeTestLogMapsDetailsCodeTestVtable {
    pub destroy: unsafe fn(*mut LogMapsCodeTestLogMapsDetailsCodeTest),
    pub delete: unsafe fn(*mut LogMapsCodeTestLogMapsDetailsCodeTest),
    pub set_up: unsafe fn(*mut LogMapsCodeTestLogMapsDetailsCodeTest),
    pub tear_down: unsafe fn(*mut LogMapsCodeTestLogMapsDetailsCodeTest),
    pub test_body: unsafe fn(*mut LogMapsCodeTestLogMapsDetailsCodeTest),
    pub setup: unsafe fn(*mut LogMapsCodeTestLogMapsDetailsCodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_MAPS_CODE_TEST_LOG_MAPS_DETAILS_CODE_TEST_VTABLE: rt::Const<(
    rt::VTable<LogMapsCodeTestLogMapsDetailsCodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogMapsCodeTestLogMapsDetailsCodeTestVtable {
        destroy: LogMapsCodeTestLogMapsDetailsCodeTest::destroy,
        delete: |p0| unsafe {
            LogMapsCodeTestLogMapsDetailsCodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LogMapsCodeTestLogMapsDetailsCodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsTestLogMapsDetailsContextsTest {
    pub base: LogMapsTest,
}

impl LogMapsTestLogMapsDetailsContextsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Reusing map addresses might cause these tests to fail.
        if (*V8_FLAGS.p()).gc_global.to_bool()
            || (*V8_FLAGS.p()).stress_compaction.to_bool()
            || (*V8_FLAGS.p()).stress_incremental_marking.to_bool()
        {
            return;
        }
        // Test that all Map details from Maps in the snapshot are logged properly.
        {
            rt::object!(
                logger = ScopedLoggerInitializer::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            // Use the default context.
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"{a:1}".as_ptr(),
            );
            // Create additional contexts.
            let env1 = Context::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::new(), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
            Context::enter(Local::<Context>::arrow(&raw const env1));
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"{b:1}".as_ptr(),
            );
            let env2 = Context::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::new(), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
            Context::enter(Local::<Context>::arrow(&raw const env2));
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"{c:1}".as_ptr(),
            );
            Context::exit(Local::<Context>::arrow(&raw const env2));
            Context::exit(Local::<Context>::arrow(&raw const env1));
            ScopedLoggerInitializer::stop_logging(logger);
            validate_map_details_logging(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), logger);
        }
    }
}

pub static LOG_MAPS_TEST_LOG_MAPS_DETAILS_CONTEXTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_log_maps_test_log_maps_details_contexts_test_test_info() {
    *LOG_MAPS_TEST_LOG_MAPS_DETAILS_CONTEXTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLogMapsTestLogMapsDetailsContextsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LogMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LogMapsDetailsContexts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_log_maps_test(),
            SuiteApiResolver::<LogMapsTest>::get_set_up_case_or_suite_log_maps_test(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                1059,
            ),
            SuiteApiResolver::<LogMapsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                1059,
            ),
            UniquePtrLogMapsTestLogMapsDetailsContextsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LogMapsTestLogMapsDetailsContextsTest>>(TestFactoryImplVtable::<LogMapsTestLogMapsDetailsContextsTest>::new_log_maps_test_log_maps_details_contexts_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogMapsTestLogMapsDetailsContextsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogMapsTest::construct(this as *mut LogMapsTest);
        *(this as *mut *const rt::Table) =
            &raw const LOG_MAPS_TEST_LOG_MAPS_DETAILS_CONTEXTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LogMapsTest::destroy(this as *mut LogMapsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsTestLogMapsDetailsContextsTestVtable {
    pub destroy: unsafe fn(*mut LogMapsTestLogMapsDetailsContextsTest),
    pub delete: unsafe fn(*mut LogMapsTestLogMapsDetailsContextsTest),
    pub set_up: unsafe fn(*mut LogMapsTestLogMapsDetailsContextsTest),
    pub tear_down: unsafe fn(*mut LogMapsTestLogMapsDetailsContextsTest),
    pub test_body: unsafe fn(*mut LogMapsTestLogMapsDetailsContextsTest),
    pub setup: unsafe fn(*mut LogMapsTestLogMapsDetailsContextsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_MAPS_TEST_LOG_MAPS_DETAILS_CONTEXTS_TEST_VTABLE: rt::Const<(
    rt::VTable<LogMapsTestLogMapsDetailsContextsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogMapsTestLogMapsDetailsContextsTestVtable {
        destroy: LogMapsTestLogMapsDetailsContextsTest::destroy,
        delete: |p0| unsafe {
            LogMapsTestLogMapsDetailsContextsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LogMapsTestLogMapsDetailsContextsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTimerTest {
    pub base: LogTest,
}

impl LogTimerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogTest::construct(this as *mut LogTest);
        *(this as *mut *const rt::Table) = &raw const LOG_TIMER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LogTest::destroy(this as *mut LogTest); }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).log_timer_events, true);
        LogTest::set_up_test_suite();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTimerTestVtable {
    pub destroy: unsafe fn(*mut LogTimerTest),
    pub delete: unsafe fn(*mut LogTimerTest),
    pub set_up: unsafe fn(*mut LogTimerTest),
    pub tear_down: unsafe fn(*mut LogTimerTest),
    pub test_body: unsafe fn(*mut LogTimerTest),
    pub setup: unsafe fn(*mut LogTimerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_TIMER_TEST_VTABLE: rt::Const<(rt::VTable<LogTimerTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogTimerTestVtable {
        destroy: LogTimerTest::destroy,
        delete: |p0| unsafe {
            LogTimerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTimerTestConsoleTimeEventsTest {
    pub base: LogTimerTest,
}

impl LogTimerTestConsoleTimeEventsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(
                logger = ScopedLoggerInitializer::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            {
                // setup console global.
                let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )));
                let name = String::new_from_utf8_literal_with_type::<8, 8>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), rt::literal(b"console\0"), NewStringType::Internalized);
                let context = Isolate::get_current_context(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ));
                let console = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                    Local::<Object>::arrow(&Context::get_extras_binding_object(Local::<Context>::arrow(
                        &raw const context,
                    ))),
                    context,
                    Local::<Value>::from_local(name),
                ));
                Maybe::<bool>::from_just_mut(&mut Object::set(
                    Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                    context,
                    Local::<Value>::from_local(name),
                    console,
                ));
            }
            // Test that console time events are properly logged
            let source_text: *const i8 = c"console.time();console.timeEnd();console.timeLog();console.time('timerEvent1');console.timeEnd('timerEvent1');console.timeLog('timerEvent2');console.timeLog('timerEvent3');".as_ptr();
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                source_text,
            );
            ScopedLoggerInitializer::stop_logging(logger);
            rt::local!(lines, VectorStringVectorAllocator);
            {
                rt::temp!(t, [basic_string<i8>; 1]);
                rt::temp!(t_2, [basic_string<i8>; 1]);
                rt::temp!(t_3, [basic_string<i8>; 1]);
                rt::temp!(t_4, [basic_string<i8>; 1]);
                rt::temp!(t_5, [basic_string<i8>; 1]);
                rt::temp!(t_6, [basic_string<i8>; 1]);
                rt::temp!(t_7, [basic_string<i8>; 1]);
                rt::temp!(t_8, [VectorStringAllocator; 7]);
                let a = t_8.p() as *mut VectorStringAllocator;
                <basic_string<i8>>::construct_with_s(
                    t.p() as *mut basic_string<i8>,
                    c"timer-event-start,default,".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a,
                    initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 1 },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(1),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            <basic_string<i8>>::construct_with_s(
                                t_2.p() as *mut basic_string<i8>,
                                c"timer-event-end,default,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        } as *const basic_string<i8>,
                        __size: 1,
                    },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(2),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p() as *mut basic_string<i8>,
                                c"timer-event,default,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        } as *const basic_string<i8>,
                        __size: 1,
                    },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(3),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p() as *mut basic_string<i8>,
                                c"timer-event-start,timerEvent1,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        } as *const basic_string<i8>,
                        __size: 1,
                    },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(4),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            <basic_string<i8>>::construct_with_s(
                                t_5.p() as *mut basic_string<i8>,
                                c"timer-event-end,timerEvent1,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_5.live()
                        } as *const basic_string<i8>,
                        __size: 1,
                    },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(5),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            <basic_string<i8>>::construct_with_s(
                                t_6.p() as *mut basic_string<i8>,
                                c"timer-event,timerEvent2,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
                        } as *const basic_string<i8>,
                        __size: 1,
                    },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(6),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            <basic_string<i8>>::construct_with_s(
                                t_7.p() as *mut basic_string<i8>,
                                c"timer-event,timerEvent3,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_7.live()
                        } as *const basic_string<i8>,
                        __size: 1,
                    },
                );
                VectorStringVectorAllocator::construct_from_initializer_list_vector_initializer_list(
                    lines,
                    initializer_list::<VectorStringAllocator> {
                        __begin: t_8.live() as *const VectorStringAllocator,
                        __size: 7,
                    },
                );
            }
            let _lines = rt::guard(lines);
            check!(
                ScopedLoggerInitializer::contains_lines_in_order(logger, lines, 0),
                c"logger.ContainsLinesInOrder(lines)"
            );
        }
    }
}

pub static LOG_TIMER_TEST_CONSOLE_TIME_EVENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_log_timer_test_console_time_events_test_test_info() {
    *LOG_TIMER_TEST_CONSOLE_TIME_EVENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLogTimerTestConsoleTimeEventsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LogTimerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConsoleTimeEvents".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_log_timer_test(),
            SuiteApiResolver::<LogTimerTest>::get_set_up_case_or_suite_log_timer_test(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                1094,
            ),
            SuiteApiResolver::<LogTimerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                1094,
            ),
            UniquePtrLogTimerTestConsoleTimeEventsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LogTimerTestConsoleTimeEventsTest>>(TestFactoryImplVtable::<LogTimerTestConsoleTimeEventsTest>::new_log_timer_test_console_time_events_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogTimerTestConsoleTimeEventsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogTimerTest::construct(this as *mut LogTimerTest);
        *(this as *mut *const rt::Table) =
            &raw const LOG_TIMER_TEST_CONSOLE_TIME_EVENTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LogTimerTest::destroy(this as *mut LogTimerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTimerTestConsoleTimeEventsTestVtable {
    pub destroy: unsafe fn(*mut LogTimerTestConsoleTimeEventsTest),
    pub delete: unsafe fn(*mut LogTimerTestConsoleTimeEventsTest),
    pub set_up: unsafe fn(*mut LogTimerTestConsoleTimeEventsTest),
    pub tear_down: unsafe fn(*mut LogTimerTestConsoleTimeEventsTest),
    pub test_body: unsafe fn(*mut LogTimerTestConsoleTimeEventsTest),
    pub setup: unsafe fn(*mut LogTimerTestConsoleTimeEventsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_TIMER_TEST_CONSOLE_TIME_EVENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<LogTimerTestConsoleTimeEventsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogTimerTestConsoleTimeEventsTestVtable {
        destroy: LogTimerTestConsoleTimeEventsTest::destroy,
        delete: |p0| unsafe {
            LogTimerTestConsoleTimeEventsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LogTimerTestConsoleTimeEventsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogFunctionEventsTest {
    pub base: LogTest,
}

impl LogFunctionEventsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogTest::construct(this as *mut LogTest);
        *(this as *mut *const rt::Table) = &raw const LOG_FUNCTION_EVENTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LogTest::destroy(this as *mut LogTest); }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).log_function_events, true);
        LogTest::set_up_test_suite();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogFunctionEventsTestVtable {
    pub destroy: unsafe fn(*mut LogFunctionEventsTest),
    pub delete: unsafe fn(*mut LogFunctionEventsTest),
    pub set_up: unsafe fn(*mut LogFunctionEventsTest),
    pub tear_down: unsafe fn(*mut LogFunctionEventsTest),
    pub test_body: unsafe fn(*mut LogFunctionEventsTest),
    pub setup: unsafe fn(*mut LogFunctionEventsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_FUNCTION_EVENTS_TEST_VTABLE: rt::Const<(rt::VTable<LogFunctionEventsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LogFunctionEventsTestVtable {
            destroy: LogFunctionEventsTest::destroy,
            delete: |p0| unsafe {
                LogFunctionEventsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogFunctionEventsTestLogFunctionEventsTest {
    pub base: LogFunctionEventsTest,
}

impl LogFunctionEventsTestLogFunctionEventsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(
                logger = ScopedLoggerInitializer::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            // Run some warmup code to help ignoring existing log entries.
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function warmUp(a) { let b = () => 1; return function(c) { return a+b+c; };};warmUp(1)(2);(function warmUpEndMarkerFunction(){})();".as_ptr());
            let source_text: *const i8 = c"function lazyNotExecutedFunction() { return 'lazy' };function lazyFunction() {   function lazyInnerFunction() { return 'lazy' };  return lazyInnerFunction;};let innerFn = lazyFunction();innerFn();(function eagerFunction(){ return 'eager' })();function Foo() { this.foo = function(){}; };let i = new Foo(); i.foo();".as_ptr();
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                source_text,
            );
            ScopedLoggerInitializer::stop_logging(logger);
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
            rt::local!(lines, VectorStringVectorAllocator);
            {
                rt::temp!(t, [basic_string<i8>; 1]);
                rt::temp!(t_2, [basic_string<i8>; 1]);
                rt::temp!(t_3, [basic_string<i8>; 2]);
                rt::temp!(t_4, [basic_string<i8>; 2]);
                rt::temp!(t_5, [basic_string<i8>; 2]);
                rt::temp!(t_6, [basic_string<i8>; 2]);
                rt::temp!(t_7, [basic_string<i8>; 1]);
                rt::temp!(t_8, [basic_string<i8>; 1]);
                rt::temp!(t_9, [basic_string<i8>; 2]);
                rt::temp!(t_10, [basic_string<i8>; 2]);
                rt::temp!(t_11, [basic_string<i8>; 2]);
                rt::temp!(t_12, [basic_string<i8>; 2]);
                rt::temp!(t_13, [basic_string<i8>; 2]);
                rt::temp!(t_14, [basic_string<i8>; 2]);
                rt::temp!(t_15, [basic_string<i8>; 2]);
                rt::temp!(t_16, [basic_string<i8>; 2]);
                rt::temp!(t_17, [basic_string<i8>; 2]);
                rt::temp!(t_18, [VectorStringAllocator; 17]);
                let a = t_18.p() as *mut VectorStringAllocator;
                <basic_string<i8>>::construct_with_s(
                    t.p() as *mut basic_string<i8>,
                    c"script,create".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a,
                    initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 1 },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(1),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            <basic_string<i8>>::construct_with_s(
                                t_2.p() as *mut basic_string<i8>,
                                c"script-details".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        } as *const basic_string<i8>,
                        __size: 1,
                    },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(2),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a_2 = t_3.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(
                                a_2,
                                c"function,preparse-".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::construct_with_s(
                                a_2.add(1),
                                c",lazyNotExecutedFunction".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(3),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a_2 = t_4.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(
                                a_2,
                                c"function,preparse-".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::construct_with_s(
                                a_2.add(1),
                                c",lazyFunction".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(4),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a_2 = t_5.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(
                                a_2,
                                c"function,full-parse,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::construct_with_s(
                                a_2.add(1),
                                c",eagerFunction".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_5.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(5),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a_2 = t_6.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(
                                a_2,
                                c"function,preparse-".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::construct_with_s(
                                a_2.add(1),
                                c",Foo".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(6),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            <basic_string<i8>>::construct_with_s(
                                t_7.p() as *mut basic_string<i8>,
                                c"function,parse-script,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_7.live()
                        } as *const basic_string<i8>,
                        __size: 1,
                    },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(7),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            <basic_string<i8>>::construct_with_s(
                                t_8.p() as *mut basic_string<i8>,
                                c"function,interpreter,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_8.live()
                        } as *const basic_string<i8>,
                        __size: 1,
                    },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(8),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a_2 = t_9.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(
                                a_2,
                                c"function,interpreter,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::construct_with_s(
                                a_2.add(1),
                                c",eagerFunction".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_9.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(9),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a_2 = t_10.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(
                                a_2,
                                c"function,parse-function,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::construct_with_s(
                                a_2.add(1),
                                c",lazyFunction".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_10.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(10),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a_2 = t_11.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(
                                a_2,
                                c"function,interpreter,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::construct_with_s(
                                a_2.add(1),
                                c",lazyFunction".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_11.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(11),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a_2 = t_12.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(
                                a_2,
                                c"function,parse-function,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::construct_with_s(
                                a_2.add(1),
                                c",lazyInnerFunction".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_12.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(12),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a_2 = t_13.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(
                                a_2,
                                c"function,interpreter,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::construct_with_s(
                                a_2.add(1),
                                c",lazyInnerFunction".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_13.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(13),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a_2 = t_14.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(
                                a_2,
                                c"function,parse-function,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::construct_with_s(
                                a_2.add(1),
                                c",Foo".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_14.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(14),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a_2 = t_15.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(
                                a_2,
                                c"function,interpreter,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::construct_with_s(
                                a_2.add(1),
                                c",Foo".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_15.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(15),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a_2 = t_16.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(
                                a_2,
                                c"function,parse-function,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::construct_with_s(
                                a_2.add(1),
                                c",Foo.foo".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_16.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    a.add(16),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a_2 = t_17.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(
                                a_2,
                                c"function,interpreter,".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::construct_with_s(
                                a_2.add(1),
                                c",Foo.foo".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_17.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
                VectorStringVectorAllocator::construct_from_initializer_list_vector_initializer_list(
                    lines,
                    initializer_list::<VectorStringAllocator> {
                        __begin: t_18.live() as *const VectorStringAllocator,
                        __size: 17,
                    },
                );
            }
            let _lines = rt::guard(lines);
            check!(
                ScopedLoggerInitializer::contains_lines_in_order(logger, lines, 0),
                c"logger.ContainsLinesInOrder(lines)"
            );
        }
    }
}

pub static LOG_FUNCTION_EVENTS_TEST_LOG_FUNCTION_EVENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_log_function_events_test_log_function_events_test_test_info() {
    *LOG_FUNCTION_EVENTS_TEST_LOG_FUNCTION_EVENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLogFunctionEventsTestLogFunctionEventsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LogFunctionEventsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LogFunctionEvents".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_log_function_events_test(),
            SuiteApiResolver::<LogFunctionEventsTest>::get_set_up_case_or_suite_log_function_events_test(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                1138,
            ),
            SuiteApiResolver::<LogFunctionEventsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                1138,
            ),
            UniquePtrLogFunctionEventsTestLogFunctionEventsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LogFunctionEventsTestLogFunctionEventsTest>>(TestFactoryImplVtable::<LogFunctionEventsTestLogFunctionEventsTest>::new_log_function_events_test_log_function_events_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogFunctionEventsTestLogFunctionEventsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogFunctionEventsTest::construct(this as *mut LogFunctionEventsTest);
        *(this as *mut *const rt::Table) =
            &raw const LOG_FUNCTION_EVENTS_TEST_LOG_FUNCTION_EVENTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LogFunctionEventsTest::destroy(this as *mut LogFunctionEventsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogFunctionEventsTestLogFunctionEventsTestVtable {
    pub destroy: unsafe fn(*mut LogFunctionEventsTestLogFunctionEventsTest),
    pub delete: unsafe fn(*mut LogFunctionEventsTestLogFunctionEventsTest),
    pub set_up: unsafe fn(*mut LogFunctionEventsTestLogFunctionEventsTest),
    pub tear_down: unsafe fn(*mut LogFunctionEventsTestLogFunctionEventsTest),
    pub test_body: unsafe fn(*mut LogFunctionEventsTestLogFunctionEventsTest),
    pub setup: unsafe fn(*mut LogFunctionEventsTestLogFunctionEventsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_FUNCTION_EVENTS_TEST_LOG_FUNCTION_EVENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<LogFunctionEventsTestLogFunctionEventsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogFunctionEventsTestLogFunctionEventsTestVtable {
        destroy: LogFunctionEventsTestLogFunctionEventsTest::destroy,
        delete: |p0| unsafe {
            LogFunctionEventsTestLogFunctionEventsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LogFunctionEventsTestLogFunctionEventsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTestBuiltinsNotLoggedAsLazyCompileTest {
    pub base: LogTest,
}

impl LogTestBuiltinsNotLoggedAsLazyCompileTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(
                logger = ScopedLoggerInitializer::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            ScopedLoggerInitializer::log_code_objects(logger);
            ScopedLoggerInitializer::log_compiled_functions(logger);
            ScopedLoggerInitializer::stop_logging(logger);
            let i_isolate = ScopedLoggerInitializer::i_isolate(logger);
            let builtin = DirectHandle::<Code>::from_handle(Builtins::code_handle(
                isolate::Isolate::builtins(i_isolate),
                builtin::BooleanConstructor,
            ));
            rt::local!(buffer, array<i8, 100>);
            // Should only be logged as "Builtin" with a name, never as "Function".
            sn_print_f(
                <span<i8>>::from_array::<array<i8, 100>, 100>(buffer),
                c",0x%lx,%d,BooleanConstructor".as_ptr(),
                rt::va!(
                    Code::instruction_start(builtin.arrow().arrow().arrow()),
                    Code::instruction_size(builtin.arrow().arrow().arrow())
                ),
            );
            const { assert!(CodeKind::BUILTIN as i32 == 3, "Update ',3,' below to proper value") };
            rt::check!(
                !{
                    rt::temp!(t, [basic_string<i8>; 2]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    c"code-creation,Builtin,3,".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    array::<i8, 100>::data(buffer),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    !ScopedLoggerInitializer::contains_line(logger, t_2.live(), 0)
                },
                v8_fatal,
                c"logger.ContainsLine( {\"code-creation,Builtin,3,\", std::string(buffer.data())})"
            );
            sn_print_f(
                <span<i8>>::from_array::<array<i8, 100>, 100>(buffer),
                c",0x%lx,%d,".as_ptr(),
                rt::va!(
                    Code::instruction_start(builtin.arrow().arrow().arrow()),
                    Code::instruction_size(builtin.arrow().arrow().arrow())
                ),
            );
            rt::check!(
                !{
                    rt::temp!(t, [basic_string<i8>; 2]);
                    rt::temp!(t_2, VectorStringAllocator);
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    c"code-creation,JS,3,".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    array::<i8, 100>::data(buffer),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    !!ScopedLoggerInitializer::contains_line(logger, t_2.live(), 0)
                },
                v8_fatal,
                c"!logger.ContainsLine( {\"code-creation,JS,3,\", std::string(buffer.data())})"
            );
        }
    }
}

pub static LOG_TEST_BUILTINS_NOT_LOGGED_AS_LAZY_COMPILE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_log_test_builtins_not_logged_as_lazy_compile_test_test_info() {
    *LOG_TEST_BUILTINS_NOT_LOGGED_AS_LAZY_COMPILE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLogTestBuiltinsNotLoggedAsLazyCompileTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LogTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BuiltinsNotLoggedAsLazyCompile".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_log_test(),
            SuiteApiResolver::<LogTest>::get_set_up_case_or_suite_log_test(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                1207,
            ),
            SuiteApiResolver::<LogTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-unittest.cc".as_ptr(),
                1207,
            ),
            UniquePtrLogTestBuiltinsNotLoggedAsLazyCompileTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LogTestBuiltinsNotLoggedAsLazyCompileTest>>(TestFactoryImplVtable::<LogTestBuiltinsNotLoggedAsLazyCompileTest>::new_log_test_builtins_not_logged_as_lazy_compile_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogTestBuiltinsNotLoggedAsLazyCompileTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LogTest::construct(this as *mut LogTest);
        *(this as *mut *const rt::Table) =
            &raw const LOG_TEST_BUILTINS_NOT_LOGGED_AS_LAZY_COMPILE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LogTest::destroy(this as *mut LogTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTestBuiltinsNotLoggedAsLazyCompileTestVtable {
    pub destroy: unsafe fn(*mut LogTestBuiltinsNotLoggedAsLazyCompileTest),
    pub delete: unsafe fn(*mut LogTestBuiltinsNotLoggedAsLazyCompileTest),
    pub set_up: unsafe fn(*mut LogTestBuiltinsNotLoggedAsLazyCompileTest),
    pub tear_down: unsafe fn(*mut LogTestBuiltinsNotLoggedAsLazyCompileTest),
    pub test_body: unsafe fn(*mut LogTestBuiltinsNotLoggedAsLazyCompileTest),
    pub setup: unsafe fn(*mut LogTestBuiltinsNotLoggedAsLazyCompileTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_TEST_BUILTINS_NOT_LOGGED_AS_LAZY_COMPILE_TEST_VTABLE: rt::Const<(
    rt::VTable<LogTestBuiltinsNotLoggedAsLazyCompileTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogTestBuiltinsNotLoggedAsLazyCompileTestVtable {
        destroy: LogTestBuiltinsNotLoggedAsLazyCompileTest::destroy,
        delete: |p0| unsafe {
            LogTestBuiltinsNotLoggedAsLazyCompileTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LogTestBuiltinsNotLoggedAsLazyCompileTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
