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

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::imports::{stderr, strcmp};
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, MessageLoopBehavior, PriorityMode};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_initialization::V8;
use crate::include::v8_internal::{Internals, ValueHelper};
use crate::include::v8_isolate::{CreateParams, Isolate};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_locker::Locker;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_persistent_handle::{Persistent, PersistentBase};
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, PageAllocator, Platform, PlatformVtable, TaskPriority, TaskRunner,
    ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_primitive::{BigInt, Integer, NewStringType, Number, String, Symbol, Utf8Value};
use crate::include::v8_script::{
    CachedData, ConsumeCodeCacheTask, NoCacheReason, Script, ScriptCompiler, ScriptCompilerCompileOptions,
    ScriptCompilerSource, ScriptStreamingTask,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{MapCcTest, __map_const_iterator, eq_tree_const_iterator, ne_tree_const_iterator};
use crate::lib::memory::{
    UniquePtrExtension, UniquePtrInitializedHandleScopeImpl, UniquePtrJobHandle, UniquePtrJobTask, UniquePtrPlatform,
    UniquePtrPrintExtension_2, UniquePtrProfilerExtension, UniquePtrScopedBlockingCall,
    UniquePtrScopedBoostablePriority, UniquePtrStringValueTypeTreeNodeCcTest, UniquePtrTask, UniquePtrTestPlatform,
    UniquePtrTracingController, UniquePtrZone, allocator, default_delete, make_unique_2, shared_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, CharTraitsU16, add_move_str, add_str_move, basic_string, strrchr};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeConstIteratorStringValueTypeCcTest, __tree_node};
use crate::lib::utility::{PairStringBasicStringConstCcTest, PairStringValueTypeTreeIteratorMapIteratorCcTest};
use crate::lib::vector::VectorRegisterThreadedTest;
use crate::opaque::ValueTypeCcTest;
use crate::src::api::api::register_extension;
use crate::src::base::atomicops::{relaxed_load_i32, relaxed_store_i32};
use crate::src::base::bounds::is_in_range;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::lazy_instance::LazyInstanceImplString;
use crate::src::base::logging::{
    check, check_eq, check_eq_4, check_not_null, check_null, check_with_msg, unimplemented, v8_fatal,
};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::strings::sn_print_f;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::compiler::{ClearExceptionFlag, Compiler};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::Call_2;
use crate::src::copies::base::logging::cmp_le_impl_f64;
use crate::src::debug::debug_interface::{DEBUG_DELEGATE_VTABLE, DebugDelegate, set_debug_delegate};
use crate::src::execution::isolate;
use crate::src::flags::flags::{ExitBehavior, FlagList, FlagValue, HelpOptions, V8_FLAGS};
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::cppgc_internal::platform::{initialize_process, shutdown_process};
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::init::v8;
use crate::src::libplatform::default_platform::{new_default_platform, pump_message_loop};
use crate::src::objects::string;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::sandbox::hardware_support::hardware_sandboxing_disabled_or_supports_signal_delivery_in_sandbox;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::utils::allocation::{delete_array, new_array, str_dup};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::cctest::copies::lib::source_location::{SOURCE_LOCATION_IMPL_16_VALUE, SOURCE_LOCATION_IMPL_26_VALUE};
use crate::test_::cctest::copies::lib::unordered_map::UnorderedMapCcTest;
use crate::test_::cctest::copies::src::base::logging::cmp_ne_impl;
use crate::test_::cctest::print_extension::PrintExtension;
use crate::test_::cctest::profiler_extension::ProfilerExtension;
use crate::test_::shared::copies::src::base::logging::cmp_ge_impl;

impl CcTestExtensionId {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn cc_test_extension_id(number: u32) -> Self {
        if !matches!(number, 0..=3) {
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

pub static EXTENSION_NAME: rt::Const<[*const i8; 3]> =
    rt::Const::new([c"v8/gc".as_ptr(), c"v8/print".as_ptr(), c"v8/profiler".as_ptr()]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CcTest {
    pub callback: Option<unsafe fn()>,
    pub initialize: bool,
    pub custom_v8_flags: basic_string<i8>,
    pub test_platform_factory: Option<unsafe fn() -> UniquePtrTestPlatform>,
}

impl CcTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).custom_v8_flags); }

    #[inline]
    pub unsafe fn isolate() -> *mut Isolate {
        check_not_null!(*CC_TEST_ISOLATE.p(), c"(isolate_) != nullptr");
        relaxed_store_i32(ISOLATE_USED.p(), 1);
        *CC_TEST_ISOLATE.p()
    }

    #[inline]
    pub unsafe fn init_isolate_once() -> *mut isolate::Isolate {
        if !*INITIALIZE_CALLED.p() {
            Self::initialize_vm();
        }
        Self::i_isolate()
    }

    #[inline]
    pub unsafe fn i_isolate() -> *mut isolate::Isolate { Self::isolate() as *mut isolate::Isolate }

    #[inline]
    pub unsafe fn default_platform() -> *mut Platform { *DEFAULT_PLATFORM.p() }

    #[inline]
    pub unsafe fn array_buffer_allocator() -> *mut ArrayBufferAllocator { *CC_TEST_ALLOCATOR.p() }

    #[inline]
    pub unsafe fn set_array_buffer_allocator(allocator: *mut ArrayBufferAllocator) {
        *CC_TEST_ALLOCATOR.p() = allocator;
    }

    /// Helper function to configure a context.
    /// Must be in a HandleScope.
    #[inline]
    pub unsafe fn new_context(isolate: *mut Isolate) -> Local<Context> {
        Self::new_context_cc_test_extension_id(initializer_list::<CcTestExtensionId>::new(), isolate)
    }

    #[inline]
    pub unsafe fn new_context_cc_test_extension_id(
        extensions: initializer_list<CcTestExtensionId>,
        isolate: *mut Isolate,
    ) -> Local<Context> {
        Self::new_context_cc_test_extension_flags(
            <EnumSet<CcTestExtensionId>>::from_initializer_list(extensions),
            isolate,
        )
    }
}

impl rt::Destroy for CcTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut CcTest) { CcTest::destroy(this) }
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
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const API_TEST_FUZZER_VTABLE.0.0.slots as *const rt::Table;
        Semaphore::destroy(&raw mut (*this).gate);
        SandboxableThread::destroy(this as *mut SandboxableThread);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, num: i32) {
        SandboxableThread::construct(
            this as *mut SandboxableThread,
            &ThreadOptions::with_name(c"ApiTestFuzzer".as_ptr(), 0),
        );
        (*this).base.base.vptr = &raw const API_TEST_FUZZER_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_number = num;
        Semaphore::construct(&raw mut (*this).gate, 0);
        (*this).active = true;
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
    type_info: std::ptr::null(),
    slots: ApiTestFuzzerVtable {
        destroy: ApiTestFuzzer::destroy,
        delete: |p0| unsafe {
            ApiTestFuzzer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ApiTestFuzzer::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterThreadedTest {
    pub callback: Option<unsafe fn()>,
    pub name: *const i8,
}

impl RegisterThreadedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self, callback: Option<unsafe fn()>, name: *const i8) {
        (*this).callback = callback;
        (*this).name = name;
        VectorRegisterThreadedTest::push_back_move_move(REGISTER_THREADED_TEST_TESTS.p(), this);
    }

    #[inline]
    pub unsafe fn count() -> i32 { VectorRegisterThreadedTest::size(REGISTER_THREADED_TEST_TESTS.p()) as i32 }

    #[inline]
    pub unsafe fn nth(i: i32) -> *const Self {
        // Added tests used to be prepended to a linked list and therefore the last
        // one to be added was at index 0. This ensures that we keep this behavior.
        *VectorRegisterThreadedTest::index(
            REGISTER_THREADED_TEST_TESTS.p(),
            Self::count().wrapping_sub(i).wrapping_sub(1) as usize,
        )
    }

    #[inline]
    pub unsafe fn callback(self) -> Option<unsafe fn()> { self.callback }

    #[inline]
    pub unsafe fn name(self) -> *const i8 { self.name }
}

/// A LocalContext holds a reference to a v8::Context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalContext {
    pub vptr: *const rt::Table,
    pub context: Persistent<Context>,
    pub isolate: *mut Isolate,
}

impl LocalContext {
    #[inline]
    pub unsafe fn construct_with_isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        extensions: *mut ExtensionConfiguration,
        global_template: Local<ObjectTemplate>,
        global_object: Local<Value>,
    ) {
        (*this).vptr = &raw const LOCAL_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
        (*this).context = Persistent::<Context>::new();
        (*this).isolate = isolate;
        Self::initialize(this, extensions, global_template, global_object);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        extensions: *mut ExtensionConfiguration,
        global_template: Local<ObjectTemplate>,
        global_object: Local<Value>,
    ) {
        Self::construct_with_isolate(this, CcTest::isolate(), extensions, global_template, global_object);
    }

    #[inline]
    pub unsafe fn arrow(this: *mut Self) -> *mut Context {
        ValueHelper::handle_as_value_persistent(&raw const (*this).context)
    }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *mut Context { Self::arrow(this) }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut isolate::Isolate { (*this).isolate as *mut isolate::Isolate }

    #[inline]
    pub unsafe fn local(this: *const Self) -> Local<Context> {
        Local::<Context>::make_persistent_base((*this).isolate, &raw const (*this).context.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalContextVtable {
    pub destroy: unsafe fn(*mut LocalContext),
    pub delete: unsafe fn(*mut LocalContext),
}

impl rt::Destroy for LocalContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalContext) { LocalContext::destroy(this) }
}

pub static LOCAL_CONTEXT_VTABLE: rt::Const<(rt::VTable<LocalContextVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocalContextVtable {
        destroy: LocalContext::destroy,
        delete: |p0| unsafe {
            LocalContext::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[inline]
pub unsafe fn ascii_to_two_byte_string(source: *const i8) -> *mut u16 {
    let array_length: usize = rt::strlen(source).wrapping_add(1);
    let converted = new_array::<u16>(array_length);
    for i in 0..array_length {
        *converted.add(i) = *source.add(i) as u16;
    }
    converted
}

#[inline]
pub unsafe fn ascii_to_two_byte_string_u16(source: *const u16, length_out: *mut usize) -> *mut u16 {
    let array_length = CharTraitsU16::length(source).wrapping_add(1);
    let converted = new_array::<u16>(array_length);
    for i in 0..array_length {
        *converted.add(i) = *source.add(i);
    }
    if !length_out.is_null() {
        *length_out = array_length.wrapping_sub(1);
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
pub unsafe fn v8_str(x: *const i8) -> Local<String> {
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
        Isolate::get_current(),
        x,
        NewStringType::Normal,
        -1,
    ))
}

#[inline]
pub unsafe fn v8_str_isolate(isolate: *mut Isolate, x: *const i8) -> Local<String> {
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, x, NewStringType::Normal, -1))
}

#[inline]
pub unsafe fn v8_symbol(name: *const i8) -> Local<Symbol> { Symbol::make(Isolate::get_current(), v8_str(name)) }

#[inline]
pub unsafe fn v8_compile(x: Local<String>) -> Local<Script> {
    let mut result = Local::<Script>::new();
    check!(
        MaybeLocal::<Script>::to_local(
            &Script::compile(
                Isolate::get_current_context(Isolate::get_current()),
                x,
                std::ptr::null_mut::<ScriptOrigin>()
            ),
            &raw mut result
        ),
        c"v8::Script::Compile(v8::Isolate::GetCurrent()->GetCurrentContext(), x) .ToLocal(&result)"
    );
    result
}

#[inline]
pub unsafe fn v8_compile_str(x: *const i8) -> Local<Script> { v8_compile(v8_str(x)) }

#[inline]
pub unsafe fn v8_try_compile(x: Local<String>) -> MaybeLocal<Script> {
    Script::compile(Isolate::get_current_context(Isolate::get_current()), x, std::ptr::null_mut::<ScriptOrigin>())
}

#[inline]
pub unsafe fn v8_try_compile_str(x: *const i8) -> MaybeLocal<Script> { v8_try_compile(v8_str(x)) }

#[inline]
pub unsafe fn compile_with_origin(
    source: Local<String>,
    origin_url: Local<String>,
    is_shared_cross_origin: bool,
) -> Local<Script> {
    let isolate = Isolate::get_current();
    rt::local!(
        origin = ScriptOrigin::construct(
            Local::<Value>::from_local(origin_url),
            0,
            0,
            is_shared_cross_origin,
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
        script_source = ScriptCompilerSource::with_origin(
            source,
            origin,
            std::ptr::null_mut::<CachedData>(),
            std::ptr::null_mut::<ConsumeCodeCacheTask>()
        )
    );
    MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
        Isolate::get_current_context(isolate),
        &raw mut script_source,
        ScriptCompiler::NO_COMPILE_OPTIONS,
        NoCacheReason::NoCacheNoReason,
    ))
}

#[inline]
pub unsafe fn compile_with_origin_str(
    source: Local<String>,
    origin_url: *const i8,
    is_shared_cross_origin: bool,
) -> Local<Script> {
    compile_with_origin(source, v8_str(origin_url), is_shared_cross_origin)
}

#[inline]
pub unsafe fn compile_with_origin_str_str(
    source: *const i8,
    origin_url: *const i8,
    is_shared_cross_origin: bool,
) -> Local<Script> {
    compile_with_origin(v8_str(source), v8_str(origin_url), is_shared_cross_origin)
}

/// Helper functions that compile and run the source.
#[inline]
pub unsafe fn compile_run_context(context: Local<Context>, source: *const i8) -> MaybeLocal<Value> {
    Script::run(
        Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            context,
            v8_str(source),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        context,
    )
}

#[inline]
pub unsafe fn compile_run_checked(isolate: *mut Isolate, source: *const i8) -> Local<Value> {
    let source_string =
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, source, NewStringType::Normal, -1));
    let context = Isolate::get_current_context(isolate);
    let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
        context,
        source_string,
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script), context))
}

#[inline]
pub unsafe fn compile_run(source: Local<String>) -> Local<Value> {
    let mut result = Local::<Value>::new();
    if MaybeLocal::<Value>::to_local(
        &Script::run(Local::<Script>::arrow(&v8_compile(source)), Isolate::get_current_context(Isolate::get_current())),
        &raw mut result,
    ) {
        return result;
    }
    Local::new()
}

/// Helper functions that compile and run the source.
#[inline]
pub unsafe fn compile_run_str(source: *const i8) -> Local<Value> { compile_run(v8_str(source)) }

#[inline]
pub unsafe fn v8_run_int32value(script: Local<Script>) -> i32 {
    let isolate = Isolate::get_current();
    let context = Isolate::get_current_context(isolate);
    Maybe::<i32>::from_just_mut(&mut Value::int32_value(
        Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&raw const script),
            context,
        ))),
        context,
    ))
}

#[inline]
pub unsafe fn v8_run_int32(source: *const i8) -> i32 {
    let isolate = Isolate::get_current();
    let context = Isolate::get_current_context(isolate);
    Maybe::<i32>::from_just_mut(&mut Value::int32_value(
        Local::<Value>::arrow(&compile_run_checked(isolate, source)),
        context,
    ))
}

#[inline]
pub unsafe fn v8_run_bool(source: *const i8) -> bool {
    let isolate = Isolate::get_current();
    Value::boolean_value(Local::<Value>::arrow(&compile_run_checked(isolate, source)), isolate)
}

#[inline]
pub unsafe fn compile_run_context_script_compiler_source(
    context: Local<Context>,
    script_source: *mut ScriptCompilerSource,
    options: ScriptCompilerCompileOptions,
) -> Local<Value> {
    let mut result = Local::<Value>::new();
    if MaybeLocal::<Value>::to_local(
        &Script::run(
            Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                context,
                script_source,
                options,
                NoCacheReason::NoCacheNoReason,
            ))),
            context,
        ),
        &raw mut result,
    ) {
        return result;
    }
    Local::new()
}

/// Helper functions that compile and run the source with given origin.
#[inline]
pub unsafe fn compile_run_with_origin_str_with_line_number(
    source: *const i8,
    origin_url: *const i8,
    line_number: i32,
    column_number: i32,
) -> Local<Value> {
    let isolate = Isolate::get_current();
    let context = Isolate::get_current_context(isolate);
    rt::local!(
        origin = ScriptOrigin::construct(
            Local::<Value>::from_local(v8_str(origin_url)),
            line_number,
            column_number,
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
        script_source = ScriptCompilerSource::with_origin(
            v8_str(source),
            origin,
            std::ptr::null_mut::<CachedData>(),
            std::ptr::null_mut::<ConsumeCodeCacheTask>()
        )
    );
    compile_run_context_script_compiler_source(context, &raw mut script_source, 0)
}

#[inline]
pub unsafe fn compile_run_with_origin(source: Local<String>, origin_url: *const i8) -> Local<Value> {
    let isolate = Isolate::get_current();
    let context = Isolate::get_current_context(isolate);
    rt::scoped!(
        ScriptCompilerSource,
        script_source = {
            let mut t = rt::room!(ScriptOrigin);
            ScriptOrigin::construct(
                &raw mut t,
                Local::<Value>::from_local(v8_str(origin_url)),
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
            ScriptCompilerSource::with_origin(
                source,
                &raw mut t,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>(),
            )
        }
    );
    compile_run_context_script_compiler_source(context, &raw mut script_source, 0)
}

#[inline]
pub unsafe fn compile_run_with_origin_str(source: *const i8, origin_url: *const i8) -> Local<Value> {
    compile_run_with_origin(v8_str(source), origin_url)
}

/// Run a ScriptStreamingTask in a separate thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamerThread {
    pub base: Thread,
    pub task: *mut ScriptStreamingTask,
}

impl StreamerThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn start_thread_for_task_and_join(task: *mut ScriptStreamingTask, i_isolate: *mut isolate::Isolate) {
        rt::object!(thread = Self::construct(task));
        check!(Thread::start(thread as *mut Thread), c"thread.Start()");
        LocalHeap::execute_while_parked::<StartThreadForTaskAndJoinClosure>(
            isolate::Isolate::main_thread_local_heap(i_isolate),
            StartThreadForTaskAndJoinClosure { thread },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartThreadForTaskAndJoinClosure {
    pub thread: *mut StreamerThread,
}

impl StartThreadForTaskAndJoinClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { Thread::join((*this).thread as *mut Thread); }
}

impl StreamerThread {
    #[inline]
    pub unsafe fn construct(this: *mut Self, task: *mut ScriptStreamingTask) {
        Thread::construct(this as *mut Thread, &ThreadOptions::new());
        (*this).base.vptr = &raw const STREAMER_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).task = task;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) { ScriptStreamingTask::run((*this).task); }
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
    unsafe fn destroy(this: *mut StreamerThread) { StreamerThread::destroy(this) }
}

pub static STREAMER_THREAD_VTABLE: rt::Const<(rt::VTable<StreamerThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamerThreadVtable {
        destroy: StreamerThread::destroy,
        delete: |p0| unsafe {
            StreamerThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: StreamerThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

impl Call_2 for StartThreadForTaskAndJoinClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { StartThreadForTaskAndJoinClosure::call(this) }
}

#[inline]
pub unsafe fn expect_string(code: *const i8, expected: *const i8) {
    let result = compile_run_str(code);
    check!(Value::is_string(Local::<Value>::arrow(&raw const result)), c"result->IsString()");
    rt::object!(utf8 = Utf8Value::construct(Isolate::get_current(), result));
    check_eq!(0, strcmp(expected, Utf8Value::deref(utf8)), c"0 == strcmp(expected, *utf8)");
}

#[inline]
pub unsafe fn expect_int32(code: *const i8, expected: i32) {
    let result = compile_run_str(code);
    check!(Value::is_int32(Local::<Value>::arrow(&raw const result)), c"result->IsInt32()");
    check_eq!(
        expected,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            Isolate::get_current_context(Isolate::get_current())
        )),
        c"expected == result->Int32Value(v8::Isolate::GetCurrent()->GetCurrentContext()) .FromJust()"
    );
}

#[inline]
pub unsafe fn expect_boolean(code: *const i8, expected: bool) {
    let result = compile_run_str(code);
    check!(Value::is_boolean(Local::<Value>::arrow(&raw const result)), c"result->IsBoolean()");
    check_eq_4!(
        expected,
        Value::boolean_value(Local::<Value>::arrow(&raw const result), Isolate::get_current()),
        c"expected == result->BooleanValue(v8::Isolate::GetCurrent())"
    );
}

#[inline]
pub unsafe fn expect_true(code: *const i8) { expect_boolean(code, true); }

#[inline]
pub unsafe fn expect_false(code: *const i8) { expect_boolean(code, false); }

#[inline]
pub unsafe fn expect_object(code: *const i8, expected: Local<Value>) {
    let result = compile_run_str(code);
    check!(Value::same_value(Local::<Value>::arrow(&raw const result), expected), c"result->SameValue(expected)");
}

#[inline]
pub unsafe fn expect_undefined(code: *const i8) {
    let result = compile_run_str(code);
    check!(Value::is_undefined(Local::<Value>::arrow(&raw const result)), c"result->IsUndefined()");
}

#[inline]
pub unsafe fn check_double_equals(expected: f64, actual: f64) {
    let epsilon: f64 = 1e-10;
    let _cmp = cmp_le_impl_f64(expected, actual + epsilon);
    rt::check!(_cmp, v8_fatal, c"expected <= actual + kEpsilon");
    let _cmp = cmp_ge_impl(expected, actual - epsilon);
    rt::check!(_cmp, v8_fatal, c"expected >= actual - kEpsilon");
}

pub static DUMMY_DELEGATE: rt::Global<DebugDelegate> =
    rt::Global::new(DebugDelegate { vptr: &raw const DEBUG_DELEGATE_VTABLE.0.0.slots as *const rt::Table });

#[inline]
pub unsafe fn enable_debugger(isolate: *mut Isolate) { set_debug_delegate(isolate, DUMMY_DELEGATE.p()); }

#[inline]
pub unsafe fn disable_debugger(isolate: *mut Isolate) {
    set_debug_delegate(isolate, std::ptr::null_mut::<DebugDelegate>());
}

#[inline]
pub unsafe fn empty_message_queues(isolate: *mut Isolate) {
    while pump_message_loop(CcTest::default_platform(), isolate, MessageLoopBehavior::DoNotWait) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializedHandleScope {
    pub main_isolate: *mut isolate::Isolate,
    pub initialized_handle_scope_impl: UniquePtrInitializedHandleScopeImpl,
}

impl InitializedHandleScope {
    /// Prefixing the below with main_ reduces a lot of naming clashes.
    #[inline]
    pub unsafe fn main_isolate(this: *mut Self) -> *mut isolate::Isolate { (*this).main_isolate }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleAndZoneScope {
    pub base: InitializedHandleScope,
    pub allocator: AccountingAllocator,
    pub main_zone: UniquePtrZone,
}

/// This is a base class that can be overridden to implement a test platform. It
/// delegates all operations to the default platform.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPlatform {
    pub base: Platform,
}

impl TestPlatform {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Platform::destroy(this as *mut Platform); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Platform::new() };
        this.base.vptr = &raw const TEST_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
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
    pub create_boostable_priority_scope: unsafe fn(*mut TestPlatform) -> UniquePtrScopedBoostablePriority,
    pub create_blocking_scope: unsafe fn(*mut TestPlatform, i32) -> UniquePtrScopedBlockingCall,
    pub monotonically_increasing_time: unsafe fn(*mut TestPlatform) -> f64,
    pub current_clock_time_milliseconds: unsafe fn(*mut TestPlatform) -> isize,
    pub current_clock_time_millis: unsafe fn(*mut TestPlatform) -> f64,
    pub current_clock_time_milliseconds_high_resolution: unsafe fn(*mut TestPlatform) -> f64,
    pub get_stack_trace_printer: unsafe fn(*mut TestPlatform) -> Option<unsafe fn()>,
    pub get_tracing_controller: unsafe fn(*mut TestPlatform) -> *mut TracingController,
    pub dump_without_crashing: unsafe fn(*mut TestPlatform),
    pub get_high_allocation_throughput_observer: unsafe fn(*mut TestPlatform) -> *mut HighAllocationThroughputObserver,
    pub create_job_impl: unsafe fn(*mut TestPlatform, u8, usize, *const SourceLocation) -> UniquePtrJobHandle,
    pub post_task_on_worker_thread_impl: unsafe fn(*mut TestPlatform, u8, usize, *const SourceLocation),
    pub post_delayed_task_on_worker_thread_impl: unsafe fn(*mut TestPlatform, u8, usize, f64, *const SourceLocation),
}

pub static TEST_PLATFORM_VTABLE: rt::Const<(rt::VTable<TestPlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestPlatformVtable {
        destroy: TestPlatform::destroy,
        delete: |p0| unsafe {
            TestPlatform::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_page_allocator: TestPlatform::get_page_allocator,
        get_thread_isolated_allocator: TestPlatform::get_thread_isolated_allocator,
        get_zero_segment_size: |p0| unsafe { Platform::get_zero_segment_size(p0 as *mut Platform) },
        on_critical_memory_pressure: TestPlatform::on_critical_memory_pressure,
        number_of_worker_threads: TestPlatform::number_of_worker_threads,
        get_foreground_task_runner: |p0, p1, p2| unsafe {
            TestPlatform::get_foreground_task_runner(p0, p1, TaskPriority::task_priority(p2))
        },
        idle_tasks_enabled: TestPlatform::idle_tasks_enabled,
        create_boostable_priority_scope: |p0| unsafe { Platform::create_boostable_priority_scope(p0 as *mut Platform) },
        create_blocking_scope: |p0, p1| unsafe {
            Platform::create_blocking_scope(p0 as *mut Platform, BlockingType::blocking_type(p1))
        },
        monotonically_increasing_time: TestPlatform::monotonically_increasing_time,
        current_clock_time_milliseconds: |p0| unsafe { Platform::current_clock_time_milliseconds(p0 as *mut Platform) },
        current_clock_time_millis: TestPlatform::current_clock_time_millis,
        current_clock_time_milliseconds_high_resolution: |p0| unsafe {
            Platform::current_clock_time_milliseconds_high_resolution(p0 as *mut Platform)
        },
        get_stack_trace_printer: |p0| unsafe { Platform::get_stack_trace_printer(p0 as *mut Platform) },
        get_tracing_controller: TestPlatform::get_tracing_controller,
        dump_without_crashing: |p0| unsafe { Platform::dump_without_crashing(p0 as *mut Platform) },
        get_high_allocation_throughput_observer: |p0| unsafe {
            Platform::get_high_allocation_throughput_observer(p0 as *mut Platform)
        },
        create_job_impl: |p0, p1, p2, p3| unsafe {
            TestPlatform::create_job_impl(p0, TaskPriority::task_priority(p1), rt::same_bytes(p2), p3)
        },
        post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
            TestPlatform::post_task_on_worker_thread_impl(p0, TaskPriority::task_priority(p1), rt::same_bytes(p2), p3)
        },
        post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
            TestPlatform::post_delayed_task_on_worker_thread_impl(
                p0,
                TaskPriority::task_priority(p1),
                rt::same_bytes(p2),
                p3,
                p4,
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

pub unsafe fn get_internal_field<T: Copy>(wrapper: *mut Object, tag: u16) -> *mut T {
    Object::get_aligned_pointer_from_internal_field(wrapper, V8_WRAPPER_OBJECT_INDEX, tag) as *mut T
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InitializationState {
    Unset,
    Uninitialized,
    Initialized,
}

pub static INITIALIZATION_STATE: rt::Global<InitializationState> = rt::Global::new(InitializationState::Unset);

pub static G_CCTESTS: rt::Global<LazyInstanceImplString> = rt::Global::zeroed();

pub static TESTS: rt::Global<*mut UnorderedMapCcTest> = rt::Global::zeroed();

pub unsafe fn start_tests() {
    *TESTS.p() = rt::new_at(
        rt::operator_new(size_of::<UnorderedMapCcTest>()) as *mut UnorderedMapCcTest,
        UnorderedMapCcTest::new(),
    );
}

pub static INITIALIZE_CALLED: rt::Global<bool> = rt::Global::new(false);

pub static ISOLATE_USED: rt::Global<i32> = rt::Global::new(0);

pub static CC_TEST_ALLOCATOR: rt::Global<*mut ArrayBufferAllocator> =
    rt::Global::new(std::ptr::null_mut::<ArrayBufferAllocator>());

pub static CC_TEST_ISOLATE: rt::Global<*mut Isolate> = rt::Global::new(std::ptr::null_mut::<Isolate>());

pub static DEFAULT_PLATFORM: rt::Global<*mut Platform> = rt::Global::new(std::ptr::null_mut::<Platform>());

pub static SHOULD_CALL_DISPOSE: rt::Global<bool> = rt::Global::new(false);

impl CcTest {
    pub unsafe fn construct(
        this: *mut Self,
        callback: Option<unsafe fn()>,
        file: *const i8,
        name: *const i8,
        enabled: bool,
        initialize: bool,
        custom_v8_flags: *const i8,
        test_platform_factory: Option<unsafe fn() -> UniquePtrTestPlatform>,
    ) {
        (*this).callback = callback;
        (*this).initialize = initialize;
        <basic_string<i8>>::construct_with_s(
            &raw mut (*this).custom_v8_flags,
            if !custom_v8_flags.is_null() { custom_v8_flags } else { rt::EMPTY.as_ptr() },
            rt::zeroed!(allocator<i8>),
        );
        (*this).test_platform_factory = test_platform_factory;
        // Find the base name of this test (const_cast required on Windows).
        let mut basename = strrchr(file as *mut i8, b'/' as i32);
        if basename.is_null() {
            basename = strrchr(file as *mut i8, 92);
        }
        if basename.is_null() {
            basename = str_dup(file);
        } else {
            basename = str_dup(basename.add(1));
        }
        // Drop the extension, if there is one.
        let extension = strrchr(basename, b'.' as i32);
        if !extension.is_null() {
            *extension = 0;
        }
        // Install this test in the list of tests

        if enabled {
            let it: PairStringValueTypeTreeIteratorMapIteratorCcTest = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                MapCcTest::emplace::<
                    *mut basic_string<i8>,
                    *mut *mut Self,
                    __tree_node<ValueTypeCcTest, PairStringBasicStringConstCcTest>,
                    basic_string<i8>,
                    *mut Self,
                    (),
                    (),
                    UniquePtrStringValueTypeTreeNodeCcTest,
                >(
                    LazyInstanceImplString::pointer::<24>(G_CCTESTS.p()),
                    {
                        add_move_str(
                            t_3.p(),
                            {
                                add_move_str(
                                    t_2.p(),
                                    {
                                        <basic_string<i8>>::construct_with_s(
                                            t.p(),
                                            basename,
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t.live()
                                    },
                                    c"/".as_ptr(),
                                );
                                t_2.live()
                            },
                            name,
                        );
                        t_3.live()
                    },
                    &mut { this },
                )
            };
            check_with_msg!(it.second, c"Test with same name already exists");
        }
        delete_array::<i8>(basename);
    }

    pub unsafe fn run(this: *mut Self, snapshot_directory: *const i8) {
        check!(
            V8::initialize_icu_default_location(snapshot_directory, std::ptr::null::<i8>()),
            c"v8::V8::InitializeICUDefaultLocation(snapshot_directory)"
        );
        rt::scoped!(
            UniquePtrPlatform,
            underlying_default_platform = new_default_platform(
                0,
                IdleTaskSupport::Disabled,
                InProcessStackDumping::Disabled,
                UniquePtrTracingController::new(),
                PriorityMode::DontApply
            )
        );
        *DEFAULT_PLATFORM.p() = underlying_default_platform.get();
        rt::scoped!(UniquePtrPlatform, platform = UniquePtrPlatform::new());
        if (*this).test_platform_factory.is_some() {
            UniquePtrPlatform::assign::<TestPlatform, default_delete<TestPlatform>>(
                &raw mut platform,
                &mut rt::scoped(rt::known((*this).test_platform_factory)()).0,
            );
        } else {
            UniquePtrPlatform::assign_move::<(), ()>(&raw mut platform, &raw mut underlying_default_platform);
        }
        *SHOULD_CALL_DISPOSE.p() = true;
        v8::V8::initialize_platform_for_testing(platform.get());
        let object = platform.arrow();
        initialize_process(((**(object as *const *const PlatformVtable)).get_page_allocator)(object), 0);
        // Allow changing flags in cctests.
        if !<basic_string<i8>>::empty(&raw const (*this).custom_v8_flags) {
            V8::set_flags_from_string_with_length(
                <basic_string<i8>>::c_str(&raw const (*this).custom_v8_flags),
                <basic_string<i8>>::length(&raw const (*this).custom_v8_flags),
            );
        }
        // TODO(12887): Fix tests to avoid changing flag values after initialization.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).freeze_flags_after_init, false);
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
        register_extension(UniquePtrExtension::from_unique_ptr::<UniquePtrPrintExtension_2, PrintExtension>(
            &mut rt::scoped(make_unique_2::<PrintExtension>()).0,
        ));
        register_extension(UniquePtrExtension::from_unique_ptr::<UniquePtrProfilerExtension, ProfilerExtension>(
            &mut rt::scoped(make_unique_2::<ProfilerExtension>()).0,
        ));
        if !(*this).initialize {
            let _cmp = cmp_ne_impl(*INITIALIZATION_STATE.p(), InitializationState::Initialized);
            rt::check!(_cmp, v8_fatal, c"initialization_state_ != kInitialized");
            *INITIALIZATION_STATE.p() = InitializationState::Uninitialized;
            check_null!(*CC_TEST_ISOLATE.p(), c"(isolate_) == nullptr");
        } else {
            let _cmp = cmp_ne_impl(*INITIALIZATION_STATE.p(), InitializationState::Uninitialized);
            rt::check!(_cmp, v8_fatal, c"initialization_state_ != kUninitialized");
            *INITIALIZATION_STATE.p() = InitializationState::Initialized;
            check_null!(*CC_TEST_ISOLATE.p(), c"(isolate_) == nullptr");
            rt::object!(create_params = CreateParams::construct());
            (*create_params).array_buffer_allocator = *CC_TEST_ALLOCATOR.p();
            *CC_TEST_ISOLATE.p() = Isolate::make(create_params);
            Isolate::enter(*CC_TEST_ISOLATE.p());
        }
        rt::known((*this).callback)();
        if (*this).initialize {
            if isolate::Isolate::was_locker_ever_used(Self::i_isolate()) {
                rt::object!(locker = Locker::construct(*CC_TEST_ISOLATE.p()));
                empty_message_queues(*CC_TEST_ISOLATE.p());
            } else {
                empty_message_queues(*CC_TEST_ISOLATE.p());
            }
            Isolate::exit(*CC_TEST_ISOLATE.p());
            Isolate::dispose(*CC_TEST_ISOLATE.p());
            *CC_TEST_ISOLATE.p() = std::ptr::null_mut::<Isolate>();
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

    pub unsafe fn heap() -> *mut Heap { isolate::Isolate::heap(Self::i_isolate()) }

    pub unsafe fn read_only_heap() -> *mut ReadOnlyHeap { isolate::Isolate::read_only_heap(Self::i_isolate()) }

    pub unsafe fn disable_dispose_in_test() { *SHOULD_CALL_DISPOSE.p() = false; }

    pub unsafe fn add_global_function(
        env: Local<Context>,
        name: *const i8,
        callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    ) {
        let func_template = FunctionTemplate::make(
            *CC_TEST_ISOLATE.p(),
            callback,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let func = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const func_template),
            env,
        ));
        Function::set_name(Local::<Function>::arrow(&raw const func), v8_str(name));
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const env))),
            env,
            Local::<Value>::from_local(v8_str(name)),
            Local::<Value>::from_local_function(func),
        ));
    }

    pub unsafe fn make_string(str_: *const i8) -> Handle<string::String> {
        let isolate = Self::i_isolate();
        let factory = isolate::Isolate::factory(isolate);
        Factory::internalize_utf8_string(factory, basic_string_view::<i8, CharTraitsI8>::from_s(str_))
    }

    pub unsafe fn make_name(str_: *const i8, suffix: i32) -> Handle<string::String> {
        rt::local!(buffer, array<i8, 128>);
        sn_print_f(<span<i8>>::from_array::<array<i8, 128>, 128>(buffer), c"%s%d".as_ptr(), rt::va!(str_, suffix));
        Self::make_string(array::<i8, 128>::data(buffer))
    }

    pub unsafe fn random_number_generator() -> *mut RandomNumberGenerator {
        isolate::Isolate::random_number_generator(Self::init_isolate_once())
    }

    pub unsafe fn global() -> Local<Object> {
        Context::global(Local::<Context>::arrow(&Isolate::get_current_context(Self::isolate())))
    }

    /// TODO(dcarney): Remove.
    /// This must be called first in a test.
    pub unsafe fn initialize_vm() {
        check!(relaxed_load_i32(ISOLATE_USED.p()) == 0, c"!v8::base::Relaxed_Load(&isolate_used_)");
        check!(!*INITIALIZE_CALLED.p(), c"!initialize_called_");
        *INITIALIZE_CALLED.p() = true;
        let _handle_scope = rt::scoped(HandleScope::new(Self::isolate()));
        Context::enter(Local::<Context>::arrow(&Context::make(
            Self::isolate(),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        )));
    }

    pub unsafe fn new_context_cc_test_extension_flags(
        extension_flags: EnumSet<CcTestExtensionId>,
        isolate: *mut Isolate,
    ) -> Local<Context> {
        let mut extension_names = rt::room!([*const i8; CcTestExtensionId::MaxExtensions as usize]);
        let mut extension_count: i32 = 0;
        for i in 0..CcTestExtensionId::MaxExtensions as i32 {
            if !extension_flags.contains_2(CcTestExtensionId::cc_test_extension_id(i as u32)) {
                continue;
            }
            *(&raw mut extension_names as *mut *const i8).offset(extension_count as isize) =
                *(EXTENSION_NAME.p() as *const *const i8).offset(i as isize);
            extension_count = extension_count.wrapping_add(1);
        }
        let mut config =
            ExtensionConfiguration::with_name_count(extension_count, &raw mut extension_names as *mut *const i8);
        let context = Context::make(
            isolate,
            &raw mut config,
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        check!(!context.base.base.is_empty(), c"!context.IsEmpty()");
        context
    }
}

impl LocalContext {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const LOCAL_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
        {
            let _scope = rt::scoped(HandleScope::new((*this).isolate));
            Context::exit(Local::<Context>::arrow(&Local::<Context>::make_persistent_base(
                (*this).isolate,
                &raw const (*this).context.base,
            )));
            PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        }
        Persistent::<Context>::destroy(&raw mut (*this).context);
    }

    pub unsafe fn initialize(
        this: *mut Self,
        extensions: *mut ExtensionConfiguration,
        global_template: Local<ObjectTemplate>,
        global_object: Local<Value>,
    ) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let context = Context::make(
            (*this).isolate,
            extensions,
            MaybeLocal::<ObjectTemplate>::from_local(global_template),
            MaybeLocal::<Value>::from_local(global_object),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        PersistentBase::<Context>::reset_with_isolate(
            &raw mut (*this).context.base,
            (*this).isolate,
            &raw const context,
        );
        Context::enter(Local::<Context>::arrow(&raw const context));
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
    pub unsafe fn destroy(this: *mut Self) { handles::HandleScope::destroy(&raw mut (*this).handle_scope); }
}

impl Destroy<(), (), (), 0, 0, 0> for InitializedHandleScopeImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { InitializedHandleScopeImpl::destroy(this) }
}

impl InitializedHandleScopeImpl {
    #[inline]
    pub unsafe fn new(isolate: *mut isolate::Isolate) -> Self {
        Self { handle_scope: handles::HandleScope::new(isolate) }
    }
}

impl InitializedHandleScope {
    pub unsafe fn construct(this: *mut Self, isolate: *mut isolate::Isolate) {
        (*this).main_isolate = if !isolate.is_null() { isolate } else { CcTest::init_isolate_once() };
        (*this).initialized_handle_scope_impl = UniquePtrInitializedHandleScopeImpl::with_p(rt::new_at(
            rt::operator_new(size_of::<InitializedHandleScopeImpl>()) as *mut InitializedHandleScopeImpl,
            InitializedHandleScopeImpl::new((*this).main_isolate),
        ));
    }

    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrInitializedHandleScopeImpl::destroy_2::<()>(&raw mut (*this).initialized_handle_scope_impl);
    }
}

impl HandleAndZoneScope {
    pub unsafe fn construct(this: *mut Self) {
        InitializedHandleScope::construct(
            this as *mut InitializedHandleScope,
            std::ptr::null_mut::<isolate::Isolate>(),
        );
        AccountingAllocator::construct(&raw mut (*this).allocator);
        let p = rt::operator_new(size_of::<Zone>()) as *mut Zone;
        Zone::construct(p, &raw mut (*this).allocator, c"HandleAndZoneScope".as_ptr());
        (*this).main_zone = UniquePtrZone::with_p(p);
    }

    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrZone::destroy_2::<()>(&raw mut (*this).main_zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        InitializedHandleScope::destroy(this as *mut InitializedHandleScope);
    }
}

/// Takes a JSFunction and runs it through the test version of the optimizing
/// pipeline, allocating the temporary compilation artifacts in a given Zone.
/// For possible {flags} values, look at OptimizedCompilationInfo::Flag.
pub unsafe fn optimize(
    function: Handle<JSFunction>,
    zone: *mut Zone,
    isolate: *mut isolate::Isolate,
    flags: u32,
) -> Handle<JSFunction> {
    let shared = Handle::<SharedFunctionInfo>::with_object(JSFunction::shared(function.arrow().arrow()), isolate);
    let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_isolate(shared.arrow().arrow(), isolate);
    check!(is_compiled_scope.is_compiled() || Compiler::compile(isolate, DirectHandle::<JSFunction>::from_handle(function), ClearExceptionFlag::CLEAR_EXCEPTION, &raw mut is_compiled_scope), c"is_compiled_scope.is_compiled() || i::Compiler::Compile(isolate, function, i::Compiler::CLEAR_EXCEPTION, &is_compiled_scope)");
    check_not_null!(zone, c"(zone) != nullptr");
    rt::object!(
        info = OptimizedCompilationInfo::construct_with_zone(zone, isolate, shared, function, CodeKind::TURBOFAN_JS)
    );
    if (flags & !OptimizedCompilationInfo::INLINING) != 0 {
        unimplemented!();
    }
    if (flags & OptimizedCompilationInfo::INLINING) != 0 {
        OptimizedCompilationInfo::set_inlining(info);
    }
    check!(
        SharedFunctionInfo::has_bytecode_array(OptimizedCompilationInfo::shared_info(info).arrow().arrow()),
        c"info.shared_info()->HasBytecodeArray()"
    );
    JSFunction::ensure_feedback_vector(
        isolate,
        DirectHandle::<JSFunction>::from_handle(function),
        &raw mut is_compiled_scope,
    );
    let code =
        DirectHandle::<Code>::from_handle(Pipeline::generate_code_for_testing(info, isolate).to_handle_checked());
    JSFunction::update_optimized_code(
        function.arrow().arrow(),
        isolate,
        code.deref(),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    function
}

pub unsafe fn print_test_list() {
    let mut test_num: i32 = 0;
    let range = LazyInstanceImplString::get(G_CCTESTS.p());
    let mut begin = MapCcTest::begin_const(range);
    let end = MapCcTest::end_const(range);
    while ne_tree_const_iterator::<
        basic_string<i8>,
        *mut CcTest,
        __tree_node<ValueTypeCcTest, PairStringBasicStringConstCcTest>,
    >(begin, end)
    {
        let entry = __map_const_iterator::<TreeConstIteratorStringValueTypeCcTest>::deref(&raw const begin);
        rt::printf(c"**>Test: %s\n".as_ptr(), rt::va!(<basic_string<i8>>::c_str(&raw const (*entry).first)));
        test_num = test_num.wrapping_add(1);
        __map_const_iterator::<TreeConstIteratorStringValueTypeCcTest>::inc(&raw mut begin);
    }
    rt::printf(c"\nTotal number of tests: %d\n".as_ptr(), rt::va!(test_num));
}

pub unsafe fn main_(mut argc: i32, argv: *mut *mut i8) -> i32 {
    let mut usage = rt::room!(basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_6, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_7, basic_string<i8>);
        add_move_str(
            t_7.p(),
            {
                add_move_str(
                    t_2.p(),
                    {
                        add_move_str(
                            t_3.p(),
                            {
                                add_move_str(
                                    t_4.p(),
                                    {
                                        add_move_str(
                                            t_5.p(),
                                            {
                                                add_str_move(t_6.p(), c"Usage: ".as_ptr(), {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        *argv.add(0),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                });
                                                t_6.live()
                                            },
                                            c" [--list]".as_ptr(),
                                        );
                                        t_5.live()
                                    },
                                    c" [[V8_FLAGS] CCTEST]\n\n".as_ptr(),
                                );
                                t_4.live()
                            },
                            c"Options:\n".as_ptr(),
                        );
                        t_3.live()
                    },
                    c"  --list:   list all cctests\n".as_ptr(),
                );
                t_2.live()
            },
            c"  CCTEST:   cctest identfier returned by --list\n".as_ptr(),
        );
        add_move_str(&raw mut usage, t_7.live(), c"  V8_FLAGS: see V8 options below\n\n\n".as_ptr());
    }
    let _usage = rt::guard(&raw mut usage);
    FlagList::set_flags_from_command_line(
        &raw mut argc,
        argv,
        true,
        HelpOptions::new(ExitBehavior::Exit, <basic_string<i8>>::c_str(&raw const usage)),
    );
    let mut test_arg: *const i8 = std::ptr::null::<i8>();
    let mut i: i32 = 1;
    while i < argc {
        'next: {
            let arg = *argv.offset(i as isize) as *const i8;
            if strcmp(arg, c"--list".as_ptr()) == 0 {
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
                    c"Running multiple tests in sequence is not allowed. Use tools/run-tests.py instead.\n".as_ptr(),
                    rt::va!(),
                );
                return 1;
            }
            test_arg = arg;
        }
        i += 1;
    }
    if test_arg.is_null() {
        rt::printf(c"Ran 0 tests.\n".as_ptr(), rt::va!());
        return 0;
    }
    let it = MapCcTest::find_const_less::<*const i8>(LazyInstanceImplString::get(G_CCTESTS.p()), &raw const test_arg);
    if eq_tree_const_iterator::<
        basic_string<i8>,
        *mut CcTest,
        __tree_node<ValueTypeCcTest, PairStringBasicStringConstCcTest>,
    >(it, MapCcTest::end_const(LazyInstanceImplString::get(G_CCTESTS.p())))
    {
        rt::fprintf(*stderr.p(), c"ERROR: Did not find test %s.\n".as_ptr(), rt::va!(test_arg));
        return 1;
    }
    let test = (*__map_const_iterator::<TreeConstIteratorStringValueTypeCcTest>::arrow(&raw const it)).second;
    CcTest::run(test, *argv.add(0));
    0
}

pub static REGISTER_THREADED_TEST_TESTS: rt::Global<VectorRegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_threaded_test_tests() {
    rt::at_exit!(REGISTER_THREADED_TEST_TESTS.p());
}

pub unsafe fn is_valid_unwrap_object(object: *mut Object) -> bool {
    let addr = ValueHelper::value_as_address::<Object>(object);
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
    pub unsafe fn get_page_allocator(this: *mut Self) -> *mut PageAllocator {
        let object = CcTest::default_platform();
        ((**(object as *const *const PlatformVtable)).get_page_allocator)(object)
    }

    pub unsafe fn on_critical_memory_pressure(this: *mut Self) {
        let object = CcTest::default_platform();
        ((**(object as *const *const PlatformVtable)).on_critical_memory_pressure)(object);
    }

    pub unsafe fn number_of_worker_threads(this: *mut Self) -> i32 {
        let object = CcTest::default_platform();
        ((**(object as *const *const PlatformVtable)).number_of_worker_threads)(object)
    }

    pub unsafe fn get_foreground_task_runner(
        this: *mut Self,
        isolate: *mut Isolate,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        let object = CcTest::default_platform();
        ((**(object as *const *const PlatformVtable)).get_foreground_task_runner)(object, isolate, priority as u8)
    }

    pub unsafe fn post_task_on_worker_thread_impl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: UniquePtrTask,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        Platform::post_task_on_worker_thread(
            CcTest::default_platform(),
            priority,
            UniquePtrTask::new_move(&raw mut task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_26_VALUE.p() }),
        );
    }

    pub unsafe fn post_delayed_task_on_worker_thread_impl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: UniquePtrTask,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        Platform::post_delayed_task_on_worker_thread(
            CcTest::default_platform(),
            priority,
            UniquePtrTask::new_move(&raw mut task),
            delay_in_seconds,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_16_VALUE.p() }),
        );
    }

    pub unsafe fn create_job_impl(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: UniquePtrJobTask,
        location: *const SourceLocation,
    ) -> UniquePtrJobHandle {
        let _job_task = rt::guard(&raw mut job_task);
        Platform::create_job(
            CcTest::default_platform(),
            priority,
            UniquePtrJobTask::new_move(&raw mut job_task),
            *location,
        )
    }

    pub unsafe fn monotonically_increasing_time(this: *mut Self) -> f64 {
        let object = CcTest::default_platform();
        ((**(object as *const *const PlatformVtable)).monotonically_increasing_time)(object)
    }

    pub unsafe fn current_clock_time_millis(this: *mut Self) -> f64 {
        let object = CcTest::default_platform();
        ((**(object as *const *const PlatformVtable)).current_clock_time_millis)(object)
    }

    pub unsafe fn idle_tasks_enabled(this: *mut Self, isolate: *mut Isolate) -> bool {
        let object = CcTest::default_platform();
        ((**(object as *const *const PlatformVtable)).idle_tasks_enabled)(object, isolate)
    }

    pub unsafe fn get_tracing_controller(this: *mut Self) -> *mut TracingController {
        let object = CcTest::default_platform();
        ((**(object as *const *const PlatformVtable)).get_tracing_controller)(object)
    }

    pub unsafe fn get_thread_isolated_allocator(this: *mut Self) -> *mut ThreadIsolatedAllocator {
        let object = CcTest::default_platform();
        ((**(object as *const *const PlatformVtable)).get_thread_isolated_allocator)(object)
    }
}
