// Copyright 2008 the V8 project authors. All rights reserved.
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
// From test/cctest/cctest.cc, test/cctest/cctest.h

use std::ptr;
use crate::imports::{stderr, strcmp};
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, MessageLoopBehavior, PriorityMode};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_extension::Extension;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_initialization::V8;
use crate::include::v8_internal::{Internals, ValueHelper};
use crate::include::v8_isolate::{CreateParams, Isolate};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_locker::Locker;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_persistent_handle::Persistent;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, JobHandle, JobTask, PageAllocator, Platform, ScopedBlockingCall,
    ScopedBoostablePriority, Task, TaskPriority, TaskRunner, ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_primitive::{BigInt, Integer, NewStringType, Number, String, Symbol, Utf8Value};
use crate::include::v8_script::{
    NoCacheReason, Script, ScriptCompiler, ScriptCompilerCompileOptions, ScriptCompilerSource, ScriptStreamingTask,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{CcTestMapType, MapIteratorCcTest, eq_tree_const_iterator, ne_tree_const_iterator};
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::source_location::source_location;
use crate::lib::span::span;
use crate::lib::string::{CharTraitsU16, add_str, add_string, string, strrchr};
use crate::lib::string_view::string_view;
use crate::lib::tree::TreeNodeCcTest;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::api::api::register_extension;
use crate::src::base::atomicops::{relaxed_load_i32, relaxed_store_i32};
use crate::src::base::bounds::is_in_range;
use crate::src::base::enum_set::CcTestExtensionFlags;
use crate::src::base::lazy_instance::{DefaultConstructTrait, LazyInstanceImpl};
use crate::src::base::logging::{
    check, check_eq, check_ge, check_le, check_not_null, check_null, check_with_msg, unimplemented, v8_fatal,
};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::strings::snprintf;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::compiler::{ClearExceptionFlag, Compiler};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::debug::debug_interface::{DEBUG_DELEGATE_VTABLE, DebugDelegate, set_debug_delegate};
use crate::src::execution::isolate;
use crate::src::flags::flags::{ExitBehavior, FlagList, HelpOptions, V8_FLAGS};
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::heap::cppgc_internal::platform::{initialize_process, shutdown_process};
use crate::src::heap::heap::Heap;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::init::v8;
use crate::src::libplatform::default_platform::{new_default_platform, pump_message_loop};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::sandbox::hardware_support::hardware_sandboxing_disabled_or_supports_signal_delivery_in_sandbox;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::utils::allocation::{delete_array, new_array, str_dup};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::cctest::copies::lib::memory::{make_unique_print_extension, make_unique_profiler_extension};
use crate::test_::cctest::copies::lib::source_location::{SOURCE_LOCATION_IMPL_134_VALUE, SOURCE_LOCATION_IMPL_69_VALUE};
use crate::test_::cctest::copies::lib::unordered_map::UnorderedMapCcTest;
use rt::{Place as _, Ptr, Text as _};

impl CcTestExtensionId {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::MaxExtensions as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CcTestExtensionId {
    GC_EXTENSION_ID,
    PRINT_EXTENSION_ID,
    PROFILER_EXTENSION_ID,
    MaxExtensions,
}

pub static EXTENSION_NAME: rt::Const<[Ptr<i8>; 3]> =
    rt::Const::new([Ptr::new(c"v8/gc".as_ptr()), Ptr::new(c"v8/print".as_ptr()), Ptr::new(c"v8/profiler".as_ptr())]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CcTest {
    pub callback: Option<unsafe fn()>,
    pub initialize: bool,
    pub custom_v8_flags: string,
    pub test_platform_factory: Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>>,
}

impl CcTest {
    #[inline]
    pub unsafe fn destroy(&self) { self.custom_v8_flags.destroy(); }

    #[inline]
    pub unsafe fn isolate() -> Ptr<Isolate> {
        check_not_null!(*CC_TEST_ISOLATE.p(), c"(isolate_) != nullptr");
        relaxed_store_i32(ISOLATE_USED.p().raw(), 1);
        *CC_TEST_ISOLATE.p()
    }

    #[inline]
    pub unsafe fn init_isolate_once() -> Ptr<isolate::Isolate> {
        if !*INITIALIZE_CALLED.p() {
            Self::initialize_vm();
        }
        Self::i_isolate()
    }

    #[inline]
    pub unsafe fn i_isolate() -> Ptr<isolate::Isolate> { Self::isolate().cast() }

    #[inline]
    pub unsafe fn default_platform() -> Ptr<Platform> { *DEFAULT_PLATFORM.p() }

    #[inline]
    pub unsafe fn array_buffer_allocator() -> Ptr<ArrayBufferAllocator> { *CC_TEST_ALLOCATOR.p() }

    #[inline]
    pub unsafe fn set_array_buffer_allocator(allocator: Ptr<ArrayBufferAllocator>) {
        *CC_TEST_ALLOCATOR.p().m() = allocator;
    }

    /// Helper function to configure a context.
    /// Must be in a HandleScope.
    #[inline]
    pub unsafe fn new_context(isolate: Ptr<Isolate>) -> Local<Context> {
        Self::new_context_cc_test_extension_id(initializer_list::new(), isolate)
    }

    #[inline]
    pub unsafe fn new_context_cc_test_extension_id(
        extensions: initializer_list<CcTestExtensionId>,
        isolate: Ptr<Isolate>,
    ) -> Local<Context> {
        Self::new_context_cc_test_extension_flags(CcTestExtensionFlags::from_initializer_list(extensions), isolate)
    }
}

impl rt::Destroy for CcTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut CcTest) { CcTest::destroy(&*this) }
}

/// Switches between all the Api tests using the threading support.
/// In order to get a surprising but repeatable pattern of thread
/// switching it has extra semaphores to control the order in which
/// the tests alternate, not relying solely on the big V8 lock.
///
/// A test is augmented with calls to ApiTestFuzzer::fuzz() in its
/// callbacks.  This will have no effect when we are not running the
/// thread fuzzing test.  In the thread fuzzing test it will
/// pseudorandomly select a successor thread and switch execution
/// to that thread, suspending the current test.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiTestFuzzer {
    pub base: SandboxableThread,
    pub test_number: i32,
    pub gate: Semaphore,
    pub active: bool,
}

rt::derives!(ApiTestFuzzer, base: SandboxableThread);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PartOfTest {
    FIRST_PART,
    SECOND_PART,
    THIRD_PART,
    FOURTH_PART,
    FIFTH_PART,
    SIXTH_PART,
    SEVENTH_PART,
    EIGHTH_PART,
}

impl PartOfTest {
    pub const LAST_PART: Self = Self::EIGHTH_PART;
}

impl ApiTestFuzzer {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ApiTestFuzzerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(API_TEST_FUZZER_VTABLE));
        self.gate.destroy();
        SandboxableThread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, num: i32) {
        SandboxableThread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ApiTestFuzzer".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(API_TEST_FUZZER_VTABLE));
        self.m().test_number = num;
        self.gate.construct(0);
        self.m().active = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiTestFuzzerVtable {
    pub destroy: unsafe fn(*mut ApiTestFuzzer),
    pub delete: unsafe fn(*mut ApiTestFuzzer),
    pub run: unsafe fn(*mut ApiTestFuzzer),
    pub notify_started_and_dispatch: unsafe fn(*mut ApiTestFuzzer),
    pub dispatch: unsafe fn(*mut ApiTestFuzzer),
}

pub static API_TEST_FUZZER_VTABLE: rt::Const<(rt::VTable<ApiTestFuzzerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ApiTestFuzzerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterThreadedTest {
    pub callback: Option<unsafe fn()>,
    pub name: Ptr<i8>,
}

impl RegisterThreadedTest {
    #[inline]
    pub unsafe fn construct(&self, callback: Option<unsafe fn()>, name: Ptr<i8>) {
        self.m().callback = callback;
        self.m().name = name;
        REGISTER_THREADED_TEST_TESTS.p().push_back_move(self.p());
    }

    #[inline]
    pub unsafe fn count() -> i32 { REGISTER_THREADED_TEST_TESTS.p().size() as i32 }

    #[inline]
    pub unsafe fn nth(i: i32) -> Ptr<Self> {
        rt::dcheck!(0 <= i);
        rt::dcheck!(i < Self::count());
        // Added tests used to be prepended to a linked list and therefore the last
        // one to be added was at index 0. This ensures that we keep this behavior.
        *REGISTER_THREADED_TEST_TESTS.p().index_mut(Self::count().wrapping_sub(i).wrapping_sub(1) as usize)
    }

    #[inline]
    pub unsafe fn callback(self) -> Option<unsafe fn()> { self.callback }

    #[inline]
    pub unsafe fn name(self) -> Ptr<i8> { self.name }
}

/// A LocalContext holds a reference to a v8::Context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalContext {
    pub vptr: Ptr<rt::Table>,
    pub context: Persistent<Context>,
    pub isolate: Ptr<Isolate>,
}

impl LocalContext {
    #[inline]
    pub unsafe fn construct_with_isolate(
        &self,
        isolate: Ptr<Isolate>,
        extensions: Ptr<ExtensionConfiguration>,
        global_template: Local<ObjectTemplate>,
        global_object: Local<Value>,
    ) {
        self.m().vptr = Ptr::new(rt::table!(LOCAL_CONTEXT_VTABLE));
        self.m().context = Persistent::<Context>::new();
        self.m().isolate = isolate;
        self.initialize(extensions, global_template, global_object);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        extensions: Ptr<ExtensionConfiguration>,
        global_template: Local<ObjectTemplate>,
        global_object: Local<Value>,
    ) {
        self.construct_with_isolate(CcTest::isolate(), extensions, global_template, global_object);
    }

    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<Context> { ValueHelper::handle_as_value_persistent(self.context.p()) }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<Context> { self.arrow() }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn i_isolate(&self) -> Ptr<isolate::Isolate> { self.isolate.cast() }

    #[inline]
    pub unsafe fn local(&self) -> Local<Context> { Local::make_persistent_base(self.isolate, self.context.base.p()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalContextVtable {
    pub destroy: unsafe fn(*mut LocalContext),
    pub delete: unsafe fn(*mut LocalContext),
}

impl rt::Destroy for LocalContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalContext) { LocalContext::destroy(&*this) }
}

pub static LOCAL_CONTEXT_VTABLE: rt::Const<(rt::VTable<LocalContextVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LocalContextVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[inline]
pub unsafe fn ascii_to_two_byte_string(source: Ptr<i8>) -> Ptr<u16> {
    let array_length: usize = rt::strlen(source).wrapping_add(1);
    let converted = new_array::<u16>(array_length);
    for i in 0..array_length {
        *converted.add(i).m() = *source.add(i) as u16;
    }
    converted
}

#[inline]
pub unsafe fn ascii_to_two_byte_string_u16(source: Ptr<u16>, length_out: Ptr<usize>) -> Ptr<u16> {
    let array_length = CharTraitsU16::length(source).wrapping_add(1);
    let converted = new_array::<u16>(array_length);
    for i in 0..array_length {
        *converted.add(i).m() = *source.add(i);
    }
    if !length_out.is_null() {
        *length_out.m() = array_length.wrapping_sub(1);
    }
    converted
}

#[inline]
pub unsafe fn v8_num(x: f64) -> Local<Number> { Number::make_f64(Isolate::get_current(), x) }

#[inline]
pub unsafe fn v8_int(x: i32) -> Local<Integer> { Integer::make(Isolate::get_current(), x) }

#[inline]
pub unsafe fn v8_uint(x: u32) -> Local<Integer> { Integer::new_from_unsigned(Isolate::get_current(), x) }

#[inline]
pub unsafe fn v8_bigint(x: isize) -> Local<BigInt> { BigInt::make(Isolate::get_current(), x) }

#[inline]
pub unsafe fn v8_str(x: Ptr<i8>) -> Local<String> {
    Ptr::to(&mut String::new_from_utf8(Isolate::get_current(), x, NewStringType::Normal, -1)).to_local_checked()
}

#[inline]
pub unsafe fn v8_str_isolate(isolate: Ptr<Isolate>, x: Ptr<i8>) -> Local<String> {
    Ptr::to(&mut String::new_from_utf8(isolate, x, NewStringType::Normal, -1)).to_local_checked()
}

#[inline]
pub unsafe fn v8_symbol(name: Ptr<i8>) -> Local<Symbol> { Symbol::make(Isolate::get_current(), v8_str(name)) }

#[inline]
pub unsafe fn v8_compile(x: Local<String>) -> Local<Script> {
    let mut result = Local::<Script>::new();
    check!(
        Script::compile(Isolate::get_current().get_current_context(), x, Ptr::null()).to_local(result.p()),
        c"v8::Script::Compile(v8::Isolate::GetCurrent()->GetCurrentContext(), x) .ToLocal(&result)"
    );
    result
}

#[inline]
pub unsafe fn v8_compile_str(x: Ptr<i8>) -> Local<Script> { v8_compile(v8_str(x)) }

#[inline]
pub unsafe fn v8_try_compile(x: Local<String>) -> MaybeLocal<Script> {
    Script::compile(Isolate::get_current().get_current_context(), x, Ptr::null())
}

#[inline]
pub unsafe fn v8_try_compile_str(x: Ptr<i8>) -> MaybeLocal<Script> { v8_try_compile(v8_str(x)) }

#[inline]
pub unsafe fn compile_with_origin(
    source: Local<String>,
    origin_url: Local<String>,
    is_shared_cross_origin: bool,
) -> Local<Script> {
    let isolate = Isolate::get_current();
    rt::local!(
        origin = ScriptOrigin::construct(
            Local::from_local(origin_url),
            0,
            0,
            is_shared_cross_origin,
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
        script_source = ScriptCompilerSource::with_origin(source, origin, Ptr::null(), Ptr::null())
    );
    Ptr::to(&mut ScriptCompiler::compile(
        isolate.get_current_context(),
        script_source.p(),
        ScriptCompiler::NO_COMPILE_OPTIONS,
        NoCacheReason::NoCacheNoReason,
    ))
    .to_local_checked()
}

#[inline]
pub unsafe fn compile_with_origin_str(
    source: Local<String>,
    origin_url: Ptr<i8>,
    is_shared_cross_origin: bool,
) -> Local<Script> {
    compile_with_origin(source, v8_str(origin_url), is_shared_cross_origin)
}

#[inline]
pub unsafe fn compile_with_origin_str_str(
    source: Ptr<i8>,
    origin_url: Ptr<i8>,
    is_shared_cross_origin: bool,
) -> Local<Script> {
    compile_with_origin(v8_str(source), v8_str(origin_url), is_shared_cross_origin)
}

/// Helper functions that compile and run the source.
#[inline]
pub unsafe fn compile_run_context(context: Local<Context>, source: Ptr<i8>) -> MaybeLocal<Value> {
    Ptr::to(&mut Script::compile(context, v8_str(source), Ptr::null())).to_local_checked().run(context)
}

#[inline]
pub unsafe fn compile_run_checked(isolate: Ptr<Isolate>, source: Ptr<i8>) -> Local<Value> {
    let source_string =
        Ptr::to(&mut String::new_from_utf8(isolate, source, NewStringType::Normal, -1)).to_local_checked();
    let context = isolate.get_current_context();
    let script = Ptr::to(&mut Script::compile(context, source_string, Ptr::null())).to_local_checked();
    Ptr::to(&mut script.run(context)).to_local_checked()
}

#[inline]
pub unsafe fn compile_run(source: Local<String>) -> Local<Value> {
    let mut result = Local::<Value>::new();
    if v8_compile(source).run(Isolate::get_current().get_current_context()).to_local(result.p()) {
        return result;
    }
    Local::new()
}

/// Helper functions that compile and run the source.
#[inline]
pub unsafe fn compile_run_str(source: Ptr<i8>) -> Local<Value> { compile_run(v8_str(source)) }

#[inline]
pub unsafe fn v8_run_int32value(script: Local<Script>) -> i32 {
    let isolate = Isolate::get_current();
    let context = isolate.get_current_context();
    Ptr::to(&mut Ptr::to(&mut script.run(context)).to_local_checked().int32_value(context)).from_just_move()
}

#[inline]
pub unsafe fn v8_run_int32(source: Ptr<i8>) -> i32 {
    let isolate = Isolate::get_current();
    let context = isolate.get_current_context();
    Ptr::to(&mut compile_run_checked(isolate, source).int32_value(context)).from_just_move()
}

#[inline]
pub unsafe fn v8_run_bool(source: Ptr<i8>) -> bool {
    let isolate = Isolate::get_current();
    compile_run_checked(isolate, source).boolean_value(isolate)
}

#[inline]
pub unsafe fn compile_run_context_script_compiler_source(
    context: Local<Context>,
    script_source: Ptr<ScriptCompilerSource>,
    options: ScriptCompilerCompileOptions,
) -> Local<Value> {
    let mut result = Local::<Value>::new();
    if Ptr::to(&mut ScriptCompiler::compile(context, script_source, options, NoCacheReason::NoCacheNoReason))
        .to_local_checked()
        .run(context)
        .to_local(result.p())
    {
        return result;
    }
    Local::new()
}

/// Helper functions that compile and run the source with given origin.
#[inline]
pub unsafe fn compile_run_with_origin_str_with_line_number(
    source: Ptr<i8>,
    origin_url: Ptr<i8>,
    line_number: i32,
    column_number: i32,
) -> Local<Value> {
    let isolate = Isolate::get_current();
    let context = isolate.get_current_context();
    rt::local!(
        origin = ScriptOrigin::construct(
            Local::from_local(v8_str(origin_url)),
            line_number,
            column_number,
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
        script_source = ScriptCompilerSource::with_origin(v8_str(source), origin, Ptr::null(), Ptr::null())
    );
    compile_run_context_script_compiler_source(context, script_source.p(), 0)
}

#[inline]
pub unsafe fn compile_run_with_origin(source: Local<String>, origin_url: Ptr<i8>) -> Local<Value> {
    let isolate = Isolate::get_current();
    let context = isolate.get_current_context();
    rt::scoped!(
        ScriptCompilerSource,
        script_source = {
            let mut t = rt::room!(ScriptOrigin);
            t.construct(
                Local::from_local(v8_str(origin_url)),
                0,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new(),
            );
            ScriptCompilerSource::with_origin(source, t.p(), Ptr::null(), Ptr::null())
        }
    );
    compile_run_context_script_compiler_source(context, script_source.p(), 0)
}

#[inline]
pub unsafe fn compile_run_with_origin_str(source: Ptr<i8>, origin_url: Ptr<i8>) -> Local<Value> {
    compile_run_with_origin(v8_str(source), origin_url)
}

/// Run a ScriptStreamingTask in a separate thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamerThread {
    pub base: Thread,
    pub task: Ptr<ScriptStreamingTask>,
}

rt::derives!(StreamerThread, base: Thread);

impl StreamerThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn start_thread_for_task_and_join(task: Ptr<ScriptStreamingTask>, i_isolate: Ptr<isolate::Isolate>) {
        rt::object!(thread = Self::construct(task));
        check!(thread.start(), c"thread.Start()");
        i_isolate.main_thread_local_heap().execute_while_parked(StartThreadForTaskAndJoinClosure { thread });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartThreadForTaskAndJoinClosure {
    pub thread: Ptr<StreamerThread>,
}

impl StartThreadForTaskAndJoinClosure {
    #[inline]
    pub unsafe fn call(&self) { self.thread.join(); }
}

impl StreamerThread {
    #[inline]
    pub unsafe fn construct(&self, task: Ptr<ScriptStreamingTask>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::new()));
        self.m().vptr = Ptr::new(rt::table!(STREAMER_THREAD_VTABLE));
        self.m().task = task;
    }

    #[inline]
    pub unsafe fn run(&self) { self.task.run(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamerThreadVtable {
    pub destroy: unsafe fn(*mut StreamerThread),
    pub delete: unsafe fn(*mut StreamerThread),
    pub run: unsafe fn(*mut StreamerThread),
    pub notify_started_and_dispatch: unsafe fn(*mut StreamerThread),
    pub dispatch: unsafe fn(*mut StreamerThread),
}

impl rt::Destroy for StreamerThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut StreamerThread) { StreamerThread::destroy(&*this) }
}

pub static STREAMER_THREAD_VTABLE: rt::Const<(rt::VTable<StreamerThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StreamerThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

#[inline]
pub unsafe fn expect_string(code: Ptr<i8>, expected: Ptr<i8>) {
    let result = compile_run_str(code);
    check!(result.is_string(), c"result->IsString()");
    rt::object!(utf8 = Utf8Value::construct(Isolate::get_current(), result));
    check_eq!(0, strcmp(expected.raw(), (*utf8).deref_mut().raw()), c"0 == strcmp(expected, *utf8)");
}

#[inline]
pub unsafe fn expect_int32(code: Ptr<i8>, expected: i32) {
    let result = compile_run_str(code);
    check!(result.is_int32(), c"result->IsInt32()");
    check_eq!(
        expected,
        Ptr::to(&mut result.int32_value(Isolate::get_current().get_current_context())).from_just_move(),
        c"expected == result->Int32Value(v8::Isolate::GetCurrent()->GetCurrentContext()) .FromJust()"
    );
}

#[inline]
pub unsafe fn expect_boolean(code: Ptr<i8>, expected: bool) {
    let result = compile_run_str(code);
    check!(result.is_boolean(), c"result->IsBoolean()");
    check_eq!(
        expected,
        result.boolean_value(Isolate::get_current()),
        c"expected == result->BooleanValue(v8::Isolate::GetCurrent())"
    );
}

#[inline]
pub unsafe fn expect_true(code: Ptr<i8>) { expect_boolean(code, true); }

#[inline]
pub unsafe fn expect_false(code: Ptr<i8>) { expect_boolean(code, false); }

#[inline]
pub unsafe fn expect_object(code: Ptr<i8>, expected: Local<Value>) {
    let result = compile_run_str(code);
    check!(result.same_value(expected), c"result->SameValue(expected)");
}

#[inline]
pub unsafe fn expect_undefined(code: Ptr<i8>) {
    let result = compile_run_str(code);
    check!(result.is_undefined(), c"result->IsUndefined()");
}

#[inline]
pub unsafe fn check_double_equals(expected: f64, actual: f64) {
    let epsilon: f64 = 1e-10;
    check_le!(expected, actual + epsilon, c"expected <= actual + kEpsilon");
    check_ge!(expected, actual - epsilon, c"expected >= actual - kEpsilon");
}

pub static DUMMY_DELEGATE: rt::Global<DebugDelegate> =
    rt::Global::new(DebugDelegate { vptr: Ptr::new(rt::table!(DEBUG_DELEGATE_VTABLE)) });

#[inline]
pub unsafe fn enable_debugger(isolate: Ptr<Isolate>) { set_debug_delegate(isolate, DUMMY_DELEGATE.p()); }

#[inline]
pub unsafe fn disable_debugger(isolate: Ptr<Isolate>) { set_debug_delegate(isolate, Ptr::null()); }

#[inline]
pub unsafe fn empty_message_queues(isolate: Ptr<Isolate>) {
    while pump_message_loop(CcTest::default_platform(), isolate, MessageLoopBehavior::DoNotWait) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializedHandleScope {
    pub main_isolate: Ptr<isolate::Isolate>,
    pub initialized_handle_scope_impl:
        unique_ptr<InitializedHandleScopeImpl, default_delete<InitializedHandleScopeImpl>>,
}

impl InitializedHandleScope {
    /// Prefixing the below with main_ reduces a lot of naming clashes.
    #[inline]
    pub unsafe fn main_isolate(&self) -> Ptr<isolate::Isolate> { self.main_isolate }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleAndZoneScope {
    pub base: InitializedHandleScope,
    pub allocator: AccountingAllocator,
    pub main_zone: unique_ptr<Zone, default_delete<Zone>>,
}

rt::derives!(HandleAndZoneScope, base: InitializedHandleScope);

/// This is a base class that can be overridden to implement a test platform. It
/// delegates all operations to the default platform.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPlatform {
    pub base: Platform,
}

rt::derives!(TestPlatform, base: Platform);

impl TestPlatform {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TestPlatformVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Platform::destroy(self); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Platform::new() };
        this.vptr = Ptr::new(rt::table!(TEST_PLATFORM_VTABLE));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPlatformVtable {
    pub destroy: unsafe fn(*mut TestPlatform),
    pub delete: unsafe fn(*mut TestPlatform),
    pub get_page_allocator: unsafe fn(*mut TestPlatform) -> *mut PageAllocator,
    pub get_thread_isolated_allocator: unsafe fn(*mut TestPlatform) -> *mut ThreadIsolatedAllocator,
    pub get_zero_segment_size: unsafe fn(*mut TestPlatform) -> usize,
    pub on_critical_memory_pressure: unsafe fn(*mut TestPlatform),
    pub number_of_worker_threads: unsafe fn(*mut TestPlatform) -> i32,
    pub get_foreground_task_runner: unsafe fn(*mut TestPlatform, *mut Isolate, u8) -> shared_ptr<TaskRunner>,
    pub idle_tasks_enabled: unsafe fn(*mut TestPlatform, *mut Isolate) -> bool,
    pub create_boostable_priority_scope:
        unsafe fn(*mut TestPlatform) -> unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>,
    pub create_blocking_scope:
        unsafe fn(*mut TestPlatform, i32) -> unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>,
    pub monotonically_increasing_time: unsafe fn(*mut TestPlatform) -> f64,
    pub current_clock_time_milliseconds: unsafe fn(*mut TestPlatform) -> isize,
    pub current_clock_time_millis: unsafe fn(*mut TestPlatform) -> f64,
    pub current_clock_time_milliseconds_high_resolution: unsafe fn(*mut TestPlatform) -> f64,
    pub get_stack_trace_printer: unsafe fn(*mut TestPlatform) -> Option<unsafe fn()>,
    pub get_tracing_controller: unsafe fn(*mut TestPlatform) -> *mut TracingController,
    pub dump_without_crashing: unsafe fn(*mut TestPlatform),
    pub get_high_allocation_throughput_observer: unsafe fn(*mut TestPlatform) -> *mut HighAllocationThroughputObserver,
    pub create_job_impl: unsafe fn(
        *mut TestPlatform,
        u8,
        usize,
        *const SourceLocation,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub post_task_on_worker_thread_impl: unsafe fn(*mut TestPlatform, u8, usize, *const SourceLocation),
    pub post_delayed_task_on_worker_thread_impl: unsafe fn(*mut TestPlatform, u8, usize, f64, *const SourceLocation),
}

pub static TEST_PLATFORM_VTABLE: rt::Const<(rt::VTable<TestPlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestPlatformVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_page_allocator: |p0| unsafe {
            let p_ = (*p0).get_page_allocator();
            p_.raw()
        },
        get_thread_isolated_allocator: |p0| unsafe {
            let p_ = (*p0).get_thread_isolated_allocator();
            p_.raw()
        },
        get_zero_segment_size: |p0| unsafe { Ptr::new(p0 as *mut Platform).get_zero_segment_size() },
        on_critical_memory_pressure: |p0| unsafe { (*p0).on_critical_memory_pressure() },
        number_of_worker_threads: |p0| unsafe { (*p0).number_of_worker_threads() },
        get_foreground_task_runner: |p0, p1, p2| unsafe {
            (*p0).get_foreground_task_runner(Ptr::new(p1), TaskPriority::from_raw(p2))
        },
        idle_tasks_enabled: |p0, p1| unsafe { (*p0).idle_tasks_enabled(Ptr::new(p1)) },
        create_boostable_priority_scope: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).create_boostable_priority_scope()
        },
        create_blocking_scope: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Platform).create_blocking_scope(BlockingType::from_raw(p1))
        },
        monotonically_increasing_time: |p0| unsafe { (*p0).monotonically_increasing_time() },
        current_clock_time_milliseconds: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds()
        },
        current_clock_time_millis: |p0| unsafe { (*p0).current_clock_time_millis() },
        current_clock_time_milliseconds_high_resolution: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds_high_resolution()
        },
        get_stack_trace_printer: |p0| unsafe { Ptr::new(p0 as *mut Platform).get_stack_trace_printer() },
        get_tracing_controller: |p0| unsafe {
            let p_ = (*p0).get_tracing_controller();
            p_.raw()
        },
        dump_without_crashing: |p0| unsafe { Ptr::new(p0 as *mut Platform).dump_without_crashing() },
        get_high_allocation_throughput_observer: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Platform).get_high_allocation_throughput_observer();
            p_.raw()
        },
        create_job_impl: |p0, p1, p2, p3| unsafe {
            (*p0).create_job_impl(TaskPriority::from_raw(p1), rt::same_bytes(p2), Ptr::new(p3))
        },
        post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
            (*p0).post_task_on_worker_thread_impl(TaskPriority::from_raw(p1), rt::same_bytes(p2), Ptr::new(p3))
        },
        post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
            (*p0).post_delayed_task_on_worker_thread_impl(
                TaskPriority::from_raw(p1),
                rt::same_bytes(p2),
                p3,
                Ptr::new(p4),
            )
        },
    },
},));

pub const V8_WRAPPER_OBJECT_INDEX: i32 = 1;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ApiCheckerResult {
    NotCalled = 0,
    SlowCalled = 1 << 0,
    FastCalled = 1 << 1,
}

pub unsafe fn get_internal_field<T: Copy>(wrapper: Ptr<Object>, tag: u16) -> Ptr<T> {
    wrapper.get_aligned_pointer_from_internal_field(V8_WRAPPER_OBJECT_INDEX, tag).cast()
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InitializationState {
    Unset,
    Uninitialized,
    Initialized,
}

pub static INITIALIZATION_STATE: rt::Global<InitializationState> = rt::Global::new(InitializationState::Unset);

pub static G_CCTESTS: rt::Global<LazyInstanceImpl<CcTestMapType, DefaultConstructTrait<CcTestMapType>>> =
    rt::Global::zeroed();

pub static TESTS: rt::Global<Ptr<UnorderedMapCcTest>> = rt::Global::zeroed();

pub unsafe fn start_tests() {
    *TESTS.p().m() = rt::new_at(
        rt::operator_new(size_of::<UnorderedMapCcTest>()).cast::<UnorderedMapCcTest>(),
        UnorderedMapCcTest::new(),
    );
}

pub static INITIALIZE_CALLED: rt::Global<bool> = rt::Global::new(false);

pub static ISOLATE_USED: rt::Global<i32> = rt::Global::new(0);

pub static CC_TEST_ALLOCATOR: rt::Global<Ptr<ArrayBufferAllocator>> = rt::Global::new(Ptr::null());

pub static CC_TEST_ISOLATE: rt::Global<Ptr<Isolate>> = rt::Global::new(Ptr::null());

pub static DEFAULT_PLATFORM: rt::Global<Ptr<Platform>> = rt::Global::new(Ptr::null());

pub static SHOULD_CALL_DISPOSE: rt::Global<bool> = rt::Global::new(false);

impl CcTest {
    pub unsafe fn construct(
        &self,
        callback: Option<unsafe fn()>,
        file: Ptr<i8>,
        name: Ptr<i8>,
        enabled: bool,
        initialize: bool,
        custom_v8_flags: Ptr<i8>,
        test_platform_factory: Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>>,
    ) {
        self.m().callback = callback;
        self.m().initialize = initialize;
        self.m().custom_v8_flags = string::with_value(
            if !custom_v8_flags.is_null() { custom_v8_flags } else { Ptr::new(rt::EMPTY.as_ptr()) },
            rt::zeroed!(allocator<i8>),
        );
        self.m().test_platform_factory = test_platform_factory;
        // Find the base name of this test (const_cast required on Windows).
        let mut basename = strrchr(file, b'/' as i32);
        if basename.is_null() {
            basename = strrchr(file, 92);
        }
        if basename.is_null() {
            basename = str_dup(file);
        } else {
            basename = str_dup(basename.add(1));
        }
        // Drop the extension, if there is one.
        let extension = strrchr(basename, b'.' as i32);
        if !extension.is_null() {
            *extension.m() = 0;
        }
        // Install this test in the list of tests

        if enabled {
            let it: pair<MapIteratorCcTest, bool> = {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                G_CCTESTS
                    .p()
                    .pointer::<24>()
                    .emplace::<string, Ptr<Self>, Ptr<Self>, TreeNodeCcTest, allocator<TreeNodeCcTest>>(
                        {
                            *t.p().m() = string::with_value(basename, rt::zeroed!(allocator<i8>));
                            add_string(t_2.p(), t.live(), c"/".p());
                            add_string(t_3.p(), t_2.live(), name);
                            t_3.live()
                        },
                        Ptr::to(&mut { self.p() }),
                    )
            };
            check_with_msg!(it.second, c"Test with same name already exists");
        }
        delete_array(basename);
    }

    pub unsafe fn run(&self, snapshot_directory: Ptr<i8>) {
        check!(
            V8::initialize_icu_default_location(snapshot_directory, Ptr::null()),
            c"v8::V8::InitializeICUDefaultLocation(snapshot_directory)"
        );
        rt::scoped!(unique_ptr<Platform, default_delete<Platform>>, underlying_default_platform = new_default_platform(0, IdleTaskSupport::Disabled, InProcessStackDumping::Disabled, unique_ptr::new(), PriorityMode::DontApply));
        *DEFAULT_PLATFORM.p().m() = underlying_default_platform.get();
        rt::scoped!(unique_ptr<Platform, default_delete<Platform>>, platform = unique_ptr::<Platform, default_delete<Platform>>::new());
        if self.test_platform_factory.is_some() {
            platform.assign(Ptr::to(&mut rt::scoped(rt::known(self.test_platform_factory)()).0));
        } else {
            platform.assign_move::<(), (), ()>(underlying_default_platform.p());
        }
        *SHOULD_CALL_DISPOSE.p().m() = true;
        v8::V8::initialize_platform_for_testing(platform.get());
        initialize_process(platform.dyn_get_page_allocator(), 0);
        // Allow changing flags in cctests.
        if !self.custom_v8_flags.empty() {
            V8::set_flags_from_string_with_length(self.custom_v8_flags.c_str(), self.custom_v8_flags.length());
        }
        // TODO(12887): Fix tests to avoid changing flag values after initialization.
        V8_FLAGS.freeze_flags_after_init.set(false);
        V8::initialize();
        V8::initialize_external_startup_data(snapshot_directory);
        if hardware_sandboxing_disabled_or_supports_signal_delivery_in_sandbox() {
            let use_default_trap_handler = true;
            check!(
                V8::enable_web_assembly_trap_handler(use_default_trap_handler),
                c"v8::V8::EnableWebAssemblyTrapHandler(kUseDefaultTrapHandler)"
            );
        }
        Self::set_array_buffer_allocator(ArrayBufferAllocator::new_default_allocator());
        register_extension(unique_ptr::<Extension, default_delete<Extension>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_print_extension()).0,
        )));
        register_extension(unique_ptr::<Extension, default_delete<Extension>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_profiler_extension()).0,
        )));
        if !self.initialize {
            let _cmp = !matches!(*INITIALIZATION_STATE.p(), InitializationState::Initialized);
            rt::check!(_cmp, v8_fatal, c"initialization_state_ != kInitialized");
            *INITIALIZATION_STATE.p().m() = InitializationState::Uninitialized;
            check_null!(*CC_TEST_ISOLATE.p(), c"(isolate_) == nullptr");
        } else {
            let _cmp = !matches!(*INITIALIZATION_STATE.p(), InitializationState::Uninitialized);
            rt::check!(_cmp, v8_fatal, c"initialization_state_ != kUninitialized");
            *INITIALIZATION_STATE.p().m() = InitializationState::Initialized;
            check_null!(*CC_TEST_ISOLATE.p(), c"(isolate_) == nullptr");
            rt::object!(create_params = CreateParams::construct());
            create_params.m().array_buffer_allocator = *CC_TEST_ALLOCATOR.p();
            *CC_TEST_ISOLATE.p().m() = Isolate::make(create_params);
            (*CC_TEST_ISOLATE.p()).enter();
        }
        rt::known(self.callback)();
        if self.initialize {
            if Self::i_isolate().was_locker_ever_used() {
                rt::object!(locker = Locker::construct(*CC_TEST_ISOLATE.p()));
                empty_message_queues(*CC_TEST_ISOLATE.p());
            } else {
                empty_message_queues(*CC_TEST_ISOLATE.p());
            }
            (*CC_TEST_ISOLATE.p()).exit();
            (*CC_TEST_ISOLATE.p()).dispose();
            *CC_TEST_ISOLATE.p().m() = Ptr::null();
        } else {
            check_null!(*CC_TEST_ISOLATE.p(), c"(isolate_) == nullptr");
        }
        if *SHOULD_CALL_DISPOSE.p() {
            V8::dispose();
        }
        shutdown_process();
        if *SHOULD_CALL_DISPOSE.p() {
            V8::dispose_platform();
        }
    }

    pub unsafe fn heap() -> Ptr<Heap> { Self::i_isolate().heap_mut() }

    pub unsafe fn read_only_heap() -> Ptr<ReadOnlyHeap> { Self::i_isolate().read_only_heap() }

    pub unsafe fn disable_dispose_in_test() { *SHOULD_CALL_DISPOSE.p().m() = false; }

    pub unsafe fn add_global_function(
        env: Local<Context>,
        name: Ptr<i8>,
        callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    ) {
        let func_template = FunctionTemplate::make(
            *CC_TEST_ISOLATE.p(),
            callback,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        let func = Ptr::to(&mut func_template.get_function(env)).to_local_checked();
        func.set_name(v8_str(name));
        Ptr::to(&mut env.global().set(env, Local::from_local(v8_str(name)), Local::from_local_function(func)))
            .from_just_move();
    }

    pub unsafe fn make_string(str_: Ptr<i8>) -> Handle_2<crate::src::objects::string::String> {
        let isolate = Self::i_isolate();
        let factory = isolate.factory();
        factory.internalize_utf8_string(string_view::from_value(str_))
    }

    pub unsafe fn make_name(str_: Ptr<i8>, suffix: i32) -> Handle_2<crate::src::objects::string::String> {
        rt::local!(buffer, array<i8, 128>);
        snprintf(span::from_array_mut(buffer), c"%s%d".p(), rt::va!(str_, suffix));
        Self::make_string(buffer.data_mut())
    }

    pub unsafe fn random_number_generator() -> Ptr<RandomNumberGenerator> {
        Self::init_isolate_once().random_number_generator()
    }

    pub unsafe fn global() -> Local<Object> { Self::isolate().get_current_context().global() }

    /// TODO(dcarney): Remove.
    /// This must be called first in a test.
    pub unsafe fn initialize_vm() {
        check!(relaxed_load_i32(ISOLATE_USED.p().raw()) == 0, c"!v8::base::Relaxed_Load(&isolate_used_)");
        check!(!*INITIALIZE_CALLED.p(), c"!initialize_called_");
        *INITIALIZE_CALLED.p().m() = true;
        let _handle_scope = rt::scoped(HandleScope::new(Self::isolate()));
        Context::make(
            Self::isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        )
        .enter();
    }

    pub unsafe fn new_context_cc_test_extension_flags(
        extension_flags: CcTestExtensionFlags,
        isolate: Ptr<Isolate>,
    ) -> Local<Context> {
        let mut extension_names = rt::room!([Ptr<i8>; CcTestExtensionId::MaxExtensions as usize]);
        let mut extension_count: i32 = 0;
        for i in 0..CcTestExtensionId::MaxExtensions as i32 {
            if !extension_flags.contains(CcTestExtensionId::from_raw(i as u32)) {
                continue;
            }
            *extension_names.p().cast::<Ptr<i8>>().offset(extension_count as isize).m() =
                *EXTENSION_NAME.p().cast::<Ptr<i8>>().offset(i as isize);
            extension_count = extension_count.wrapping_add(1);
        }
        let mut config = ExtensionConfiguration::with_name_count(extension_count, extension_names.p().cast());
        let context = Context::make(
            isolate,
            config.p(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        check!(!context.base.is_empty(), c"!context.IsEmpty()");
        context
    }
}

impl LocalContext {
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(LOCAL_CONTEXT_VTABLE));
        {
            let _scope = rt::scoped(HandleScope::new(self.isolate));
            Local::make_persistent_base(self.isolate, self.context.base.p()).exit();
            self.context.reset();
        }
        self.context.destroy();
    }

    pub unsafe fn initialize(
        &self,
        extensions: Ptr<ExtensionConfiguration>,
        global_template: Local<ObjectTemplate>,
        global_object: Local<Value>,
    ) {
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let context = Context::make(
            self.isolate,
            extensions,
            MaybeLocal::from_local(global_template),
            MaybeLocal::from_local(global_object),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        self.context.reset_with_isolate(self.isolate, context.p());
        context.enter();
    }
}

/// This indirection is needed because HandleScopes cannot be heap-allocated, and
/// we don't want any unnecessary #includes in cctest.h.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializedHandleScopeImpl {
    pub handle_scope: handles::HandleScope,
}

impl InitializedHandleScopeImpl {
    #[inline]
    pub unsafe fn destroy(&self) { self.handle_scope.destroy(); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<isolate::Isolate>) -> Self {
        Self { handle_scope: handles::HandleScope::new(isolate) }
    }
}

impl InitializedHandleScope {
    pub unsafe fn construct(&self, isolate: Ptr<isolate::Isolate>) {
        self.m().main_isolate = if !isolate.is_null() { isolate } else { CcTest::init_isolate_once() };
        self.m().initialized_handle_scope_impl =
            unique_ptr::<InitializedHandleScopeImpl, default_delete<InitializedHandleScopeImpl>>::with_ptr(rt::new_at(
                rt::operator_new(size_of::<InitializedHandleScopeImpl>()).cast::<InitializedHandleScopeImpl>(),
                InitializedHandleScopeImpl::new(self.main_isolate),
            ));
    }

    pub unsafe fn destroy(&self) { self.initialized_handle_scope_impl.destroy::<(), (), (), ()>(); }
}

impl HandleAndZoneScope {
    pub unsafe fn construct(&self) {
        InitializedHandleScope::construct(self, Ptr::null());
        self.allocator.construct();
        let p = rt::operator_new(size_of::<Zone>()).cast::<Zone>();
        p.construct(self.allocator.p(), c"HandleAndZoneScope".p());
        self.m().main_zone = unique_ptr::<Zone, default_delete<Zone>>::with_ptr(p);
    }

    pub unsafe fn destroy(&self) {
        self.main_zone.destroy::<(), (), (), ()>();
        self.allocator.destroy();
        InitializedHandleScope::destroy(self);
    }
}

/// Takes a JSFunction and runs it through the test version of the optimizing
/// pipeline, allocating the temporary compilation artifacts in a given Zone.
/// For possible {flags} values, look at OptimizedCompilationInfo::Flag.
pub unsafe fn optimize(
    function: Handle_2<JSFunction>,
    zone: Ptr<Zone>,
    isolate: Ptr<isolate::Isolate>,
    flags: u32,
) -> Handle_2<JSFunction> {
    let shared = Handle_2::with_object(function.shared(), isolate);
    let mut is_compiled_scope = shared.is_compiled_scope_isolate(isolate);
    check!(is_compiled_scope.is_compiled() || Compiler::compile(isolate, DirectHandle::from_handle(function), ClearExceptionFlag::CLEAR_EXCEPTION, is_compiled_scope.p()), c"is_compiled_scope.is_compiled() || i::Compiler::Compile(isolate, function, i::Compiler::CLEAR_EXCEPTION, &is_compiled_scope)");
    check_not_null!(zone, c"(zone) != nullptr");
    rt::object!(
        info = OptimizedCompilationInfo::construct_with_zone(zone, isolate, shared, function, CodeKind::TURBOFAN_JS)
    );
    if (flags & !OptimizedCompilationInfo::INLINING) != 0 {
        unimplemented!();
    }
    if (flags & OptimizedCompilationInfo::INLINING) != 0 {
        info.set_inlining();
    }
    check!(info.shared_info().has_bytecode_array(), c"info.shared_info()->HasBytecodeArray()");
    JSFunction::ensure_feedback_vector(isolate, DirectHandle::from_handle(function), is_compiled_scope.p());
    let code =
        <DirectHandle<Code>>::from_handle(Pipeline::generate_code_for_testing(info, isolate).to_handle_checked());
    function.update_optimized_code(isolate, code.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    function
}

pub unsafe fn print_test_list() {
    let mut test_num: i32 = 0;
    let range = G_CCTESTS.p().get();
    let begin = range.begin();
    let end = range.end();
    while ne_tree_const_iterator(begin, end) {
        let entry = begin.deref();
        rt::printf(c"**>Test: %s\n".p(), rt::va!(entry.first.c_str()));
        test_num = test_num.wrapping_add(1);
        begin.inc();
    }
    rt::printf(c"\nTotal number of tests: %d\n".p(), rt::va!(test_num));
}

pub unsafe fn main_(mut argc: i32, argv: Ptr<Ptr<i8>>) -> i32 {
    let mut usage = rt::room!(string);
    {
        rt::scoped!(string, t = string::with_value(*argv.add(0), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_6 = add_str(c"Usage: ".p(), t.p()));
        rt::object!(string, t_5 = add_string(t_6, c" [--list]".p()));
        rt::object!(string, t_4 = add_string(t_5, c" [[V8_FLAGS] CCTEST]\n\n".p()));
        rt::object!(string, t_3 = add_string(t_4, c"Options:\n".p()));
        rt::object!(string, t_2 = add_string(t_3, c"  --list:   list all cctests\n".p()));
        rt::object!(string, t_7 = add_string(t_2, c"  CCTEST:   cctest identfier returned by --list\n".p()));
        add_string(usage.p(), t_7, c"  V8_FLAGS: see V8 options below\n\n\n".p());
    }
    let _usage = rt::guard(usage.p());
    FlagList::set_flags_from_command_line(argc.p(), argv, true, HelpOptions::new(ExitBehavior::Exit, usage.c_str()));
    let mut test_arg: Ptr<i8> = Ptr::null();
    let mut i: i32 = 1;
    while i < argc {
        'next: {
            let arg = *argv.offset(i as isize);
            if strcmp(arg.raw(), c"--list".as_ptr()) == 0 {
                print_test_list();
                return 0;
            }
            if *arg as u8 == b'-' {
                // Ignore flags that weren't removed by set_flags_from_command_line
                break 'next;
            }
            if !test_arg.is_null() {
                rt::fprintf(
                    *stderr.p(),
                    c"Running multiple tests in sequence is not allowed. Use tools/run-tests.py instead.\n".p(),
                    rt::va!(),
                );
                return 1;
            }
            test_arg = arg;
        }
        i += 1;
    }
    if test_arg.is_null() {
        rt::printf(c"Ran 0 tests.\n".p(), rt::va!());
        return 0;
    }
    let it = G_CCTESTS.p().get().find_less(test_arg.p());
    if eq_tree_const_iterator(it, G_CCTESTS.p().get().end()) {
        rt::fprintf(*stderr.p(), c"ERROR: Did not find test %s.\n".p(), rt::va!(test_arg));
        return 1;
    }
    let test = it.arrow().second;
    test.run(*argv.add(0));
    0
}

pub static REGISTER_THREADED_TEST_TESTS: rt::Global<
    vector<Ptr<RegisterThreadedTest>, allocator<Ptr<RegisterThreadedTest>>>,
> = rt::Global::zeroed();

pub unsafe fn start_register_threaded_test_tests() {
    rt::at_exit!(REGISTER_THREADED_TEST_TESTS.p());
}

pub unsafe fn is_valid_unwrap_object(object: Ptr<Object>) -> bool {
    let addr = ValueHelper::value_as_address(object);
    let instance_type = Internals::get_instance_type(addr);
    is_in_range(
        instance_type,
        crate::instance_types::api::kFirstJSApiObjectType,
        crate::instance_types::api::kLastJSApiObjectType,
    ) || instance_type == crate::instance_types::api::kJSObjectType
        || instance_type == crate::instance_types::api::kJSSpecialApiObjectType
}

impl TestPlatform {
    /// v8::Platform implementation.
    pub unsafe fn get_page_allocator(&self) -> Ptr<PageAllocator> {
        CcTest::default_platform().dyn_get_page_allocator()
    }

    pub unsafe fn on_critical_memory_pressure(&self) { CcTest::default_platform().dyn_on_critical_memory_pressure(); }

    pub unsafe fn number_of_worker_threads(&self) -> i32 { CcTest::default_platform().number_of_worker_threads() }

    pub unsafe fn get_foreground_task_runner(
        &self,
        isolate: Ptr<Isolate>,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        CcTest::default_platform().get_foreground_task_runner_with_priority(isolate, priority)
    }

    pub unsafe fn post_task_on_worker_thread_impl(
        &self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        CcTest::default_platform().post_task_on_worker_thread(
            priority,
            unique_ptr::new_move(task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_134_VALUE.p() }),
        );
    }

    pub unsafe fn post_delayed_task_on_worker_thread_impl(
        &self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        CcTest::default_platform().post_delayed_task_on_worker_thread(
            priority,
            unique_ptr::new_move(task.p()),
            delay_in_seconds,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_69_VALUE.p() }),
        );
    }

    pub unsafe fn create_job_impl(
        &self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
        location: Ptr<SourceLocation>,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(job_task.p());
        CcTest::default_platform().create_job(priority, unique_ptr::new_move(job_task.p()), *location)
    }

    pub unsafe fn monotonically_increasing_time(&self) -> f64 {
        CcTest::default_platform().monotonically_increasing_time()
    }

    pub unsafe fn current_clock_time_millis(&self) -> f64 { CcTest::default_platform().current_clock_time_millis() }

    pub unsafe fn idle_tasks_enabled(&self, isolate: Ptr<Isolate>) -> bool {
        CcTest::default_platform().dyn_idle_tasks_enabled(isolate)
    }

    pub unsafe fn get_tracing_controller(&self) -> Ptr<TracingController> {
        CcTest::default_platform().get_tracing_controller()
    }

    pub unsafe fn get_thread_isolated_allocator(&self) -> Ptr<ThreadIsolatedAllocator> {
        CcTest::default_platform().dyn_get_thread_isolated_allocator()
    }
}
