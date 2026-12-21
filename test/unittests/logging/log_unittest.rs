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

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::copies::lib::istream::{getline_with_dlm, istream};
use crate::imports::{fclose, rewind, strtoull};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::{DONT_DELETE, NONE, SideEffectType};
use crate::include::v8_primitive::{
    Boolean, ExternalStringResource, ExternalStringResourceBase, Name, NewStringType, Number,
    SharedMemoryUsageRecorder, String, WriteFlags, undefined,
};
use crate::include::v8_profiler::{CodeEvent, CodeEventHandler};
use crate::include::v8_script::{
    CachedData, NoCacheReason, ScriptCompiler, ScriptCompilerCompileOptions, ScriptCompilerSource,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, Signature};
use crate::include::v8_value::Value;
use crate::lib::algorithm::copy_ptr;
use crate::lib::array::array;
use crate::lib::hash_table::eq_hash_const_iterator;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{ios, ios_base};
use crate::lib::memory::{
    UniquePtrLogAllTestLogAllTest,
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
    UniquePtrLogTimerTestConsoleTimeEventsTest, UniquePtrTestWithIsolateIssue23768Test, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::ostream::{flush_plain, print_string};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::unordered_map::{UnorderedMapStringBasicStringUsize, eq};
use crate::lib::unordered_set::UnorderedSetUsize;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStringVector, vector};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::api::api::{Utils, validate_callback_info_value};
use crate::src::base::logging::{check, check_2, check_eq, check_eq_3, check_ge_2, check_gt_2, v8_fatal};
use crate::src::base::strings::snprintf;
use crate::src::base::unique_array::UniqueArray;
use crate::src::common::assert_scope::DisallowCompilation;
use crate::src::copies::lib::sstream::istringstream;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap::{HeapObjectIterator, HeapObjectsFiltering};
use crate::src::logging::code_events::Logger;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::log_file::LOG_TO_TEMPORARY_FILE;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::heap_object::{HeapObject, is_map_heap_object};
use crate::src::objects::map::Map;
use crate::src::objects::string::ExternalTwoByteString;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::tagged_impl::print;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::read_file_io_file;
use crate::src::utils::version::Version;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_log_all_test, get_type_id_log_external_interpreted_frames_native_stack_test,
    get_type_id_log_external_log_event_listener_inner_function_test, get_type_id_log_external_log_event_listener_test,
    get_type_id_log_function_events_test, get_type_id_log_interpreted_frames_native_stack_test,
    get_type_id_log_interpreted_frames_native_stack_with_serialization_test, get_type_id_log_maps_code_test,
    get_type_id_log_maps_test, get_type_id_log_test, get_type_id_log_timer_test,
    get_type_id_test_with_isolate_with_isolate_scope_mixin,
};
use crate::test_::unittests::test_utils::{FakeCodeEventLogger, TestWithIsolate, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTest {
    pub base: TestWithIsolate,
}

rt::derives!(LogTest, base: TestWithIsolate);

impl LogTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        V8_FLAGS.log.set(true);
        V8_FLAGS.prof.set(true);
        V8_FLAGS.log_code.set(true);
        V8_FLAGS.logfile.set(*LOG_TO_TEMPORARY_FILE.p());
        V8_FLAGS.logfile_per_isolate.set(false);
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
    type_info: ptr::null(),
    slots: LogTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn split(ret: Ptr<vector<string, allocator<string>>>, s: Ptr<string>, delimiter: i8) {
    *ret.m() = vector::new();
    let _result = rt::guard(ret);
    rt::scoped!(string, line = string::new());
    rt::object!(stream = istringstream::construct_copy(s, ios_base::IN));
    while rt::virtual_base::<istream, ios>(getline_with_dlm(stream.cast(), line.p(), delimiter), -3).to_bool() {
        ret.push_back_copy_3(line.p());
    }
    core::mem::forget(_result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedLoggerInitializer {
    pub temp_file: Ptr<IOFILE>,
    pub isolate: Ptr<Isolate>,
    pub isolate_scope: IsolateScope,
    pub scope: HandleScope,
    pub env: Local<Context>,
    pub raw_log: string,
    pub log: vector<string, allocator<string>>,
}

impl ScopedLoggerInitializer {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().temp_file = Ptr::null();
        self.m().isolate = isolate;
        self.m().isolate_scope = IsolateScope::new(isolate);
        self.m().scope = HandleScope::new(isolate);
        self.m().env = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        self.m().raw_log = string::new();
        self.m().log = vector::<string, allocator<string>>::new();
        self.env.enter();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.env.exit();
        let log_file = self.v8_file_logger().tear_down_and_get_log_file();
        if !log_file.is_null() {
            fclose(log_file.raw());
        }
        self.log.destroy_2();
        self.raw_log.destroy();
        self.scope.destroy();
        self.isolate_scope.destroy();
    }

    #[inline]
    pub unsafe fn env(&self) -> Ptr<Local<Context>> { self.env.p() }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn i_isolate(&self) -> Ptr<isolate::Isolate> { self.isolate().cast() }

    #[inline]
    pub unsafe fn v8_file_logger(&self) -> Ptr<V8FileLogger> { self.i_isolate().v8_file_logger() }

    #[inline]
    pub unsafe fn logger(&self) -> Ptr<Logger> { self.i_isolate().logger() }

    #[inline]
    pub unsafe fn print_log(&self) {
        rt::object!(os = StdoutStream::construct());
        print_string(os.cast(), self.raw_log.p()).shl(Some(flush_plain));
    }

    #[inline]
    pub unsafe fn stop_logging(&self) {
        let mut exists = false;
        {
            rt::object!(string, t = read_file_io_file(self.stop_logging_get_temp_file(), exists.p(), true));
            self.raw_log.assign_move(t);
        }
        {
            rt::object!(vector<string, allocator<string>>, t = split(self.raw_log.p(), b'\n' as i8));
            self.log.assign_move_move(t);
        }
        check!(exists, c"exists");
    }

    /// Searches |log| for a line which contains all the strings in |search_terms|
    /// as substrings, starting from the index |start|, and returns the index of
    /// the found line. Returns std::string::npos if no line is found.
    #[inline]
    pub unsafe fn index_of_line(&self, search_terms: Ptr<vector<string, allocator<string>>>, start: usize) -> usize {
        let mut i = start;
        while i < self.log.size() {
            let line = self.log.at_mut(i);
            let mut all_terms_found = true;
            for term in rt::each(search_terms.begin().__i, search_terms.end().__i) {
                all_terms_found &= line.find(term, 0) != usize::MAX;
            }
            if all_terms_found {
                return i;
            }
            i += 1;
        }
        usize::MAX
    }

    #[inline]
    pub unsafe fn contains_line(&self, search_terms: Ptr<vector<string, allocator<string>>>, start: usize) -> bool {
        self.index_of_line(search_terms, start) != usize::MAX
    }

    /// Calls index_of_line for each set of substring terms in
    /// |all_line_search_terms|, in order. Returns true if they're all found.
    #[inline]
    pub unsafe fn contains_lines_in_order(
        &self,
        all_line_search_terms: Ptr<VectorStringVector>,
        mut start: usize,
    ) -> bool {
        check_gt_2!(self.log.size(), 0, c"log_.size() > 0");
        for search_terms in rt::each(all_line_search_terms.begin().__i, all_line_search_terms.end().__i) {
            let next = self.index_of_line(search_terms, start);
            if next == usize::MAX {
                let mut i: usize = 0;
                while i < search_terms.size() {
                    rt::printf(c"%s ".p(), rt::va!(search_terms.index(i).c_str()));
                    i += 1;
                }
                rt::printf(c" -- mismatch\n".p(), rt::va!());
                rt::printf(c"Log contents:\n".p(), rt::va!());
                let mut i = start;
                while i < self.log.size() {
                    rt::printf(c"%s\n".p(), rt::va!(self.log.at_mut(start).c_str()));
                    i += 1;
                }
                return false;
            }
            start = next.wrapping_add(1); // Skip the found line.
        }
        true
    }

    #[inline]
    pub unsafe fn extract_log_addresses(
        &self,
        ret: Ptr<UnorderedSetUsize>,
        search_term: Ptr<string>,
        address_column: usize,
        allow_duplicates: bool,
    ) {
        check_gt_2!(self.log.size(), 0, c"log_.size() > 0");
        // Map addresses of Maps to log_lines.
        rt::scoped!(UnorderedMapStringBasicStringUsize, map = UnorderedMapStringBasicStringUsize::new());
        let mut current: usize = 0;
        loop {
            current = self.index_of_line(
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([string::new_copy(search_term)]).0,
                    )))
                    .0,
                ),
                current,
            );
            if current == usize::MAX {
                break;
            }
            rt::scoped!(string, current_line = string::new_copy(self.log.at_mut(current)));
            rt::object!(vector<string, allocator<string>>, columns = split(current_line.p(), b',' as i8));
            current = current.wrapping_add(1); // Skip the found line.
            // TODO(crbug.com/v8/8084): These two continue lines should really be
            // errors. But on Windows the log is sometimes mysteriously cut off at the
            // end. If the cut-off point happens to fall in the address field, the
            // conditions will be triggered.
            if address_column >= columns.size() {
                continue;
            }
            let address = strtoull(columns.at_mut(address_column).c_str().raw(), ptr::null_mut(), 16) as usize;
            if address == 0 {
                continue;
            }
            if !allow_duplicates {
                let match_ = map.find_mut_3(address.p());
                // Ignore same address but different log line.
                if !eq(match_, map.end_mut()) && match_.second.compare(current_line.p()) == 0 {
                    for i in 0..current {
                        rt::printf(c"%s\n".p(), rt::va!(self.log.at_mut(i).c_str()));
                    }
                    rt::printf(c"%zu\n".p(), rt::va!(current));
                    v8_fatal(
                        c"%s, ... %p apperead twice:\n    %s".p(),
                        rt::va!(search_term.c_str(), Ptr::new(address as *mut rt::c_void), current_line.c_str()),
                    );
                }
            }
            map.insert_move_pair_move::<false>(Ptr::to(
                &mut rt::scoped(pair::with_u1_ref_2(address, current_line.p())).0,
            ));
        }
        // Extract all keys.
        *ret.m() = UnorderedSetUsize::new();
        let _result = rt::guard(ret);
        let begin = map.begin_mut();
        let end = map.end_mut();
        while !eq(begin, end) {
            {
                rt::scoped!(pair<usize, string>, key_value = pair::new_copy_pair(begin.deref()));
                ret.insert_copy(key_value.first.p());
            }
            begin.inc();
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn log_code_objects(&self) { self.v8_file_logger().log_code_objects(); }

    #[inline]
    pub unsafe fn log_compiled_functions(&self) { self.v8_file_logger().log_compiled_functions(true); }

    #[inline]
    pub unsafe fn stop_logging_get_temp_file(&self) -> Ptr<IOFILE> {
        self.m().temp_file = self.v8_file_logger().tear_down_and_get_log_file();
        check_2!(self.temp_file, c"temp_file_");
        rewind(self.temp_file.raw());
        self.temp_file
    }
}

impl rt::Destroy for ScopedLoggerInitializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedLoggerInitializer) { ScopedLoggerInitializer::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeEventHandler {
    pub base: CodeEventHandler,
    pub event_log: vector<string, allocator<string>>,
    pub isolate: Ptr<Isolate>,
}

rt::derives!(TestCodeEventHandler, base: CodeEventHandler);

impl TestCodeEventHandler {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_CODE_EVENT_HANDLER_VTABLE));
        self.event_log.destroy_2();
        CodeEventHandler::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        CodeEventHandler::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(TEST_CODE_EVENT_HANDLER_VTABLE));
        self.m().event_log = vector::<string, allocator<string>>::new();
        self.m().isolate = isolate;
    }

    #[inline]
    pub unsafe fn count_lines(&self, prefix: Ptr<string>, suffix: Ptr<string>) -> usize {
        if self.event_log.empty() {
            return 0;
        }
        let mut match_: usize = 0;
        for line in rt::each(self.event_log.begin_mut().__i, self.event_log.end_mut().__i) {
            let prefix_pos = line.find(prefix, 0);
            if prefix_pos == usize::MAX {
                continue;
            }
            let suffix_pos = line.rfind(suffix, usize::MAX);
            if suffix_pos == usize::MAX {
                continue;
            }
            if suffix_pos != line.length().wrapping_sub(suffix.length()) {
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
    pub unsafe fn handle(&self, code_event: Ptr<CodeEvent>) {
        rt::scoped!(string, log_line = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
        log_line.add_assign_2(CodeEvent::get_code_event_type_name(code_event.get_code_type()));
        log_line.add_assign_2(c" ".p());
        {
            rt::object!(string, t = self.format_name(code_event));
            log_line.add_assign(t);
        }
        self.event_log.push_back_copy_3(log_line.p());
    }

    #[inline]
    pub unsafe fn format_name(&self, ret: Ptr<string>, code_event: Ptr<CodeEvent>) {
        *ret.m() = string::with_value(code_event.get_comment(), rt::zeroed!(allocator<i8>));
        let _name = rt::guard(ret);
        if ret.empty() {
            let function_name = code_event.get_function_name();
            let buffer_size = function_name.utf8_length(self.isolate).wrapping_add(1);
            rt::scoped!(string, buffer = string::with_n(buffer_size, 0, rt::zeroed!(allocator<i8>)));
            function_name.write_utf8(
                self.isolate,
                buffer.index_mut(0),
                buffer_size,
                WriteFlags::NULL_TERMINATE as i32,
                Ptr::null(),
            );
            // Sanitize name, removing unwanted \0 resulted from write_utf8
            ret.assign_move(Ptr::to(&mut rt::scoped(string::with_value(buffer.c_str(), rt::zeroed!(allocator<i8>))).0));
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
    unsafe fn destroy(this: *mut TestCodeEventHandler) { TestCodeEventHandler::destroy(&*this) }
}

pub static TEST_CODE_EVENT_HANDLER_VTABLE: rt::Const<(rt::VTable<TestCodeEventHandlerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestCodeEventHandlerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            handle: |p0, p1| unsafe { (*p0).handle(Ptr::new(p1)) },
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

rt::derives!(SimpleExternalString, base: ExternalStringResource);

impl SimpleExternalString {
    #[inline]
    pub unsafe fn construct(&self, source: Ptr<i8>) {
        *self.p().cast::<ExternalStringResource>().m() = ExternalStringResource::new();
        self.m().vptr = Ptr::new(rt::table!(SIMPLE_EXTERNAL_STRING_VTABLE));
        self.m().utf_source = UniqueArray::<u16>::new();
        let len: usize = rt::strlen(source);
        {
            rt::object!(t = UniqueArray::<u16>::new_for_overwrite(len));
            self.utf_source.assign(t);
        }
        copy_ptr(source, source.add(len), self.utf_source.data());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SIMPLE_EXTERNAL_STRING_VTABLE));
        self.utf_source.destroy();
        ExternalStringResource::destroy(self);
    }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.utf_source.size() }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<u16> { self.utf_source.begin() }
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
    unsafe fn destroy(this: *mut SimpleExternalString) { SimpleExternalString::destroy(&*this) }
}

pub static SIMPLE_EXTERNAL_STRING_VTABLE: rt::Const<(rt::VTable<SimpleExternalStringVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimpleExternalStringVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
            unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
            estimate_memory_usage: |p0| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
            },
            dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
            lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
            unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
            data: |p0| unsafe { (*p0).data().raw() as *const u16 },
            length: |p0| unsafe { (*p0).length() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithIsolateIssue23768Test {
    pub base: TestWithIsolate,
}

rt::derives!(TestWithIsolateIssue23768Test, base: TestWithIsolate);

impl TestWithIsolateIssue23768Test {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let env = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        env.enter();
        rt::object!(source_ext_str = SimpleExternalString::construct(c"(function ext() {})();".p()));
        let source =
            Ptr::to(&mut String::new_external_two_byte(self.isolate(), source_ext_str.cast())).to_local_checked();
        // Script needs to have a name in order to trigger init_line_ends execution.
        let origin = String::new_from_utf8_literal_with_type::<17, 17>(
            self.isolate(),
            Ptr::new(rt::literal(b"issue-23768-test\0")),
            NewStringType::Normal,
        );
        let evil_script = self.compile_with_origin(source, origin, false);
        check!(!evil_script.base.is_empty(), c"!evil_script.IsEmpty()");
        check!(!evil_script.run(env).is_empty(), c"!evil_script->Run(env).IsEmpty()");
        let i_source = <DirectHandle<ExternalTwoByteString>>::with_object(
            cast::<ExternalTwoByteString, crate::src::objects::string::String, _, Tagged<ExternalTwoByteString>>(
                Utils::open_direct_handle_string(source.deref()).deref(),
            ),
            self.i_isolate(),
        );
        // This situation can happen if source was an external string disposed
        // by its owner.
        i_source.release_resource_for_testing(self.i_isolate());
        // Must not crash.
        self.i_isolate().v8_file_logger().log_compiled_functions(true);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TestWithIsolate".p(), rt::zeroed!(allocator<i8>))).0),
            c"Issue23768".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/logging/log-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    316,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/logging/log-unittest.cc".p(),
                316,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-unittest.cc".p(),
                316,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTestWithIsolateIssue23768Test>(
                    TestFactoryImpl::<TestWithIsolateIssue23768Test>::new_test_with_isolate_issue23768_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TestWithIsolateIssue23768Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TEST_WITH_ISOLATE_ISSUE23768_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        type_info: ptr::null(),
        slots: TestWithIsolateIssue23768TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

pub unsafe fn obj_method1(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
}

pub unsafe fn obj_method1_plain(p0: *const FunctionCallbackInfo<Value>) { obj_method1(Ptr::new(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTestLogCallbacksTest {
    pub base: LogTest,
}

rt::derives!(LogTestLogCallbacksTest, base: LogTest);

impl LogTestLogCallbacksTest {
    pub unsafe fn test_body(&self) {
        rt::object!(logger = ScopedLoggerInitializer::construct(self.isolate()));
        let obj = Local::make(
            self.isolate(),
            FunctionTemplate::make(
                self.isolate(),
                None,
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            ),
        );
        obj.set_class_name(self.new_string(c"Obj".p()));
        let proto = obj.prototype_template();
        let signature = Signature::make(self.isolate(), obj);
        proto.set(
            Local::from_local(self.new_string(c"method1".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                self.isolate(),
                Some(obj_method1_plain),
                Local::<Data>::from_local_value(Local::new()),
                signature,
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            DONT_DELETE,
        );
        Ptr::to(&mut logger.env().global().set(
            *logger.env(),
            Local::from_local(self.new_string(c"Obj".p())),
            Local::from_local_function(Ptr::to(&mut obj.get_function(*logger.env())).to_local_checked()),
        ))
        .from_just_move();
        self.run_js(c"Obj.prototype.method1.toString();".p());
        logger.log_compiled_functions();
        logger.stop_logging();
        let obj_method1_entry: usize =
            rt::fn_address(obj_method1_plain as unsafe fn(*const FunctionCallbackInfo<Value>));
        rt::local!(suffix_buffer, array<i8, 100>);
        snprintf(span::from_array_mut(suffix_buffer), c",0x%lx,1,method1".p(), rt::va!(obj_method1_entry));
        check!(
            logger.contains_line(
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(c"code-creation,Callback,-2,".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(suffix_buffer.data_mut(), rt::zeroed!(allocator<i8>))
                        ])
                        .0
                    )))
                    .0
                ),
                0
            ),
            c"logger.ContainsLine( {\"code-creation,Callback,-2,\", std::string(suffix_buffer.data())})"
        );
    }
}

pub static LOG_TEST_LOG_CALLBACKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_log_test_log_callbacks_test_test_info() {
    *LOG_TEST_LOG_CALLBACKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LogTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LogCallbacks".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/logging/log-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    346,
                ))
                .0,
            ),
            get_type_id_log_test(),
            SuiteApiResolver::<LogTest>::get_set_up_case_or_suite_log_test(
                c"../../test/unittests/logging/log-unittest.cc".p(),
                346,
            ),
            SuiteApiResolver::<LogTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-unittest.cc".p(),
                346,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLogTestLogCallbacksTest>(TestFactoryImpl::<
                    LogTestLogCallbacksTest,
                >::new_log_test_log_callbacks_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LogTestLogCallbacksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOG_TEST_LOG_CALLBACKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: LogTestLogCallbacksTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

pub unsafe fn prop1_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    prop1_getter(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn prop1_getter(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {}

pub unsafe fn prop1_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
    prop1_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
}

pub unsafe fn prop1_setter(property: Local<Name>, value: Local<Value>, info: Ptr<PropertyCallbackInfo<Boolean>>) {}

pub unsafe fn prop2_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    prop2_getter(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn prop2_getter(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTestLogAccessorCallbacksTest {
    pub base: LogTest,
}

rt::derives!(LogTestLogAccessorCallbacksTest, base: LogTest);

impl LogTestLogAccessorCallbacksTest {
    pub unsafe fn test_body(&self) {
        rt::object!(logger = ScopedLoggerInitializer::construct(self.isolate()));
        let obj = Local::make(
            self.isolate(),
            FunctionTemplate::make(
                self.isolate(),
                None,
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            ),
        );
        obj.set_class_name(self.new_string(c"Obj".p()));
        let inst = obj.instance_template();
        inst.set_native_data_property(
            Local::from_local(self.new_string(c"prop1".p())),
            Some(prop1_getter_plain),
            Some(prop1_setter_plain),
            Local::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        inst.set_native_data_property(
            Local::from_local(self.new_string(c"prop2".p())),
            Some(prop2_getter_plain),
            None,
            Local::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        logger.v8_file_logger().log_accessor_callbacks();
        logger.stop_logging();
        let prop1_getter_entry: usize =
            rt::fn_address(prop1_getter_plain as unsafe fn(usize, *const PropertyCallbackInfo<Value>));
        rt::local!(prop1_getter_record, array<i8, 100>);
        snprintf(span::from_array_mut(prop1_getter_record), c",0x%lx,1,get prop1".p(), rt::va!(prop1_getter_entry));
        check!(
            logger.contains_line(
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(c"code-creation,Callback,-2,".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(prop1_getter_record.data_mut(), rt::zeroed!(allocator<i8>))
                        ])
                        .0
                    )))
                    .0
                ),
                0
            ),
            c"logger.ContainsLine({\"code-creation,Callback,-2,\", std::string(prop1_getter_record.data())})"
        );
        let prop1_setter_entry: usize =
            rt::fn_address(prop1_setter_plain as unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>));
        rt::local!(prop1_setter_record, array<i8, 100>);
        snprintf(span::from_array_mut(prop1_setter_record), c",0x%lx,1,set prop1".p(), rt::va!(prop1_setter_entry));
        check!(
            logger.contains_line(
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(c"code-creation,Callback,-2,".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(prop1_setter_record.data_mut(), rt::zeroed!(allocator<i8>))
                        ])
                        .0
                    )))
                    .0
                ),
                0
            ),
            c"logger.ContainsLine({\"code-creation,Callback,-2,\", std::string(prop1_setter_record.data())})"
        );
        let prop2_getter_entry: usize =
            rt::fn_address(prop2_getter_plain as unsafe fn(usize, *const PropertyCallbackInfo<Value>));
        rt::local!(prop2_getter_record, array<i8, 100>);
        snprintf(span::from_array_mut(prop2_getter_record), c",0x%lx,1,get prop2".p(), rt::va!(prop2_getter_entry));
        check!(
            logger.contains_line(
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(c"code-creation,Callback,-2,".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(prop2_getter_record.data_mut(), rt::zeroed!(allocator<i8>))
                        ])
                        .0
                    )))
                    .0
                ),
                0
            ),
            c"logger.ContainsLine({\"code-creation,Callback,-2,\", std::string(prop2_getter_record.data())})"
        );
    }
}

pub static LOG_TEST_LOG_ACCESSOR_CALLBACKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_log_test_log_accessor_callbacks_test_test_info() {
    *LOG_TEST_LOG_ACCESSOR_CALLBACKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LogTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LogAccessorCallbacks".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/logging/log-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    392,
                ))
                .0,
            ),
            get_type_id_log_test(),
            SuiteApiResolver::<LogTest>::get_set_up_case_or_suite_log_test(
                c"../../test/unittests/logging/log-unittest.cc".p(),
                392,
            ),
            SuiteApiResolver::<LogTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-unittest.cc".p(),
                392,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLogTestLogAccessorCallbacksTest>(
                    TestFactoryImpl::<LogTestLogAccessorCallbacksTest>::new_log_test_log_accessor_callbacks_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LogTestLogAccessorCallbacksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOG_TEST_LOG_ACCESSOR_CALLBACKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LogTestLogAccessorCallbacksTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTestLogVersionTest {
    pub base: LogTest,
}

rt::derives!(LogTestLogVersionTest, base: LogTest);

impl LogTestLogVersionTest {
    pub unsafe fn test_body(&self) {
        rt::object!(logger = ScopedLoggerInitializer::construct(self.isolate()));
        logger.stop_logging();
        rt::local!(line_buffer, array<i8, 100>);
        snprintf(
            span::from_array_mut(line_buffer),
            c"%d,%d,%d,%d,%d".p(),
            rt::va!(
                Version::get_major(),
                Version::get_minor(),
                Version::get_build(),
                Version::get_patch(),
                Version::is_candidate() as i32
            ),
        );
        check!(
            logger.contains_line(
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(c"v8-version,".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(line_buffer.data_mut(), rt::zeroed!(allocator<i8>))
                        ])
                        .0
                    )))
                    .0
                ),
                0
            ),
            c"logger.ContainsLine({\"v8-version,\", std::string(line_buffer.data())})"
        );
    }
}

pub static LOG_TEST_LOG_VERSION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_log_test_log_version_test_test_info() {
    *LOG_TEST_LOG_VERSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LogTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LogVersion".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/logging/log-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    439,
                ))
                .0,
            ),
            get_type_id_log_test(),
            SuiteApiResolver::<LogTest>::get_set_up_case_or_suite_log_test(
                c"../../test/unittests/logging/log-unittest.cc".p(),
                439,
            ),
            SuiteApiResolver::<LogTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-unittest.cc".p(),
                439,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLogTestLogVersionTest>(TestFactoryImpl::<
                    LogTestLogVersionTest,
                >::new_log_test_log_version_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LogTestLogVersionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOG_TEST_LOG_VERSION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: LogTestLogVersionTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

/// https://crbug.com/539892
/// CodeCreateEvents with really large names should not crash.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTestIssue539892Test {
    pub base: LogTest,
}

rt::derives!(LogTestIssue539892Test, base: LogTest);

impl LogTestIssue539892Test {
    pub unsafe fn test_body(&self) {
        rt::object!(code_event_logger = FakeCodeEventLogger::construct(self.i_isolate()));
        rt::object!(logger = ScopedLoggerInitializer::construct(self.isolate()));
        logger.logger().add_listener(code_event_logger.base.base.p());
        // Function with a really large name.
        let source_text = c"(function baaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac(){})();".p();
        self.run_js(source_text);
        // Must not crash.
        logger.log_compiled_functions();
        logger.logger().remove_listener(code_event_logger.base.base.p());
    }
}

pub static LOG_TEST_ISSUE539892_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_log_test_issue539892_test_test_info() {
    *LOG_TEST_ISSUE539892_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LogTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Issue539892".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/logging/log-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    455,
                ))
                .0,
            ),
            get_type_id_log_test(),
            SuiteApiResolver::<LogTest>::get_set_up_case_or_suite_log_test(
                c"../../test/unittests/logging/log-unittest.cc".p(),
                455,
            ),
            SuiteApiResolver::<LogTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-unittest.cc".p(),
                455,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLogTestIssue539892Test>(TestFactoryImpl::<
                    LogTestIssue539892Test,
                >::new_log_test_issue539892_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LogTestIssue539892Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LogTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOG_TEST_ISSUE539892_TEST_VTABLE));
        // https://crbug.com/539892
        // CodeCreateEvents with really large names should not crash.
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: LogTestIssue539892TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogAllTest {
    pub base: LogTest,
}

rt::derives!(LogAllTest, base: LogTest);

impl LogAllTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOG_ALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogTest::destroy(self); }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        V8_FLAGS.log_all.set(true);
        V8_FLAGS.log_deopt.set(true);
        V8_FLAGS.turbo_inlining.set(false);
        V8_FLAGS.log_timer_events.set(true);
        V8_FLAGS.allow_natives_syntax.set(true);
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
    type_info: ptr::null(),
    slots: LogAllTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogAllTestLogAllTest {
    pub base: LogAllTest,
}

rt::derives!(LogAllTestLogAllTest, base: LogAllTest);

impl LogAllTestLogAllTest {
    pub unsafe fn test_body(&self) {
        rt::object!(logger = ScopedLoggerInitializer::construct(self.isolate()));
        let source_text = c"\n        function testAddFn(a,b) {\n          return a + b\n        };\n        let result;\n\n        // Warm up the ICs.\n        %PrepareFunctionForOptimization(testAddFn);\n        for (let i = 0; i < 100000; i++) {\n          result = testAddFn(i, i);\n        };\n\n        // Enforce optimization.\n        %OptimizeFunctionOnNextCall(testAddFn);\n        result = testAddFn(1, 1);\n\n        // Cause deopt.\n        testAddFn('1', 1)\n        for (let i = 0; i < 100000; i++) {\n          result = testAddFn('1', i);\n        }\n      ".p();
        self.run_js(source_text);
        logger.stop_logging();
        // We should find at least one code-creation even for testAddFn();
        check!(
            logger.contains_line(
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(c"timer-event-start".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c"V8.CompileCode".p(), rt::zeroed!(allocator<i8>))
                        ])
                        .0
                    )))
                    .0
                ),
                0
            ),
            c"logger.ContainsLine({\"timer-event-start\", \"V8.CompileCode\"})"
        );
        check!(
            logger.contains_line(
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(c"timer-event-end".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c"V8.CompileCode".p(), rt::zeroed!(allocator<i8>))
                        ])
                        .0
                    )))
                    .0
                ),
                0
            ),
            c"logger.ContainsLine({\"timer-event-end\", \"V8.CompileCode\"})"
        );
        check!(
            logger.contains_line(
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(c"code-creation,Script".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c":1:1".p(), rt::zeroed!(allocator<i8>))
                        ])
                        .0
                    )))
                    .0
                ),
                0
            ),
            c"logger.ContainsLine({\"code-creation,Script\", \":1:1\"})"
        );
        check!(
            logger.contains_line(
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(c"code-creation,JS,".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c"testAddFn".p(), rt::zeroed!(allocator<i8>))
                        ])
                        .0
                    )))
                    .0
                ),
                0
            ),
            c"logger.ContainsLine({\"code-creation,JS,\", \"testAddFn\"})"
        );
        if V8_FLAGS.turbofan.to_value() {
            check!(
                logger.contains_line(
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list_initializer_list(
                            initializer_list::<string>::of(
                                &rt::scoped([
                                    string::with_value(c"code-deopt,".p(), rt::zeroed!(allocator<i8>)),
                                    string::with_value(c"not a Smi".p(), rt::zeroed!(allocator<i8>))
                                ])
                                .0
                            )
                        ))
                        .0
                    ),
                    0
                ),
                c"logger.ContainsLine({\"code-deopt,\", \"not a Smi\"})"
            );
            check!(
                logger.contains_line(
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list_initializer_list(
                            initializer_list::<string>::of(
                                &rt::scoped([
                                    string::with_value(c"timer-event-start".p(), rt::zeroed!(allocator<i8>)),
                                    string::with_value(c"V8.DeoptimizeCode".p(), rt::zeroed!(allocator<i8>))
                                ])
                                .0
                            )
                        ))
                        .0
                    ),
                    0
                ),
                c"logger.ContainsLine({\"timer-event-start\", \"V8.DeoptimizeCode\"})"
            );
            check!(
                logger.contains_line(
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list_initializer_list(
                            initializer_list::<string>::of(
                                &rt::scoped([
                                    string::with_value(c"timer-event-end".p(), rt::zeroed!(allocator<i8>)),
                                    string::with_value(c"V8.DeoptimizeCode".p(), rt::zeroed!(allocator<i8>))
                                ])
                                .0
                            )
                        ))
                        .0
                    ),
                    0
                ),
                c"logger.ContainsLine({\"timer-event-end\", \"V8.DeoptimizeCode\"})"
            );
        }
    }
}

pub static LOG_ALL_TEST_LOG_ALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_log_all_test_log_all_test_test_info() {
    *LOG_ALL_TEST_LOG_ALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LogAllTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LogAll".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/logging/log-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    504,
                ))
                .0,
            ),
            get_type_id_log_all_test(),
            SuiteApiResolver::<LogAllTest>::get_set_up_case_or_suite_log_all_test(
                c"../../test/unittests/logging/log-unittest.cc".p(),
                504,
            ),
            SuiteApiResolver::<LogAllTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-unittest.cc".p(),
                504,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLogAllTestLogAllTest>(
                    TestFactoryImpl::<LogAllTestLogAllTest>::new_log_all_test_log_all_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LogAllTestLogAllTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogAllTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOG_ALL_TEST_LOG_ALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogAllTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: LogAllTestLogAllTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogInterpretedFramesNativeStackTest {
    pub base: LogTest,
}

rt::derives!(LogInterpretedFramesNativeStackTest, base: LogTest);

impl LogInterpretedFramesNativeStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOG_INTERPRETED_FRAMES_NATIVE_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogTest::destroy(self); }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        V8_FLAGS.interpreted_frames_native_stack.set(true);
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
    type_info: ptr::null(),
    slots: LogInterpretedFramesNativeStackTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest {
    pub base: LogInterpretedFramesNativeStackTest,
}

rt::derives!(LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest, base: LogInterpretedFramesNativeStackTest);

impl LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest {
    pub unsafe fn test_body(&self) {
        rt::object!(logger = ScopedLoggerInitializer::construct(self.isolate()));
        let source_text = c"function testLogInterpretedFramesNativeStack(a,b) { return a + b };testLogInterpretedFramesNativeStack('1', 1);".p();
        self.run_js(source_text);
        logger.stop_logging();
        check!(logger.contains_lines_in_order(Ptr::to(&mut rt::scoped(VectorStringVector::from_initializer_list_initializer_list(initializer_list::<vector<string, allocator<string>>>::of(&rt::scoped([vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(c"JS".p(), rt::zeroed!(allocator<i8>)), string::with_value(c"testLogInterpretedFramesNativeStack".p(), rt::zeroed!(allocator<i8>))]).0)), vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(c"JS".p(), rt::zeroed!(allocator<i8>)), string::with_value(c"testLogInterpretedFramesNativeStack".p(), rt::zeroed!(allocator<i8>))]).0))]).0))).0), 0), c"logger.ContainsLinesInOrder( {{\"JS\", \"testLogInterpretedFramesNativeStack\"}, {\"JS\", \"testLogInterpretedFramesNativeStack\"}})");
    }
}

pub static LOG_INTERPRETED_FRAMES_NATIVE_STACK_TEST_LOG_INTERPRETED_FRAMES_NATIVE_STACK_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_log_interpreted_frames_native_stack_test_log_interpreted_frames_native_stack_test_test_info() {
    *LOG_INTERPRETED_FRAMES_NATIVE_STACK_TEST_LOG_INTERPRETED_FRAMES_NATIVE_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LogInterpretedFramesNativeStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"LogInterpretedFramesNativeStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/log-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_log_interpreted_frames_native_stack_test(), SuiteApiResolver::<LogInterpretedFramesNativeStackTest>::get_set_up_case_or_suite_log_interpreted_frames_native_stack_test(c"../../test/unittests/logging/log-unittest.cc".p(), 556), SuiteApiResolver::<LogInterpretedFramesNativeStackTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/log-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest>(TestFactoryImpl::<LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest>::new_log_interpreted_frames_native_stack_test_log_interpreted_frames_native_stack_test())).0).release().cast())
    };
}

impl LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogInterpretedFramesNativeStackTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            LOG_INTERPRETED_FRAMES_NATIVE_STACK_TEST_LOG_INTERPRETED_FRAMES_NATIVE_STACK_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogInterpretedFramesNativeStackTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LogInterpretedFramesNativeStackTestLogInterpretedFramesNativeStackTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogInterpretedFramesNativeStackWithSerializationTest {
    pub base: TestWithPlatform,
    pub array_buffer_allocator: unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>,
}

rt::derives!(LogInterpretedFramesNativeStackWithSerializationTest, base: TestWithPlatform);

impl LogInterpretedFramesNativeStackWithSerializationTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(LOG_INTERPRETED_FRAMES_NATIVE_STACK_WITH_SERIALIZATION_TEST_VTABLE));
        self.array_buffer_allocator.destroy::<(), (), (), ()>();
        TestWithPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOG_INTERPRETED_FRAMES_NATIVE_STACK_WITH_SERIALIZATION_TEST_VTABLE));
        self.m().array_buffer_allocator =
            unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(
                ArrayBufferAllocator::new_default_allocator(),
            );
    }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        V8_FLAGS.log.set(true);
        V8_FLAGS.prof.set(true);
        V8_FLAGS.log_code.set(true);
        V8_FLAGS.logfile.set(*LOG_TO_TEMPORARY_FILE.p());
        V8_FLAGS.logfile_per_isolate.set(false);
        V8_FLAGS.interpreted_frames_native_stack.set(true);
    }

    #[inline]
    pub unsafe fn new_string(&self, source: Ptr<i8>) -> Local<String> {
        Ptr::to(&mut String::new_from_utf8(Isolate::get_current(), source, NewStringType::Normal, -1))
            .to_local_checked()
    }

    #[inline]
    pub unsafe fn array_buffer_allocator(&self) -> Ptr<ArrayBufferAllocator> { self.array_buffer_allocator.get() }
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
    type_info: ptr::null(),
    slots: LogInterpretedFramesNativeStackWithSerializationTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest {
    pub base: LogInterpretedFramesNativeStackWithSerializationTest,
}

rt::derives!(LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest, base: LogInterpretedFramesNativeStackWithSerializationTest);

impl LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest {
    pub unsafe fn test_body(&self) {
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = self.array_buffer_allocator();
        let mut cache: Ptr<CachedData> = Ptr::null();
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
                    Ptr::null(),
                    MaybeLocal::new(),
                    MaybeLocal::new(),
                    DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                    Ptr::null(),
                    DeserializeContextDataCallback::new(None, Ptr::null()),
                    DeserializeAPIWrapperCallback::new(None, Ptr::null()),
                );
                let source = self.new_string(c"function eyecatcher() { return a * a; } return eyecatcher();".p());
                let mut arg_str = self.new_string(c"a".p());
                rt::local!(
                    origin = ScriptOrigin::construct(
                        Local::from_local(self.new_string(c"filename".p())),
                        0,
                        0,
                        false,
                        -1,
                        Local::new(),
                        false,
                        false,
                        false,
                        Local::new()
                    )
                );
                let no_compile_expected: Ptr<DisallowCompilation> = if has_cache {
                    let p = rt::operator_new(size_of::<DisallowCompilation>()).cast::<DisallowCompilation>();
                    p.construct_with_isolate(isolate.cast());
                    p
                } else {
                    Ptr::null()
                };
                rt::scoped!(
                    ScriptCompilerSource,
                    script_source = ScriptCompilerSource::with_origin(source, origin, cache, Ptr::null())
                );
                let fun = Ptr::to(&mut ScriptCompiler::compile_function(
                    context,
                    script_source.p(),
                    1,
                    arg_str.p(),
                    0,
                    Ptr::null(),
                    options,
                    NoCacheReason::NoCacheNoReason,
                ))
                .to_local_checked();
                if has_cache {
                    logger.stop_logging();
                    logger.print_log();
                    // Function is logged twice: once as interpreted, and once as the
                    // interpreter entry trampoline builtin.
                    check!(
                        logger.contains_lines_in_order(
                            Ptr::to(
                                &mut rt::scoped(VectorStringVector::from_initializer_list_initializer_list(
                                    initializer_list::<vector<string, allocator<string>>>::of(
                                        &rt::scoped([
                                            vector::from_initializer_list_initializer_list(
                                                initializer_list::<string>::of(
                                                    &rt::scoped([
                                                        string::with_value(c"JS".p(), rt::zeroed!(allocator<i8>)),
                                                        string::with_value(
                                                            c"eyecatcher".p(),
                                                            rt::zeroed!(allocator<i8>)
                                                        )
                                                    ])
                                                    .0
                                                )
                                            ),
                                            vector::from_initializer_list_initializer_list(
                                                initializer_list::<string>::of(
                                                    &rt::scoped([
                                                        string::with_value(c"JS".p(), rt::zeroed!(allocator<i8>)),
                                                        string::with_value(
                                                            c"eyecatcher".p(),
                                                            rt::zeroed!(allocator<i8>)
                                                        )
                                                    ])
                                                    .0
                                                )
                                            )
                                        ])
                                        .0
                                    )
                                ))
                                .0
                            ),
                            0
                        ),
                        c"logger.ContainsLinesInOrder( {{\"JS\", \"eyecatcher\"}, {\"JS\", \"eyecatcher\"}})"
                    );
                }
                let mut arg = Local::<Value>::from_local_number(Number::make_i32(isolate, 3));
                let result =
                    Ptr::to(&mut fun.call(context, Local::from_local_primitive(undefined(isolate)), 1, arg.p()))
                        .to_local_checked();
                check_eq!(
                    9,
                    Ptr::to(&mut result.int32_value(context)).from_just_move(),
                    c"9 == result->Int32Value(context).FromJust()"
                );
                cache = ScriptCompiler::create_code_cache_for_function(fun);
                if !no_compile_expected.is_null() {
                    if !no_compile_expected.is_null() {
                        no_compile_expected.destroy();
                        rt::operator_delete(no_compile_expected.cast::<rt::c_void>());
                    }
                }
            }
            isolate.dispose();
            if has_cache {
                break;
            }
        }
        if !cache.is_null() {
            cache.destroy();
            rt::operator_delete(cache.cast::<rt::c_void>());
        }
    }
}

pub static LOG_INTERPRETED_FRAMES_NATIVE_STACK_WITH_SERIALIZATION_TEST_LOG_INTERPRETED_FRAMES_NATIVE_STACK_WITH_SERIALIZATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_log_interpreted_frames_native_stack_with_serialization_test_log_interpreted_frames_native_stack_with_serialization_test_test_info()
 {
    *LOG_INTERPRETED_FRAMES_NATIVE_STACK_WITH_SERIALIZATION_TEST_LOG_INTERPRETED_FRAMES_NATIVE_STACK_WITH_SERIALIZATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LogInterpretedFramesNativeStackWithSerializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"LogInterpretedFramesNativeStackWithSerialization".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/log-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 603)).0), get_type_id_log_interpreted_frames_native_stack_with_serialization_test(), SuiteApiResolver::<LogInterpretedFramesNativeStackWithSerializationTest>::get_set_up_case_or_suite_log_interpreted_frames_native_stack_with_serialization_test(c"../../test/unittests/logging/log-unittest.cc".p(), 603), SuiteApiResolver::<LogInterpretedFramesNativeStackWithSerializationTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/log-unittest.cc".p(), 603), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest>(TestFactoryImpl::<LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest>::new_log_interpreted_frames_native_stack_with_serialization_test_log_interpreted_frames_native_stack_with_serialization_test())).0).release().cast())
    };
}

impl LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogInterpretedFramesNativeStackWithSerializationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOG_INTERPRETED_FRAMES_NATIVE_STACK_WITH_SERIALIZATION_TEST_LOG_INTERPRETED_FRAMES_NATIVE_STACK_WITH_SERIALIZATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogInterpretedFramesNativeStackWithSerializationTest::destroy(self); }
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
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: LogInterpretedFramesNativeStackWithSerializationTestLogInterpretedFramesNativeStackWithSerializationTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalLogEventListenerTest {
    pub base: TestWithIsolate,
}

rt::derives!(LogExternalLogEventListenerTest, base: TestWithIsolate);

impl LogExternalLogEventListenerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOG_EXTERNAL_LOG_EVENT_LISTENER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        V8_FLAGS.log.set(false);
        V8_FLAGS.prof.set(false);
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
    type_info: ptr::null(),
    slots: LogExternalLogEventListenerTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalLogEventListenerTestExternalLogEventListenerTest {
    pub base: LogExternalLogEventListenerTest,
}

rt::derives!(LogExternalLogEventListenerTestExternalLogEventListenerTest, base: LogExternalLogEventListenerTest);

impl LogExternalLogEventListenerTestExternalLogEventListenerTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(code_event_handler = TestCodeEventHandler::construct(self.isolate()));
        let source_text_before_start =
            c"function testLogEventListenerBeforeStart(a,b) { return a + b };testLogEventListenerBeforeStart('1', 1);"
                .p();
        self.run_js(source_text_before_start);
        check_eq_3!(
            code_event_handler.count_lines(
                Ptr::to(&mut rt::scoped(string::with_value(c"Function".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"testLogEventListenerBeforeStart".p(),
                        rt::zeroed!(allocator<i8>)
                    ))
                    .0
                )
            ),
            0,
            c"code_event_handler.CountLines(\"Function\", \"testLogEventListenerBeforeStart\") == 0"
        );
        // We no longer log LazyCompile.
        check_eq_3!(
            code_event_handler.count_lines(
                Ptr::to(&mut rt::scoped(string::with_value(c"LazyCompile".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"testLogEventListenerBeforeStart".p(),
                        rt::zeroed!(allocator<i8>)
                    ))
                    .0
                )
            ),
            0,
            c"code_event_handler.CountLines(\"LazyCompile\", \"testLogEventListenerBeforeStart\") == 0"
        );
        code_event_handler.enable();
        check_ge_2!(
            code_event_handler.count_lines(
                Ptr::to(&mut rt::scoped(string::with_value(c"Function".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"testLogEventListenerBeforeStart".p(),
                        rt::zeroed!(allocator<i8>)
                    ))
                    .0
                )
            ),
            1,
            c"code_event_handler.CountLines(\"Function\", \"testLogEventListenerBeforeStart\") >= 1"
        );
        let source_text_after_start =
            c"function testLogEventListenerAfterStart(a,b) { return a + b };testLogEventListenerAfterStart('1', 1);"
                .p();
        self.run_js(source_text_after_start);
        check_ge_2!(
            code_event_handler.count_lines(
                Ptr::to(&mut rt::scoped(string::with_value(c"Function".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"testLogEventListenerAfterStart".p(),
                        rt::zeroed!(allocator<i8>)
                    ))
                    .0
                )
            ),
            1,
            c"code_event_handler.CountLines(\"Function\", \"testLogEventListenerAfterStart\") >= 1"
        );
        // We no longer log LazyCompile.
        check_ge_2!(
            code_event_handler.count_lines(
                Ptr::to(&mut rt::scoped(string::with_value(c"LazyCompile".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"testLogEventListenerAfterStart".p(),
                        rt::zeroed!(allocator<i8>)
                    ))
                    .0
                )
            ),
            0,
            c"code_event_handler.CountLines(\"LazyCompile\", \"testLogEventListenerAfterStart\") >= 0"
        );
    }
}

pub static LOG_EXTERNAL_LOG_EVENT_LISTENER_TEST_EXTERNAL_LOG_EVENT_LISTENER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_log_external_log_event_listener_test_external_log_event_listener_test_test_info() {
    *LOG_EXTERNAL_LOG_EVENT_LISTENER_TEST_EXTERNAL_LOG_EVENT_LISTENER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LogExternalLogEventListenerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExternalLogEventListener".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/log-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 675)).0), get_type_id_log_external_log_event_listener_test(), SuiteApiResolver::<LogExternalLogEventListenerTest>::get_set_up_case_or_suite_log_external_log_event_listener_test(c"../../test/unittests/logging/log-unittest.cc".p(), 675), SuiteApiResolver::<LogExternalLogEventListenerTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/log-unittest.cc".p(), 675), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLogExternalLogEventListenerTestExternalLogEventListenerTest>(TestFactoryImpl::<LogExternalLogEventListenerTestExternalLogEventListenerTest>::new_log_external_log_event_listener_test_external_log_event_listener_test())).0).release().cast())
    };
}

impl LogExternalLogEventListenerTestExternalLogEventListenerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogExternalLogEventListenerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOG_EXTERNAL_LOG_EVENT_LISTENER_TEST_EXTERNAL_LOG_EVENT_LISTENER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogExternalLogEventListenerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LogExternalLogEventListenerTestExternalLogEventListenerTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalLogEventListenerInnerFunctionTest {
    pub base: TestWithPlatform,
    pub array_buffer_allocator: unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>,
}

rt::derives!(LogExternalLogEventListenerInnerFunctionTest, base: TestWithPlatform);

impl LogExternalLogEventListenerInnerFunctionTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(LOG_EXTERNAL_LOG_EVENT_LISTENER_INNER_FUNCTION_TEST_VTABLE));
        self.array_buffer_allocator.destroy::<(), (), (), ()>();
        TestWithPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOG_EXTERNAL_LOG_EVENT_LISTENER_INNER_FUNCTION_TEST_VTABLE));
        self.m().array_buffer_allocator =
            unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(
                ArrayBufferAllocator::new_default_allocator(),
            );
    }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        V8_FLAGS.log.set(false);
        V8_FLAGS.prof.set(false);
    }

    #[inline]
    pub unsafe fn array_buffer_allocator(&self) -> Ptr<ArrayBufferAllocator> { self.array_buffer_allocator.get() }

    #[inline]
    pub unsafe fn new_string(&self, source: Ptr<i8>) -> Local<String> {
        Ptr::to(&mut String::new_from_utf8(Isolate::get_current(), source, NewStringType::Normal, -1))
            .to_local_checked()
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
    type_info: ptr::null(),
    slots: LogExternalLogEventListenerInnerFunctionTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest {
    pub base: LogExternalLogEventListenerInnerFunctionTest,
}

rt::derives!(LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest, base: LogExternalLogEventListenerInnerFunctionTest);

impl LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = self.array_buffer_allocator();
        let isolate1 = Isolate::make(create_params);
        let cache: Ptr<CachedData> = {
            // Test that we emit the correct code events from eagerly compiling.
            let _scope = rt::scoped(HandleScope::new(isolate1));
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate1));
            let context = Context::make(
                isolate1,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            rt::object!(context_scope = ContextScope::construct(context));
            rt::object!(code_event_handler = TestCodeEventHandler::construct(isolate1));
            code_event_handler.enable();
            let source_string = self.new_string(*SOURCE_CSTRING.p());
            rt::local!(
                origin = ScriptOrigin::construct(
                    Local::from_local(self.new_string(c"test".p())),
                    0,
                    0,
                    false,
                    -1,
                    Local::new(),
                    false,
                    false,
                    false,
                    Local::new()
                )
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_string, origin, Ptr::null(), Ptr::null())
            );
            let script = Ptr::to(&mut ScriptCompiler::compile_unbound_script(
                isolate1,
                source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            check_eq_3!(code_event_handler.count_lines(Ptr::to(&mut rt::scoped(string::with_value(c"Function".p(), rt::zeroed!(allocator<i8>))).0), Ptr::to(&mut rt::scoped(string::with_value(c"f1".p(), rt::zeroed!(allocator<i8>))).0)), 1 + if V8_FLAGS.stress_background_compile.to_value() { 1 } else { 0 } + if V8_FLAGS.always_sparkplug.to_value() { 1 } else { 0 }, c"code_event_handler.CountLines(\"Function\", \"f1\") == 1 + (i::v8_flags.stress_background_compile ? 1 : 0) + (i::v8_flags.always_sparkplug ? 1 : 0)");
            check_eq_3!(code_event_handler.count_lines(Ptr::to(&mut rt::scoped(string::with_value(c"Function".p(), rt::zeroed!(allocator<i8>))).0), Ptr::to(&mut rt::scoped(string::with_value(c"f2".p(), rt::zeroed!(allocator<i8>))).0)), 1 + if V8_FLAGS.stress_background_compile.to_value() { 1 } else { 0 } + if V8_FLAGS.always_sparkplug.to_value() { 1 } else { 0 }, c"code_event_handler.CountLines(\"Function\", \"f2\") == 1 + (i::v8_flags.stress_background_compile ? 1 : 0) + (i::v8_flags.always_sparkplug ? 1 : 0)");
            ScriptCompiler::create_code_cache(script)
        };
        isolate1.dispose();
        let isolate2 = Isolate::make(create_params);
        {
            // Test that we emit the correct code events from deserialization.
            let _scope = rt::scoped(HandleScope::new(isolate2));
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate2));
            let context = Context::make(
                isolate2,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            rt::object!(context_scope = ContextScope::construct(context));
            rt::object!(code_event_handler = TestCodeEventHandler::construct(isolate2));
            code_event_handler.enable();
            let source_string = self.new_string(*SOURCE_CSTRING.p());
            rt::local!(
                origin = ScriptOrigin::construct(
                    Local::from_local(self.new_string(c"test".p())),
                    0,
                    0,
                    false,
                    -1,
                    Local::new(),
                    false,
                    false,
                    false,
                    Local::new()
                )
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(source_string, origin, cache, Ptr::null())
            );
            {
                rt::object!(no_compile_expected = DisallowCompilation::construct_with_isolate(isolate2.cast()));
                Ptr::to(&mut ScriptCompiler::compile_unbound_script(
                    isolate2,
                    source.p(),
                    ScriptCompiler::CONSUME_CODE_CACHE,
                    NoCacheReason::NoCacheNoReason,
                ))
                .to_local_checked();
            }
            check_eq_3!(
                code_event_handler.count_lines(
                    Ptr::to(&mut rt::scoped(string::with_value(c"Function".p(), rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"f1".p(), rt::zeroed!(allocator<i8>))).0)
                ),
                1,
                c"code_event_handler.CountLines(\"Function\", \"f1\") == 1"
            );
            check_eq_3!(
                code_event_handler.count_lines(
                    Ptr::to(&mut rt::scoped(string::with_value(c"Function".p(), rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"f2".p(), rt::zeroed!(allocator<i8>))).0)
                ),
                1,
                c"code_event_handler.CountLines(\"Function\", \"f2\") == 1"
            );
        }
        isolate2.dispose();
    }
}

pub static LOG_EXTERNAL_LOG_EVENT_LISTENER_INNER_FUNCTION_TEST_EXTERNAL_LOG_EVENT_LISTENER_INNER_FUNCTIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_log_external_log_event_listener_inner_function_test_external_log_event_listener_inner_functions_test_test_info()
 {
    *LOG_EXTERNAL_LOG_EVENT_LISTENER_INNER_FUNCTION_TEST_EXTERNAL_LOG_EVENT_LISTENER_INNER_FUNCTIONS_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LogExternalLogEventListenerInnerFunctionTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExternalLogEventListenerInnerFunctions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/log-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 742)).0), get_type_id_log_external_log_event_listener_inner_function_test(), SuiteApiResolver::<LogExternalLogEventListenerInnerFunctionTest>::get_set_up_case_or_suite_log_external_log_event_listener_inner_function_test(c"../../test/unittests/logging/log-unittest.cc".p(), 742), SuiteApiResolver::<LogExternalLogEventListenerInnerFunctionTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/log-unittest.cc".p(), 742), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest>(TestFactoryImpl::<LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest>::new_log_external_log_event_listener_inner_function_test_external_log_event_listener_inner_functions_test())).0).release().cast())
    };
}

pub static SOURCE_CSTRING: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"(function f1() { return (function f2() {}); })()".as_ptr()));

impl LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogExternalLogEventListenerInnerFunctionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            LOG_EXTERNAL_LOG_EVENT_LISTENER_INNER_FUNCTION_TEST_EXTERNAL_LOG_EVENT_LISTENER_INNER_FUNCTIONS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogExternalLogEventListenerInnerFunctionTest::destroy(self); }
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
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: LogExternalLogEventListenerInnerFunctionTestExternalLogEventListenerInnerFunctionsTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalInterpretedFramesNativeStackTest {
    pub base: TestWithIsolate,
}

rt::derives!(LogExternalInterpretedFramesNativeStackTest, base: TestWithIsolate);

impl LogExternalInterpretedFramesNativeStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOG_EXTERNAL_INTERPRETED_FRAMES_NATIVE_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        V8_FLAGS.log.set(false);
        V8_FLAGS.prof.set(false);
        V8_FLAGS.interpreted_frames_native_stack.set(true);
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
    type_info: ptr::null(),
    slots: LogExternalInterpretedFramesNativeStackTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest {
    pub base: LogExternalInterpretedFramesNativeStackTest,
}

rt::derives!(LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest, base: LogExternalInterpretedFramesNativeStackTest);

impl LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        context.enter();
        rt::object!(code_event_logger = FakeCodeEventLogger::construct(self.i_isolate()));
        check!(
            self.i_isolate().logger().add_listener(code_event_logger.base.base.p()),
            c"i_isolate()->logger()->AddListener(&code_event_logger)"
        );
        rt::object!(code_event_handler = TestCodeEventHandler::construct(self.isolate()));
        let source_text_before_start =
            c"function testLogEventListenerBeforeStart(a,b) { return a + b };testLogEventListenerBeforeStart('1', 1);"
                .p();
        self.run_js(source_text_before_start);
        check_eq_3!(
            code_event_handler.count_lines(
                Ptr::to(&mut rt::scoped(string::with_value(c"Function".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"testLogEventListenerBeforeStart".p(),
                        rt::zeroed!(allocator<i8>)
                    ))
                    .0
                )
            ),
            0,
            c"code_event_handler.CountLines(\"Function\", \"testLogEventListenerBeforeStart\") == 0"
        );
        code_event_handler.enable();
        check_ge_2!(
            code_event_handler.count_lines(
                Ptr::to(&mut rt::scoped(string::with_value(c"Function".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"testLogEventListenerBeforeStart".p(),
                        rt::zeroed!(allocator<i8>)
                    ))
                    .0
                )
            ),
            2,
            c"code_event_handler.CountLines(\"Function\", \"testLogEventListenerBeforeStart\") >= 2"
        );
        let source_text_after_start =
            c"function testLogEventListenerAfterStart(a,b) { return a + b };testLogEventListenerAfterStart('1', 1);"
                .p();
        self.run_js(source_text_after_start);
        check_ge_2!(
            code_event_handler.count_lines(
                Ptr::to(&mut rt::scoped(string::with_value(c"Function".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"testLogEventListenerAfterStart".p(),
                        rt::zeroed!(allocator<i8>)
                    ))
                    .0
                )
            ),
            2,
            c"code_event_handler.CountLines(\"Function\", \"testLogEventListenerAfterStart\") >= 2"
        );
        check_eq_3!(
            code_event_handler.count_lines(
                Ptr::to(&mut rt::scoped(string::with_value(c"Builtin".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"InterpreterEntryTrampoline".p(), rt::zeroed!(allocator<i8>)))
                        .0
                )
            ),
            1,
            c"code_event_handler.CountLines(\"Builtin\", \"InterpreterEntryTrampoline\") == 1"
        );
        context.exit();
        check!(
            self.i_isolate().logger().remove_listener(code_event_logger.base.base.p()),
            c"i_isolate()->logger()->RemoveListener(&code_event_logger)"
        );
    }
}

pub static LOG_EXTERNAL_INTERPRETED_FRAMES_NATIVE_STACK_TEST_EXTERNAL_LOG_EVENT_LISTENER_WITH_INTERPRETED_FRAMES_NATIVE_STACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_log_external_interpreted_frames_native_stack_test_external_log_event_listener_with_interpreted_frames_native_stack_test_test_info()
 {
    *LOG_EXTERNAL_INTERPRETED_FRAMES_NATIVE_STACK_TEST_EXTERNAL_LOG_EVENT_LISTENER_WITH_INTERPRETED_FRAMES_NATIVE_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LogExternalInterpretedFramesNativeStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExternalLogEventListenerWithInterpretedFramesNativeStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/log-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 814)).0), get_type_id_log_external_interpreted_frames_native_stack_test(), SuiteApiResolver::<LogExternalInterpretedFramesNativeStackTest>::get_set_up_case_or_suite_log_external_interpreted_frames_native_stack_test(c"../../test/unittests/logging/log-unittest.cc".p(), 814), SuiteApiResolver::<LogExternalInterpretedFramesNativeStackTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/log-unittest.cc".p(), 814), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest>(TestFactoryImpl::<LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest>::new_log_external_interpreted_frames_native_stack_test_external_log_event_listener_with_interpreted_frames_native_stack_test())).0).release().cast())
    };
}

impl LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogExternalInterpretedFramesNativeStackTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOG_EXTERNAL_INTERPRETED_FRAMES_NATIVE_STACK_TEST_EXTERNAL_LOG_EVENT_LISTENER_WITH_INTERPRETED_FRAMES_NATIVE_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogExternalInterpretedFramesNativeStackTest::destroy(self); }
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
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: LogExternalInterpretedFramesNativeStackTestExternalLogEventListenerWithInterpretedFramesNativeStackTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsTest {
    pub base: LogTest,
}

rt::derives!(LogMapsTest, base: LogTest);

impl LogMapsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOG_MAPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogTest::destroy(self); }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        V8_FLAGS.log_maps.set(true);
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
    type_info: ptr::null(),
    slots: LogMapsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsTestTraceMapsTest {
    pub base: LogMapsTest,
}

rt::derives!(LogMapsTestTraceMapsTest, base: LogMapsTest);

impl LogMapsTestTraceMapsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(logger = ScopedLoggerInitializer::construct(self.isolate()));
        // Try to create many different kind of maps to make sure the logging won't
        // crash. More detailed tests are implemented separately.
        let source_text = c"\n      let a = {};\n      for (let i = 0; i < 500; i++) {\n        a['p'+i] = i\n      };\n      class Test {\n        constructor(i) {\n          this.a = 1;\n          this['p'+i] = 1;\n        }\n      };\n      let t = new Test();\n      t.b = 1; t.c = 1; t.d = 3;\n      for (let i = 0; i < 100; i++) {\n        t = new Test(i)\n      };\n      t.b = {};\n    ".p();
        self.run_js(source_text);
        logger.stop_logging();
        // Mostly superficial checks.
        check!(
            logger.contains_line(
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(c"map,InitialMap".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c",0x".p(), rt::zeroed!(allocator<i8>))
                        ])
                        .0
                    )))
                    .0
                ),
                0
            ),
            c"logger.ContainsLine({\"map,InitialMap\", \",0x\"})"
        );
        check!(
            logger.contains_line(
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(c"map,Transition".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c",0x".p(), rt::zeroed!(allocator<i8>))
                        ])
                        .0
                    )))
                    .0
                ),
                0
            ),
            c"logger.ContainsLine({\"map,Transition\", \",0x\"})"
        );
        check!(
            logger.contains_line(
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(c"map-details".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c",0x".p(), rt::zeroed!(allocator<i8>))
                        ])
                        .0
                    )))
                    .0
                ),
                0
            ),
            c"logger.ContainsLine({\"map-details\", \",0x\"})"
        );
    }
}

pub static LOG_MAPS_TEST_TRACE_MAPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_log_maps_test_trace_maps_test_test_info() {
    *LOG_MAPS_TEST_TRACE_MAPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LogMapsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TraceMaps".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/logging/log-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    867,
                ))
                .0,
            ),
            get_type_id_log_maps_test(),
            SuiteApiResolver::<LogMapsTest>::get_set_up_case_or_suite_log_maps_test(
                c"../../test/unittests/logging/log-unittest.cc".p(),
                867,
            ),
            SuiteApiResolver::<LogMapsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-unittest.cc".p(),
                867,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLogMapsTestTraceMapsTest>(TestFactoryImpl::<
                    LogMapsTestTraceMapsTest,
                >::new_log_maps_test_trace_maps_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LogMapsTestTraceMapsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogMapsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOG_MAPS_TEST_TRACE_MAPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogMapsTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: LogMapsTestTraceMapsTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

/// Ensure that all Maps found on the heap have a single corresponding map-create
/// and map-details entry in the v8.log.
pub unsafe fn validate_map_details_logging(isolate: Ptr<Isolate>, logger: Ptr<ScopedLoggerInitializer>) {
    // map-create might have duplicates if a Map address is reused after a gc.
    rt::object!(UnorderedSetUsize, mut map_create_addresses = logger.extract_log_addresses(Ptr::to(&mut rt::scoped(string::with_value(c"map-create".p(), rt::zeroed!(allocator<i8>))).0), 2, true));
    rt::object!(UnorderedSetUsize, mut map_details_addresses = logger.extract_log_addresses(Ptr::to(&mut rt::scoped(string::with_value(c"map-details".p(), rt::zeroed!(allocator<i8>))).0), 2, false));
    // Iterate over all maps on the heap.
    let heap = isolate.cast::<isolate::Isolate>().heap_mut();
    rt::object!(iterator = HeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
    let mut i: usize = 0;
    let mut obj = iterator.next();
    while !obj.is_null() {
        'next: {
            if !is_map_heap_object(obj) {
                break 'next;
            }
            i = i.wrapping_add(1);
            let address = obj.base.ptr();
            if eq_hash_const_iterator(map_create_addresses.find_mut(address.p()), map_create_addresses.end_mut()) {
                // logger->print_log();
                print(cast::<Map, HeapObject, _, Tagged<Map>>(obj).base.base);
                v8_fatal(c"Map (%p, #%zu) creation not logged during startup with --log-maps!\n# Expected Log Line: map-create, ... %p".p(), rt::va!(Ptr::new(obj.base.ptr() as *mut rt::c_void), i, Ptr::new(obj.base.ptr() as *mut rt::c_void)));
            } else if eq_hash_const_iterator(
                map_details_addresses.find_mut(address.p()),
                map_details_addresses.end_mut(),
            ) {
                // logger->print_log();
                print(cast::<Map, HeapObject, _, Tagged<Map>>(obj).base.base);
                v8_fatal(c"Map (%p, #%zu) details not logged during startup with --log-maps!\n# Expected Log Line: map-details, ... %p".p(), rt::va!(Ptr::new(obj.base.ptr() as *mut rt::c_void), i, Ptr::new(obj.base.ptr() as *mut rt::c_void)));
            }
        }
        obj = iterator.next();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsTestLogMapsDetailsStartupTest {
    pub base: LogMapsTest,
}

rt::derives!(LogMapsTestLogMapsDetailsStartupTest, base: LogMapsTest);

impl LogMapsTestLogMapsDetailsStartupTest {
    pub unsafe fn test_body(&self) {
        // Reusing map addresses might cause these tests to fail.
        if V8_FLAGS.gc_global.to_value()
            || V8_FLAGS.stress_compaction.to_value()
            || V8_FLAGS.stress_incremental_marking.to_value()
        {
            return;
        }
        // Test that all Map details from Maps in the snapshot are logged properly.
        rt::object!(logger = ScopedLoggerInitializer::construct(self.isolate()));
        logger.stop_logging();
        validate_map_details_logging(self.isolate(), logger);
    }
}

pub static LOG_MAPS_TEST_LOG_MAPS_DETAILS_STARTUP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_log_maps_test_log_maps_details_startup_test_test_info() {
    *LOG_MAPS_TEST_LOG_MAPS_DETAILS_STARTUP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LogMapsTest".p(), rt::zeroed!(allocator<i8>))).0), c"LogMapsDetailsStartup".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/log-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 947)).0), get_type_id_log_maps_test(), SuiteApiResolver::<LogMapsTest>::get_set_up_case_or_suite_log_maps_test(c"../../test/unittests/logging/log-unittest.cc".p(), 947), SuiteApiResolver::<LogMapsTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/log-unittest.cc".p(), 947), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLogMapsTestLogMapsDetailsStartupTest>(TestFactoryImpl::<LogMapsTestLogMapsDetailsStartupTest>::new_log_maps_test_log_maps_details_startup_test())).0).release().cast())
    };
}

impl LogMapsTestLogMapsDetailsStartupTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogMapsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOG_MAPS_TEST_LOG_MAPS_DETAILS_STARTUP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogMapsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LogMapsTestLogMapsDetailsStartupTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsCodeTest {
    pub base: LogTest,
}

rt::derives!(LogMapsCodeTest, base: LogTest);

impl LogMapsCodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOG_MAPS_CODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogTest::destroy(self); }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        V8_FLAGS.retain_maps_for_n_gc.set(0xFFFFFFF);
        V8_FLAGS.log_maps.set(true);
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
    type_info: ptr::null(),
    slots: LogMapsCodeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsCodeTestLogMapsDetailsCodeTest {
    pub base: LogMapsCodeTest,
}

rt::derives!(LogMapsCodeTestLogMapsDetailsCodeTest, base: LogMapsCodeTest);

impl LogMapsCodeTestLogMapsDetailsCodeTest {
    pub unsafe fn test_body(&self) {
        // Reusing map addresses might cause these tests to fail.
        if V8_FLAGS.gc_global.to_value()
            || V8_FLAGS.stress_compaction.to_value()
            || V8_FLAGS.stress_incremental_marking.to_value()
        {
            return;
        }
        let source = c"\n    // Normal properties overflowing into dict-mode.\n    let a = {};\n    for (let i = 0; i < 500; i++) {\n      a['p'+i] = i\n    };\n    // Constructor / initial maps\n    function Constructor(dictElements=false) {\n      this.a = 1;\n      this.b = 2;\n      this.c = 3;\n      if (dictElements) {\n        this[0xFFFFF] = 1;\n      }\n      this.d = 4;\n      this.e = 5;\n      this.f = 5;\n    }\n    // Keep objects and their maps alive to avoid reusing map addresses.\n    let instances = [];\n    let instance;\n    for (let i =0; i < 500; i++) {\n      instances.push(new Constructor());\n    }\n    // Map deprecation.\n    for (let i =0; i < 500; i++) {\n      instance = new Constructor();\n      instance.d = 1.1;\n      instances.push(instance);\n    }\n    for (let i =0; i < 500; i++) {\n      instance = new Constructor();\n      instance.b = 1.1;\n      instances.push(instance);\n    }\n    for (let i =0; i < 500; i++) {\n      instance = new Constructor();\n      instance.c = Object;\n      instances.push(instance);\n    }\n    // Create instance with dict-elements.\n    instances.push(new Constructor(true));\n\n    // Class\n    class Test {\n      constructor(i) {\n        this.a = 1;\n        this['p'+i] = 1;\n      }\n    };\n    let t = new Test();\n    t.b = 1; t.c = 1; t.d = 3;\n    for (let i = 0; i < 100; i++) {\n      t = new Test(i);\n      instances.push(t);\n    }\n    t.b = {};\n\n    // Anonymous classes\n    function create(value) {\n      return new class {\n        constructor() {\n          this.value = value;\n        }\n      }\n    }\n    for (let i = 0; i < 100; i++) {\n      instances.push(create(i));\n    };\n\n    // Modifying some protoypes.\n    Array.prototype.helper = () => 1;\n    [1,2,3].helper();\n  ".p();
        rt::object!(logger = ScopedLoggerInitializer::construct(self.isolate()));
        self.run_js(source);
        logger.stop_logging();
        validate_map_details_logging(self.isolate(), logger);
    }
}

pub static LOG_MAPS_CODE_TEST_LOG_MAPS_DETAILS_CODE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_log_maps_code_test_log_maps_details_code_test_test_info() {
    *LOG_MAPS_CODE_TEST_LOG_MAPS_DETAILS_CODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LogMapsCodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"LogMapsDetailsCode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/log-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 970)).0), get_type_id_log_maps_code_test(), SuiteApiResolver::<LogMapsCodeTest>::get_set_up_case_or_suite_log_maps_code_test(c"../../test/unittests/logging/log-unittest.cc".p(), 970), SuiteApiResolver::<LogMapsCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/log-unittest.cc".p(), 970), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLogMapsCodeTestLogMapsDetailsCodeTest>(TestFactoryImpl::<LogMapsCodeTestLogMapsDetailsCodeTest>::new_log_maps_code_test_log_maps_details_code_test())).0).release().cast())
    };
}

impl LogMapsCodeTestLogMapsDetailsCodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogMapsCodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOG_MAPS_CODE_TEST_LOG_MAPS_DETAILS_CODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogMapsCodeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LogMapsCodeTestLogMapsDetailsCodeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMapsTestLogMapsDetailsContextsTest {
    pub base: LogMapsTest,
}

rt::derives!(LogMapsTestLogMapsDetailsContextsTest, base: LogMapsTest);

impl LogMapsTestLogMapsDetailsContextsTest {
    pub unsafe fn test_body(&self) {
        // Reusing map addresses might cause these tests to fail.
        if V8_FLAGS.gc_global.to_value()
            || V8_FLAGS.stress_compaction.to_value()
            || V8_FLAGS.stress_incremental_marking.to_value()
        {
            return;
        }
        // Test that all Map details from Maps in the snapshot are logged properly.
        rt::object!(logger = ScopedLoggerInitializer::construct(self.isolate()));
        // Use the default context.
        self.run_js(c"{a:1}".p());
        // Create additional contexts.
        let env1 = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        env1.enter();
        self.run_js(c"{b:1}".p());
        let env2 = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        env2.enter();
        self.run_js(c"{c:1}".p());
        env2.exit();
        env1.exit();
        logger.stop_logging();
        validate_map_details_logging(self.isolate(), logger);
    }
}

pub static LOG_MAPS_TEST_LOG_MAPS_DETAILS_CONTEXTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_log_maps_test_log_maps_details_contexts_test_test_info() {
    *LOG_MAPS_TEST_LOG_MAPS_DETAILS_CONTEXTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LogMapsTest".p(), rt::zeroed!(allocator<i8>))).0), c"LogMapsDetailsContexts".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/log-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1059)).0), get_type_id_log_maps_test(), SuiteApiResolver::<LogMapsTest>::get_set_up_case_or_suite_log_maps_test(c"../../test/unittests/logging/log-unittest.cc".p(), 1059), SuiteApiResolver::<LogMapsTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/log-unittest.cc".p(), 1059), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLogMapsTestLogMapsDetailsContextsTest>(TestFactoryImpl::<LogMapsTestLogMapsDetailsContextsTest>::new_log_maps_test_log_maps_details_contexts_test())).0).release().cast())
    };
}

impl LogMapsTestLogMapsDetailsContextsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogMapsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOG_MAPS_TEST_LOG_MAPS_DETAILS_CONTEXTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogMapsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LogMapsTestLogMapsDetailsContextsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTimerTest {
    pub base: LogTest,
}

rt::derives!(LogTimerTest, base: LogTest);

impl LogTimerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOG_TIMER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogTest::destroy(self); }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        V8_FLAGS.log_timer_events.set(true);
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
    type_info: ptr::null(),
    slots: LogTimerTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTimerTestConsoleTimeEventsTest {
    pub base: LogTimerTest,
}

rt::derives!(LogTimerTestConsoleTimeEventsTest, base: LogTimerTest);

impl LogTimerTestConsoleTimeEventsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(logger = ScopedLoggerInitializer::construct(self.isolate()));
        {
            // setup console global.
            let _scope = rt::scoped(HandleScope::new(self.isolate()));
            let name = String::new_from_utf8_literal_with_type::<8, 8>(
                self.isolate(),
                Ptr::new(rt::literal(b"console\0")),
                NewStringType::Internalized,
            );
            let context = self.isolate().get_current_context();
            let console = Ptr::to(&mut context.get_extras_binding_object().get(context, Local::from_local(name)))
                .to_local_checked();
            Ptr::to(&mut context.global().set(context, Local::from_local(name), console)).from_just_move();
        }
        // Test that console time events are properly logged
        let source_text = c"console.time();console.timeEnd();console.timeLog();console.time('timerEvent1');console.timeEnd('timerEvent1');console.timeLog('timerEvent2');console.timeLog('timerEvent3');".p();
        self.run_js(source_text);
        logger.stop_logging();
        rt::scoped!(
            VectorStringVector,
            lines = {
                rt::temp!(t, [string; 1]);
                rt::temp!(t_2, [string; 1]);
                rt::temp!(t_3, [string; 1]);
                rt::temp!(t_4, [string; 1]);
                rt::temp!(t_5, [string; 1]);
                rt::temp!(t_6, [string; 1]);
                rt::temp!(t_7, [string; 1]);
                rt::temp!(t_8, [vector<string, allocator<string>>; 7]);
                let a = t_8.p().cast::<vector<string, allocator<string>>>();
                *t.p().m() = [string::with_value(c"timer-event-start,default,".p(), rt::zeroed!(allocator<i8>))];
                *a.m() = vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t.live().raw()));
                *t_2.p().m() = [string::with_value(c"timer-event-end,default,".p(), rt::zeroed!(allocator<i8>))];
                *a.add(1).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_2.live().raw()));
                *t_3.p().m() = [string::with_value(c"timer-event,default,".p(), rt::zeroed!(allocator<i8>))];
                *a.add(2).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_3.live().raw()));
                *t_4.p().m() = [string::with_value(c"timer-event-start,timerEvent1,".p(), rt::zeroed!(allocator<i8>))];
                *a.add(3).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_4.live().raw()));
                *t_5.p().m() = [string::with_value(c"timer-event-end,timerEvent1,".p(), rt::zeroed!(allocator<i8>))];
                *a.add(4).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_5.live().raw()));
                *t_6.p().m() = [string::with_value(c"timer-event,timerEvent2,".p(), rt::zeroed!(allocator<i8>))];
                *a.add(5).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_6.live().raw()));
                *t_7.p().m() = [string::with_value(c"timer-event,timerEvent3,".p(), rt::zeroed!(allocator<i8>))];
                *a.add(6).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_7.live().raw()));
                VectorStringVector::from_initializer_list_initializer_list(initializer_list::<
                    vector<string, allocator<string>>,
                >::of(t_8.live().raw()))
            }
        );
        check!(logger.contains_lines_in_order(lines.p(), 0), c"logger.ContainsLinesInOrder(lines)");
    }
}

pub static LOG_TIMER_TEST_CONSOLE_TIME_EVENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_log_timer_test_console_time_events_test_test_info() {
    *LOG_TIMER_TEST_CONSOLE_TIME_EVENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LogTimerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ConsoleTimeEvents".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/logging/log-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1094,
                ))
                .0,
            ),
            get_type_id_log_timer_test(),
            SuiteApiResolver::<LogTimerTest>::get_set_up_case_or_suite_log_timer_test(
                c"../../test/unittests/logging/log-unittest.cc".p(),
                1094,
            ),
            SuiteApiResolver::<LogTimerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-unittest.cc".p(),
                1094,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLogTimerTestConsoleTimeEventsTest>(
                    TestFactoryImpl::<LogTimerTestConsoleTimeEventsTest>::new_log_timer_test_console_time_events_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LogTimerTestConsoleTimeEventsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogTimerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOG_TIMER_TEST_CONSOLE_TIME_EVENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogTimerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LogTimerTestConsoleTimeEventsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogFunctionEventsTest {
    pub base: LogTest,
}

rt::derives!(LogFunctionEventsTest, base: LogTest);

impl LogFunctionEventsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOG_FUNCTION_EVENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogTest::destroy(self); }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        V8_FLAGS.log_function_events.set(true);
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
        type_info: ptr::null(),
        slots: LogFunctionEventsTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogFunctionEventsTestLogFunctionEventsTest {
    pub base: LogFunctionEventsTest,
}

rt::derives!(LogFunctionEventsTestLogFunctionEventsTest, base: LogFunctionEventsTest);

impl LogFunctionEventsTestLogFunctionEventsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(logger = ScopedLoggerInitializer::construct(self.isolate()));
        // Run some warmup code to help ignoring existing log entries.
        self.run_js(c"function warmUp(a) { let b = () => 1; return function(c) { return a+b+c; };};warmUp(1)(2);(function warmUpEndMarkerFunction(){})();".p());
        let source_text = c"function lazyNotExecutedFunction() { return 'lazy' };function lazyFunction() {   function lazyInnerFunction() { return 'lazy' };  return lazyInnerFunction;};let innerFn = lazyFunction();innerFn();(function eagerFunction(){ return 'eager' })();function Foo() { this.foo = function(){}; };let i = new Foo(); i.foo();".p();
        self.run_js(source_text);
        logger.stop_logging();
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
        rt::scoped!(
            VectorStringVector,
            lines = {
                rt::temp!(t, [string; 1]);
                rt::temp!(t_2, [string; 1]);
                rt::temp!(t_3, [string; 2]);
                rt::temp!(t_4, [string; 2]);
                rt::temp!(t_5, [string; 2]);
                rt::temp!(t_6, [string; 2]);
                rt::temp!(t_7, [string; 1]);
                rt::temp!(t_8, [string; 1]);
                rt::temp!(t_9, [string; 2]);
                rt::temp!(t_10, [string; 2]);
                rt::temp!(t_11, [string; 2]);
                rt::temp!(t_12, [string; 2]);
                rt::temp!(t_13, [string; 2]);
                rt::temp!(t_14, [string; 2]);
                rt::temp!(t_15, [string; 2]);
                rt::temp!(t_16, [string; 2]);
                rt::temp!(t_17, [string; 2]);
                rt::temp!(t_18, [vector<string, allocator<string>>; 17]);
                let a = t_18.p().cast::<vector<string, allocator<string>>>();
                *t.p().m() = [string::with_value(c"script,create".p(), rt::zeroed!(allocator<i8>))];
                *a.m() = vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t.live().raw()));
                *t_2.p().m() = [string::with_value(c"script-details".p(), rt::zeroed!(allocator<i8>))];
                *a.add(1).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_2.live().raw()));
                *t_3.p().m() = [
                    string::with_value(c"function,preparse-".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c",lazyNotExecutedFunction".p(), rt::zeroed!(allocator<i8>)),
                ];
                *a.add(2).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_3.live().raw()));
                *t_4.p().m() = [
                    string::with_value(c"function,preparse-".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c",lazyFunction".p(), rt::zeroed!(allocator<i8>)),
                ];
                *a.add(3).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_4.live().raw()));
                *t_5.p().m() = [
                    string::with_value(c"function,full-parse,".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c",eagerFunction".p(), rt::zeroed!(allocator<i8>)),
                ];
                *a.add(4).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_5.live().raw()));
                *t_6.p().m() = [
                    string::with_value(c"function,preparse-".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c",Foo".p(), rt::zeroed!(allocator<i8>)),
                ];
                *a.add(5).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_6.live().raw()));
                *t_7.p().m() = [string::with_value(c"function,parse-script,".p(), rt::zeroed!(allocator<i8>))];
                *a.add(6).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_7.live().raw()));
                *t_8.p().m() = [string::with_value(c"function,interpreter,".p(), rt::zeroed!(allocator<i8>))];
                *a.add(7).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_8.live().raw()));
                *t_9.p().m() = [
                    string::with_value(c"function,interpreter,".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c",eagerFunction".p(), rt::zeroed!(allocator<i8>)),
                ];
                *a.add(8).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_9.live().raw()));
                *t_10.p().m() = [
                    string::with_value(c"function,parse-function,".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c",lazyFunction".p(), rt::zeroed!(allocator<i8>)),
                ];
                *a.add(9).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_10.live().raw()));
                *t_11.p().m() = [
                    string::with_value(c"function,interpreter,".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c",lazyFunction".p(), rt::zeroed!(allocator<i8>)),
                ];
                *a.add(10).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_11.live().raw()));
                *t_12.p().m() = [
                    string::with_value(c"function,parse-function,".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c",lazyInnerFunction".p(), rt::zeroed!(allocator<i8>)),
                ];
                *a.add(11).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_12.live().raw()));
                *t_13.p().m() = [
                    string::with_value(c"function,interpreter,".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c",lazyInnerFunction".p(), rt::zeroed!(allocator<i8>)),
                ];
                *a.add(12).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_13.live().raw()));
                *t_14.p().m() = [
                    string::with_value(c"function,parse-function,".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c",Foo".p(), rt::zeroed!(allocator<i8>)),
                ];
                *a.add(13).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_14.live().raw()));
                *t_15.p().m() = [
                    string::with_value(c"function,interpreter,".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c",Foo".p(), rt::zeroed!(allocator<i8>)),
                ];
                *a.add(14).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_15.live().raw()));
                *t_16.p().m() = [
                    string::with_value(c"function,parse-function,".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c",Foo.foo".p(), rt::zeroed!(allocator<i8>)),
                ];
                *a.add(15).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_16.live().raw()));
                *t_17.p().m() = [
                    string::with_value(c"function,interpreter,".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c",Foo.foo".p(), rt::zeroed!(allocator<i8>)),
                ];
                *a.add(16).m() =
                    vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_17.live().raw()));
                VectorStringVector::from_initializer_list_initializer_list(initializer_list::<
                    vector<string, allocator<string>>,
                >::of(t_18.live().raw()))
            }
        );
        check!(logger.contains_lines_in_order(lines.p(), 0), c"logger.ContainsLinesInOrder(lines)");
    }
}

pub static LOG_FUNCTION_EVENTS_TEST_LOG_FUNCTION_EVENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_log_function_events_test_log_function_events_test_test_info() {
    *LOG_FUNCTION_EVENTS_TEST_LOG_FUNCTION_EVENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LogFunctionEventsTest".p(), rt::zeroed!(allocator<i8>))).0), c"LogFunctionEvents".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/log-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1138)).0), get_type_id_log_function_events_test(), SuiteApiResolver::<LogFunctionEventsTest>::get_set_up_case_or_suite_log_function_events_test(c"../../test/unittests/logging/log-unittest.cc".p(), 1138), SuiteApiResolver::<LogFunctionEventsTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/log-unittest.cc".p(), 1138), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLogFunctionEventsTestLogFunctionEventsTest>(TestFactoryImpl::<LogFunctionEventsTestLogFunctionEventsTest>::new_log_function_events_test_log_function_events_test())).0).release().cast())
    };
}

impl LogFunctionEventsTestLogFunctionEventsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogFunctionEventsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOG_FUNCTION_EVENTS_TEST_LOG_FUNCTION_EVENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogFunctionEventsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LogFunctionEventsTestLogFunctionEventsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogTestBuiltinsNotLoggedAsLazyCompileTest {
    pub base: LogTest,
}

rt::derives!(LogTestBuiltinsNotLoggedAsLazyCompileTest, base: LogTest);

impl LogTestBuiltinsNotLoggedAsLazyCompileTest {
    pub unsafe fn test_body(&self) {
        rt::object!(logger = ScopedLoggerInitializer::construct(self.isolate()));
        logger.log_code_objects();
        logger.log_compiled_functions();
        logger.stop_logging();
        let i_isolate = logger.i_isolate();
        let builtin = <DirectHandle<Code>>::from_handle(i_isolate.builtins().code_handle(builtin::BooleanConstructor));
        rt::local!(buffer, array<i8, 100>);
        // Should only be logged as "Builtin" with a name, never as "Function".
        snprintf(
            span::from_array_mut(buffer),
            c",0x%lx,%d,BooleanConstructor".p(),
            rt::va!(builtin.instruction_start(), builtin.instruction_size()),
        );
        const { assert!(CodeKind::BUILTIN as i32 == 3, "Update ',3,' below to proper value") };
        check!(
            logger.contains_line(
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(c"code-creation,Builtin,3,".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(buffer.data_mut(), rt::zeroed!(allocator<i8>))
                        ])
                        .0
                    )))
                    .0
                ),
                0
            ),
            c"logger.ContainsLine( {\"code-creation,Builtin,3,\", std::string(buffer.data())})"
        );
        snprintf(
            span::from_array_mut(buffer),
            c",0x%lx,%d,".p(),
            rt::va!(builtin.instruction_start(), builtin.instruction_size()),
        );
        check!(
            !logger.contains_line(
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(c"code-creation,JS,3,".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(buffer.data_mut(), rt::zeroed!(allocator<i8>))
                        ])
                        .0
                    )))
                    .0
                ),
                0
            ),
            c"!logger.ContainsLine( {\"code-creation,JS,3,\", std::string(buffer.data())})"
        );
    }
}

pub static LOG_TEST_BUILTINS_NOT_LOGGED_AS_LAZY_COMPILE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_log_test_builtins_not_logged_as_lazy_compile_test_test_info() {
    *LOG_TEST_BUILTINS_NOT_LOGGED_AS_LAZY_COMPILE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LogTest".p(), rt::zeroed!(allocator<i8>))).0), c"BuiltinsNotLoggedAsLazyCompile".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/log-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1207)).0), get_type_id_log_test(), SuiteApiResolver::<LogTest>::get_set_up_case_or_suite_log_test(c"../../test/unittests/logging/log-unittest.cc".p(), 1207), SuiteApiResolver::<LogTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/log-unittest.cc".p(), 1207), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLogTestBuiltinsNotLoggedAsLazyCompileTest>(TestFactoryImpl::<LogTestBuiltinsNotLoggedAsLazyCompileTest>::new_log_test_builtins_not_logged_as_lazy_compile_test())).0).release().cast())
    };
}

impl LogTestBuiltinsNotLoggedAsLazyCompileTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LogTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOG_TEST_BUILTINS_NOT_LOGGED_AS_LAZY_COMPILE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LogTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LogTestBuiltinsNotLoggedAsLazyCompileTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
