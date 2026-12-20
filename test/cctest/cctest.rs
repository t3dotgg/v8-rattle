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

use crate::imports::{stderr, strcmp};
use crate::include::libplatform::libplatform::{
    idle_task_support, in_process_stack_dumping, message_loop_behavior, priority_mode,
};
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo_Value;
use crate::include::v8_initialization::V8;
use crate::include::v8_internal::{Internals, ValueHelper};
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams};
use crate::include::v8_local_handle::{
    HandleScope, Local_BigInt, Local_Context, Local_Data, Local_Function, Local_FunctionTemplate, Local_Integer,
    Local_Number, Local_Object, Local_ObjectTemplate, Local_Signature, Local_String_, Local_Symbol, Local_Value,
    MaybeLocal_Function, MaybeLocal_ObjectTemplate, MaybeLocal_String_, MaybeLocal_Value, v8_Local_Script_c65f6,
    v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_locker::Locker;
use crate::include::v8_maybe::{Maybe_bool, Maybe_i32};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_persistent_handle::{PersistentBase_Context, Persistent_Context};
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, PageAllocator, Platform, Platform_vtable, TaskPriority,
    ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_primitive::{BigInt, Integer, Number, String_, String__Utf8Value, Symbol, new_string_type};
use crate::include::v8_script::{
    Script, ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_CompileOptions,
    ScriptCompiler_ConsumeCodeCacheTask, ScriptCompiler_ScriptStreamingTask, ScriptCompiler_Source,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::shared_ptr_TaskRunner;
use crate::lib::__string::char_traits::char_traits_u16;
use crate::lib::source_location::source_location;
use crate::lib::span::span_i8;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_3740, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, string,
    strrchr_i8_ptr_i32_53531,
};
use crate::lib::string_view::string_view;
use crate::src::api::api::RegisterExtension;
use crate::src::base::atomicops::{Relaxed_Load_i32, Relaxed_Store_i32};
use crate::src::base::bounds::IsInRange_i32_i32;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_i32_i32, FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage,
};
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::strings::SNPrintF;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::compiler::Compiler;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::copies::base::logging::CmpLEImpl_f64_f64;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_Platform_41566, __Cr_unique_ptr_Task_abff1,
    __Cr_unique_ptr_TracingController_f7ec3, unique_ptr_Extension, unique_ptr_JobHandle, unique_ptr_ScopedBlockingCall,
    unique_ptr_ScopedBoostablePriority, unique_ptr_Zone,
};
use crate::src::copies::lib::array::array_i8_128;
use crate::src::debug::debug_interface::{DebugDelegate, DebugDelegate_VTABLE, SetDebugDelegate};
use crate::src::flags::flags::{FlagList, FlagList_HelpOptions, FlagValue_bool, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_Code, DirectHandle_JSFunction, Handle_JSFunction, Handle_SharedFunctionInfo, Handle_String_,
};
use crate::src::heap::cppgc_internal::platform::{InitializeProcess, ShutdownProcess};
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::libplatform::default_platform::{NewDefaultPlatform, PumpMessageLoop};
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::sandbox::hardware_support::HardwareSandboxingDisabledOrSupportsSignalDeliveryInSandbox;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::utils::allocation::{DeleteArray_i8, NewArray_u16, StrDup};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::cctest::copies::lib::__memory::unique_ptr::{
    make_unique_PrintExtension_0, make_unique_ProfilerExtension_0, unique_ptr_InitializedHandleScopeImpl,
    unique_ptr_TestPlatform,
};
use crate::test_::cctest::copies::lib::__utility::pair::{pair_const_string_CcTest_ptr, pair_fd39};
use crate::test_::cctest::copies::lib::__vector::vector::vector_const_RegisterThreadedTest_ptr;
use crate::test_::cctest::copies::lib::initializer_list::initializer_list_CcTestExtensionId;
use crate::test_::cctest::copies::lib::map::{
    __map_const_iterator_ad51, map_string_CcTest_ptr, op_eq___map_const_iterator_ad51_ref,
    op_ne___map_const_iterator_ad51_ref,
};
use crate::test_::cctest::copies::lib::source_location::{
    __Cr_source_location___impl_value_36ae6, __Cr_source_location___impl_value_dd7e5,
};
use crate::test_::cctest::copies::lib::unordered_map::unordered_map_string_CcTest_ptr;
use crate::test_::cctest::copies::src::base::enum_set::CcTestExtensionFlags;
use crate::test_::cctest::copies::src::base::lazy_instance::LazyInstanceImpl_e29e;
use crate::test_::cctest::copies::src::base::logging::CmpNEImpl_46b7;
use crate::test_::cctest::test_api::{
    AllocationChecker, ApiNumberChecker_bool, ApiNumberChecker_f32, ApiNumberChecker_f64, ApiNumberChecker_i32,
    ApiNumberChecker_isize, ApiNumberChecker_u32, ApiNumberChecker_usize, ApiObjectChecker, EmbedderType,
    RecursiveReentrantJSChecker, ReturnValueChecker_bool, ReturnValueChecker_f32, ReturnValueChecker_f64,
    ReturnValueChecker_i32, ReturnValueChecker_u32, SeqOneByteStringChecker_bool_0, SeqOneByteStringChecker_f32_0,
    SeqOneByteStringChecker_f64_0, SeqOneByteStringChecker_i32_0, SeqOneByteStringChecker_isize_0,
    SeqOneByteStringChecker_isize_1, SeqOneByteStringChecker_u32_0, SeqOneByteStringChecker_usize_0,
    SeqOneByteStringChecker_usize_1, SeqOneByteStringChecker_void_0, SeqOneByteStringChecker_void_ptr_0,
    ThrowInReentrantJSChecker, UnexpectedObjectChecker,
};
use crate::test_::cctest::test_cpu_profiler::FastApiReceiver;
use crate::test_::shared::copies::src::base::logging::CmpGEImpl_f64_f64;

pub type InitializationState = u32;
pub const kUnset: InitializationState = 0;
pub const kUninitialized: InitializationState = 1;
pub const kInitialized: InitializationState = 2;

pub static initialization_state_: rt::Global<InitializationState> = rt::Global::new(kUnset);

pub static g_cctests: rt::Global<LazyInstanceImpl_e29e> = rt::Global::zeroed();

pub static tests_: rt::Global<*mut unordered_map_string_CcTest_ptr> = rt::Global::zeroed();

pub unsafe fn start_tests_() {
    *tests_.p() = rt::new_at(
        rt::operator_new(size_of::<unordered_map_string_CcTest_ptr>()) as *mut unordered_map_string_CcTest_ptr,
        unordered_map_string_CcTest_ptr::new(),
    );
}

pub static CcTest_initialize_called_: rt::Global<bool> = rt::Global::new(false);

pub static CcTest_isolate_used_: rt::Global<i32> = rt::Global::new(0);

pub static CcTest_allocator_: rt::Global<*mut ArrayBuffer_Allocator> =
    rt::Global::new(std::ptr::null_mut::<ArrayBuffer_Allocator>());

pub static CcTest_isolate_: rt::Global<*mut Isolate> = rt::Global::new(std::ptr::null_mut::<Isolate>());

pub static CcTest_default_platform_: rt::Global<*mut Platform> = rt::Global::new(std::ptr::null_mut::<Platform>());

pub static CcTest_should_call_dispose_: rt::Global<bool> = rt::Global::new(false);

impl CcTest {
    pub unsafe fn ctor(
        this: *mut Self,
        callback: Option<unsafe fn()>,
        file: *const i8,
        name: *const i8,
        enabled: bool,
        initialize: bool,
        custom_v8_flags: *const i8,
        test_platform_factory: Option<unsafe fn() -> unique_ptr_TestPlatform>,
    ) {
        (*this).callback_ = callback;
        (*this).initialize_ = initialize;
        string::ctor_0(
            &raw mut (*this).custom_v8_flags_,
            if !custom_v8_flags.is_null() { custom_v8_flags } else { rt::EMPTY.as_ptr() },
            rt::zeroed!(allocator_i8),
        );
        (*this).test_platform_factory_ = test_platform_factory;
        // Find the base name of this test (const_cast required on Windows).
        let mut basename = strrchr_i8_ptr_i32_53531(file as *mut i8, b'/' as i32);
        if basename.is_null() {
            basename = strrchr_i8_ptr_i32_53531(file as *mut i8, 92);
        }
        if basename.is_null() {
            basename = StrDup(file);
        } else {
            basename = StrDup(basename.add(1));
        }
        // Drop the extension, if there is one.
        let extension = strrchr_i8_ptr_i32_53531(basename, b'.' as i32);
        if !extension.is_null() {
            *extension = 0;
        }
        if enabled {
            let it: pair_fd39 = {
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
                map_string_CcTest_ptr::emplace_string_CcTest_ptr(
                    LazyInstanceImpl_e29e::Pointer(g_cctests.p()),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_1.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_2.p(),
                                    {
                                        string::ctor_0(t_3.p(), basename, rt::zeroed!(allocator_i8));
                                        t_3.live()
                                    },
                                    c"/".as_ptr(),
                                );
                                t_2.live()
                            },
                            name,
                        );
                        t_1.live()
                    },
                    &mut { this },
                )
            };
            rt::check!(it.second, V8_Fatal, c"Test with same name already exists");
        }
        DeleteArray_i8(basename);
    }

    pub unsafe fn Run(this: *mut Self, snapshot_directory: *const i8) {
        rt::check!(
            V8::InitializeICUDefaultLocation(snapshot_directory, std::ptr::null::<i8>()),
            V8_Fatal,
            c"v8::V8::InitializeICUDefaultLocation(snapshot_directory)"
        );
        let mut underlying_default_platform = NewDefaultPlatform(
            0,
            idle_task_support::kDisabled,
            in_process_stack_dumping::kDisabled,
            __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
            priority_mode::kDontApply,
        );
        let _underlying_default_platform = rt::guard(&raw mut underlying_default_platform);
        *CcTest_default_platform_.p() = underlying_default_platform.get();
        let mut platform = __Cr_unique_ptr_Platform_41566::new_default_delete_Platform_0();
        let _platform = rt::guard(&raw mut platform);
        if (*this).test_platform_factory_.is_some() {
            __Cr_unique_ptr_Platform_41566::op_assign_TestPlatform_4b58(
                &raw mut platform,
                &mut rt::scoped(rt::known((*this).test_platform_factory_)()).0,
            );
        } else {
            __Cr_unique_ptr_Platform_41566::op_assign(&raw mut platform, &raw mut underlying_default_platform);
        }
        *CcTest_should_call_dispose_.p() = true;
        crate::src::init::v8::V8::InitializePlatformForTesting(platform.get());
        let this_1 = platform.op_arrow();
        InitializeProcess(((**(this_1 as *const *const Platform_vtable)).GetPageAllocator)(this_1), 0);
        // Allow changing flags in cctests.
        if !string::empty(&raw const (*this).custom_v8_flags_) {
            V8::SetFlagsFromString_usize(
                string::c_str(&raw const (*this).custom_v8_flags_),
                string::length(&raw const (*this).custom_v8_flags_),
            );
        }
        // TODO(12887): Fix tests to avoid changing flag values after initialization.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        V8::Initialize();
        V8::InitializeExternalStartupData(snapshot_directory);
        if HardwareSandboxingDisabledOrSupportsSignalDeliveryInSandbox() {
            let kUseDefaultTrapHandler: bool = true;
            rt::check!(
                V8::EnableWebAssemblyTrapHandler(kUseDefaultTrapHandler),
                V8_Fatal,
                c"v8::V8::EnableWebAssemblyTrapHandler(kUseDefaultTrapHandler)"
            );
        }
        Self::set_array_buffer_allocator(ArrayBuffer_Allocator::NewDefaultAllocator());
        RegisterExtension(unique_ptr_Extension::new_PrintExtension_43bc(
            &mut rt::scoped(make_unique_PrintExtension_0()).0,
        ));
        RegisterExtension(unique_ptr_Extension::new_15d6(&mut rt::scoped(make_unique_ProfilerExtension_0()).0));
        if !(*this).initialize_ {
            let _cmp = CmpNEImpl_46b7(*initialization_state_.p(), kInitialized);
            rt::check!(_cmp, V8_Fatal, c"initialization_state_ != kInitialized");
            *initialization_state_.p() = kUninitialized;
            rt::check!((*CcTest_isolate_.p()).is_null(), V8_Fatal, c"(isolate_) == nullptr");
        } else {
            let _cmp = CmpNEImpl_46b7(*initialization_state_.p(), kUninitialized);
            rt::check!(_cmp, V8_Fatal, c"initialization_state_ != kUninitialized");
            *initialization_state_.p() = kInitialized;
            rt::check!((*CcTest_isolate_.p()).is_null(), V8_Fatal, c"(isolate_) == nullptr");
            rt::large!(create_params, Isolate_CreateParams);
            Isolate_CreateParams::ctor(create_params);
            let _create_params = rt::guard(create_params);
            (*create_params).array_buffer_allocator = *CcTest_allocator_.p();
            *CcTest_isolate_.p() = Isolate::New(create_params);
            Isolate::Enter(*CcTest_isolate_.p());
        }
        rt::known((*this).callback_)();
        if (*this).initialize_ {
            if crate::src::execution::isolate::Isolate::was_locker_ever_used(Self::i_isolate()) {
                let mut locker = rt::room!(Locker);
                Locker::ctor(&raw mut locker, *CcTest_isolate_.p());
                let _locker = rt::guard(&raw mut locker);
                EmptyMessageQueues(*CcTest_isolate_.p());
            } else {
                EmptyMessageQueues(*CcTest_isolate_.p());
            }
            Isolate::Exit(*CcTest_isolate_.p());
            Isolate::Dispose(*CcTest_isolate_.p());
            *CcTest_isolate_.p() = std::ptr::null_mut::<Isolate>();
        } else {
            rt::check!((*CcTest_isolate_.p()).is_null(), V8_Fatal, c"(isolate_) == nullptr");
        }
        if *CcTest_should_call_dispose_.p() {
            V8::Dispose();
        }
        ShutdownProcess();
        if *CcTest_should_call_dispose_.p() {
            V8::DisposePlatform();
        }
    }

    pub unsafe fn heap() -> *mut Heap { crate::src::execution::isolate::Isolate::heap(Self::i_isolate()) }

    pub unsafe fn read_only_heap() -> *mut ReadOnlyHeap {
        crate::src::execution::isolate::Isolate::read_only_heap(Self::i_isolate())
    }

    pub unsafe fn disable_dispose_in_test() { *CcTest_should_call_dispose_.p() = false; }

    pub unsafe fn AddGlobalFunction(
        env: Local_Context,
        name: *const i8,
        callback: Option<unsafe fn(*const FunctionCallbackInfo_Value)>,
    ) {
        let func_template = FunctionTemplate::New(
            *CcTest_isolate_.p(),
            callback,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let func = MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local_FunctionTemplate::op_arrow(&raw const func_template),
            env,
        ));
        Function::SetName(Local_Function::op_arrow(&raw const func), v8_str(name));
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const env))),
            env,
            Local_Value::new_String_(v8_str(name)),
            Local_Value::new_Function(func),
        ));
    }

    pub unsafe fn MakeString(str_: *const i8) -> Handle_String_ {
        let isolate = Self::i_isolate();
        let factory = crate::src::execution::isolate::Isolate::factory(isolate);
        Factory::InternalizeUtf8String(factory, string_view::__Cr_new_i8_ptr_1bb49(str_))
    }

    pub unsafe fn MakeName(str_: *const i8, suffix: i32) -> Handle_String_ {
        rt::large!(buffer, array_i8_128);
        SNPrintF(span_i8::new_i8_128(buffer), c"%s%d".as_ptr(), rt::va!(str_, suffix));
        Self::MakeString(array_i8_128::data(buffer))
    }

    pub unsafe fn random_number_generator() -> *mut RandomNumberGenerator {
        crate::src::execution::isolate::Isolate::random_number_generator(Self::InitIsolateOnce())
    }

    pub unsafe fn global() -> Local_Object {
        Context::Global(Local_Context::op_arrow(&Isolate::GetCurrentContext(Self::isolate())))
    }

    pub unsafe fn InitializeVM() {
        rt::check!(
            Relaxed_Load_i32(CcTest_isolate_used_.p()) == 0,
            V8_Fatal,
            c"!v8::base::Relaxed_Load(&isolate_used_)"
        );
        rt::check!(!*CcTest_initialize_called_.p(), V8_Fatal, c"!initialize_called_");
        *CcTest_initialize_called_.p() = true;
        let _handle_scope = rt::scoped(HandleScope::new(Self::isolate()));
        Context::Enter(Local_Context::op_arrow(&Context::New(
            Self::isolate(),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        )));
    }

    pub unsafe fn NewContext_CcTestExtensionFlags(
        extension_flags: CcTestExtensionFlags,
        isolate: *mut Isolate,
    ) -> Local_Context {
        let mut extension_names = rt::room!([*const i8; 3]);
        let mut extension_count: i32 = 0;
        for i in 0..kMaxExtensions as i32 {
            if !extension_flags.contains(i as CcTestExtensionId) {
                continue;
            }
            *(&raw mut extension_names as *mut *const i8).offset(extension_count as isize) =
                *(kExtensionName.p() as *const *const i8).offset(i as isize);
            extension_count = extension_count.wrapping_add(1);
        }
        let mut config = ExtensionConfiguration::new_i32(extension_count, &raw mut extension_names as *mut *const i8);
        let context = Context::New(
            isolate,
            &raw mut config,
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::check!(!context.base.base.IsEmpty(), V8_Fatal, c"!context.IsEmpty()");
        context
    }
}

impl LocalContext {
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const LocalContext_VTABLE.0.0.slots as *const rt::Table;
        {
            let _scope = rt::scoped(HandleScope::new((*this).isolate_));
            Context::Exit(Local_Context::op_arrow(&Local_Context::New_PersistentBase_Context_ref(
                (*this).isolate_,
                &raw const (*this).context_.base,
            )));
            PersistentBase_Context::Reset(&raw mut (*this).context_.base);
        }
        Persistent_Context::dtor(&raw mut (*this).context_);
    }

    pub unsafe fn Initialize(
        this: *mut Self,
        extensions: *mut ExtensionConfiguration,
        global_template: Local_ObjectTemplate,
        global_object: Local_Value,
    ) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let context = Context::New(
            (*this).isolate_,
            extensions,
            MaybeLocal_ObjectTemplate::new_ObjectTemplate(global_template),
            MaybeLocal_Value::new_Value(global_object),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        PersistentBase_Context::Reset_Context(&raw mut (*this).context_.base, (*this).isolate_, &raw const context);
        Context::Enter(Local_Context::op_arrow(&raw const context));
    }
}

// This indirection is needed because HandleScopes cannot be heap-allocated, and
// we don't want any unnecessary #includes in cctest.h.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializedHandleScopeImpl {
    pub handle_scope_: crate::src::handles::handles::HandleScope,
}

impl InitializedHandleScopeImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        crate::src::handles::handles::HandleScope::dtor(&raw mut (*this).handle_scope_);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut crate::src::execution::isolate::Isolate) -> Self {
        Self { handle_scope_: crate::src::handles::handles::HandleScope::new(isolate) }
    }
}

impl InitializedHandleScope {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut crate::src::execution::isolate::Isolate) {
        (*this).main_isolate_ = if !isolate.is_null() { isolate } else { CcTest::InitIsolateOnce() };
        (*this).initialized_handle_scope_impl_ = unique_ptr_InitializedHandleScopeImpl::new_6fe6(rt::new_at(
            rt::operator_new(size_of::<InitializedHandleScopeImpl>()) as *mut InitializedHandleScopeImpl,
            InitializedHandleScopeImpl::new((*this).main_isolate_),
        ));
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_InitializedHandleScopeImpl::dtor(&raw mut (*this).initialized_handle_scope_impl_);
    }
}

impl HandleAndZoneScope {
    pub unsafe fn ctor(this: *mut Self) {
        InitializedHandleScope::ctor(
            this as *mut InitializedHandleScope,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        let p_1 = rt::operator_new(size_of::<Zone>()) as *mut Zone;
        Zone::ctor(p_1, &raw mut (*this).allocator_, c"HandleAndZoneScope".as_ptr());
        (*this).main_zone_ = unique_ptr_Zone::new_default_delete_Zone_0_Zone_ptr(p_1);
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_Zone::dtor(&raw mut (*this).main_zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        InitializedHandleScope::dtor(this as *mut InitializedHandleScope);
    }
}

pub unsafe fn Optimize(
    function: Handle_JSFunction,
    zone: *mut Zone,
    isolate: *mut crate::src::execution::isolate::Isolate,
    flags: u32,
) -> Handle_JSFunction {
    let shared = Handle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
        JSFunction::shared(function.op_arrow().op_arrow()),
        isolate,
    );
    let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(shared.op_arrow().op_arrow(), isolate);
    rt::check!(is_compiled_scope.is_compiled() || Compiler::Compile(isolate, DirectHandle_JSFunction::new_JSFunction(function), Compiler::CLEAR_EXCEPTION, &raw mut is_compiled_scope), V8_Fatal, c"is_compiled_scope.is_compiled() || i::Compiler::Compile(isolate, function, i::Compiler::CLEAR_EXCEPTION, &is_compiled_scope)");
    rt::check!(!zone.is_null(), V8_Fatal, c"(zone) != nullptr");
    rt::large!(info, OptimizedCompilationInfo);
    OptimizedCompilationInfo::internal_ctor_Zone_ptr_Isolate_ptr_Handle_SharedFunctionInfo__ac288(
        info,
        zone,
        isolate,
        shared,
        function,
        code_kind::TURBOFAN_JS,
    );
    let _info = rt::guard(info);
    if (flags & !(OptimizedCompilationInfo::kInlining as i32) as u32) != 0 {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
    }
    if (flags & OptimizedCompilationInfo::kInlining) != 0 {
        OptimizedCompilationInfo::set_inlining(info);
    }
    rt::check!(
        SharedFunctionInfo::HasBytecodeArray(OptimizedCompilationInfo::shared_info(info).op_arrow().op_arrow()),
        V8_Fatal,
        c"info.shared_info()->HasBytecodeArray()"
    );
    JSFunction::EnsureFeedbackVector(
        isolate,
        DirectHandle_JSFunction::new_JSFunction(function),
        &raw mut is_compiled_scope,
    );
    let code = DirectHandle_Code::new_Code(Pipeline::GenerateCodeForTesting(info, isolate).ToHandleChecked());
    JSFunction::UpdateOptimizedCode(function.op_arrow().op_arrow(), isolate, code.op_deref(), UPDATE_WRITE_BARRIER);
    function
}

pub unsafe fn PrintTestList() {
    let mut test_num: i32 = 0;
    let range_1: *const map_string_CcTest_ptr = LazyInstanceImpl_e29e::Get(g_cctests.p());
    let mut begin_1 = map_string_CcTest_ptr::begin(range_1);
    let end_1 = map_string_CcTest_ptr::end(range_1);
    while op_ne___map_const_iterator_ad51_ref(begin_1, end_1) {
        let entry: *const pair_const_string_CcTest_ptr = __map_const_iterator_ad51::op_deref(&raw const begin_1);
        rt::printf(c"**>Test: %s\n".as_ptr(), rt::va!(string::c_str(&raw const (*entry).first)));
        test_num = test_num.wrapping_add(1);
        __map_const_iterator_ad51::op_inc(&raw mut begin_1);
    }
    rt::printf(c"\nTotal number of tests: %d\n".as_ptr(), rt::va!(test_num));
}

pub unsafe fn main_(mut argc: i32, argv: *mut *mut i8) -> i32 {
    let mut usage = rt::room!(string);
    {
        rt::temp!(t_7, string);
        rt::temp!(t_6, string);
        rt::temp!(t_5, string);
        rt::temp!(t_4, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, string);
        rt::temp!(t_1, string);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            t_1.p(),
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_2.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_3.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_4.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                            t_5.p(),
                                            {
                                                op_add_i8_char_traits_i8_allocator_i8_3740(
                                                    t_6.p(),
                                                    c"Usage: ".as_ptr(),
                                                    {
                                                        string::ctor_0(
                                                            t_7.p(),
                                                            *argv.add(0),
                                                            rt::zeroed!(allocator_i8),
                                                        );
                                                        t_7.live()
                                                    },
                                                );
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
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            &raw mut usage,
            t_1.live(),
            c"  V8_FLAGS: see V8 options below\n\n\n".as_ptr(),
        );
    }
    let _usage = rt::guard(&raw mut usage);
    FlagList::SetFlagsFromCommandLine(
        &raw mut argc,
        argv,
        true,
        FlagList_HelpOptions::new(FlagList_HelpOptions::kExit, string::c_str(&raw const usage)),
    );
    let mut test_arg: *const i8 = std::ptr::null::<i8>();
    let mut i: i32 = 1;
    while i < argc {
        'next: {
            let arg = *argv.offset(i as isize) as *const i8;
            if strcmp(arg, c"--list".as_ptr()) == 0 {
                PrintTestList();
                return 0;
            }
            if *arg as u8 == b'-' {
                // Ignore flags that weren't removed by SetFlagsFromCommandLine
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
        i = i.wrapping_add(1);
    }
    if test_arg.is_null() {
        rt::printf(c"Ran 0 tests.\n".as_ptr(), rt::va!());
        return 0;
    }
    let it = map_string_CcTest_ptr::find_const_i8_ptr_less_string_0(
        LazyInstanceImpl_e29e::Get(g_cctests.p()),
        &raw const test_arg,
    );
    let a_9 = map_string_CcTest_ptr::end(LazyInstanceImpl_e29e::Get(g_cctests.p()));
    if op_eq___map_const_iterator_ad51_ref(it, a_9) {
        rt::fprintf(*stderr.p(), c"ERROR: Did not find test %s.\n".as_ptr(), rt::va!(test_arg));
        return 1;
    }
    let test = (*__map_const_iterator_ad51::op_arrow(&raw const it)).second;
    CcTest::Run(test, *argv.add(0));
    0
}

pub static RegisterThreadedTest_tests_: rt::Global<vector_const_RegisterThreadedTest_ptr> = rt::Global::zeroed();

pub unsafe fn start_RegisterThreadedTest_tests_() { rt::at_exit(RegisterThreadedTest_tests_.p()); }

pub unsafe fn IsValidUnwrapObject(object: *mut Object) -> bool {
    let addr = ValueHelper::ValueAsAddress_Object(object);
    let instance_type = Internals::GetInstanceType(addr);
    IsInRange_i32_i32(instance_type, Internals::kFirstJSApiObjectType, Internals::kLastJSApiObjectType)
        || instance_type == Internals::kJSObjectType
        || instance_type == Internals::kJSSpecialApiObjectType
}

impl TestPlatform {
    pub unsafe fn GetPageAllocator(this: *mut Self) -> *mut PageAllocator {
        let this_1 = CcTest::default_platform();
        ((**(this_1 as *const *const Platform_vtable)).GetPageAllocator)(this_1)
    }

    pub unsafe fn OnCriticalMemoryPressure(this: *mut Self) {
        let this_1 = CcTest::default_platform();
        ((**(this_1 as *const *const Platform_vtable)).OnCriticalMemoryPressure)(this_1);
    }

    pub unsafe fn NumberOfWorkerThreads(this: *mut Self) -> i32 {
        let this_1 = CcTest::default_platform();
        ((**(this_1 as *const *const Platform_vtable)).NumberOfWorkerThreads)(this_1)
    }

    pub unsafe fn GetForegroundTaskRunner(
        this: *mut Self,
        isolate: *mut Isolate,
        priority: TaskPriority,
    ) -> shared_ptr_TaskRunner {
        let this_1 = CcTest::default_platform();
        ((**(this_1 as *const *const Platform_vtable)).GetForegroundTaskRunner)(this_1, isolate, priority)
    }

    pub unsafe fn PostTaskOnWorkerThreadImpl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: __Cr_unique_ptr_Task_abff1,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        Platform::PostTaskOnWorkerThread(
            CcTest::default_platform(),
            priority,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_36ae6.p() }),
        );
    }

    pub unsafe fn PostDelayedTaskOnWorkerThreadImpl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        Platform::PostDelayedTaskOnWorkerThread(
            CcTest::default_platform(),
            priority,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            delay_in_seconds,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dd7e5.p() }),
        );
    }

    pub unsafe fn CreateJobImpl(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: __Cr_unique_ptr_JobTask_1a2db,
        location: *const SourceLocation,
    ) -> unique_ptr_JobHandle {
        let _job_task = rt::guard(&raw mut job_task);
        Platform::CreateJob(
            CcTest::default_platform(),
            priority,
            __Cr_unique_ptr_JobTask_1a2db::new(&raw mut job_task),
            *location,
        )
    }

    pub unsafe fn MonotonicallyIncreasingTime(this: *mut Self) -> f64 {
        let this_1 = CcTest::default_platform();
        ((**(this_1 as *const *const Platform_vtable)).MonotonicallyIncreasingTime)(this_1)
    }

    pub unsafe fn CurrentClockTimeMillis(this: *mut Self) -> f64 {
        let this_1 = CcTest::default_platform();
        ((**(this_1 as *const *const Platform_vtable)).CurrentClockTimeMillis)(this_1)
    }

    pub unsafe fn IdleTasksEnabled(this: *mut Self, isolate: *mut Isolate) -> bool {
        let this_1 = CcTest::default_platform();
        ((**(this_1 as *const *const Platform_vtable)).IdleTasksEnabled)(this_1, isolate)
    }

    pub unsafe fn GetTracingController(this: *mut Self) -> *mut TracingController {
        let this_1 = CcTest::default_platform();
        ((**(this_1 as *const *const Platform_vtable)).GetTracingController)(this_1)
    }

    pub unsafe fn GetThreadIsolatedAllocator(this: *mut Self) -> *mut ThreadIsolatedAllocator {
        let this_1 = CcTest::default_platform();
        ((**(this_1 as *const *const Platform_vtable)).GetThreadIsolatedAllocator)(this_1)
    }
}

pub type CcTestExtensionId = u32;
pub const GC_EXTENSION_ID: CcTestExtensionId = 0;
pub const PRINT_EXTENSION_ID: CcTestExtensionId = 1;
pub const PROFILER_EXTENSION_ID: CcTestExtensionId = 2;
pub const kMaxExtensions: CcTestExtensionId = 3;

pub static kExtensionName: rt::Const<[*const i8; 3]> =
    rt::Const::new([c"v8/gc".as_ptr(), c"v8/print".as_ptr(), c"v8/profiler".as_ptr()]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CcTest {
    pub callback_: Option<unsafe fn()>,
    pub initialize_: bool,
    pub custom_v8_flags_: string,
    pub test_platform_factory_: Option<unsafe fn() -> unique_ptr_TestPlatform>,
}

impl rt::Destroy for CcTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut CcTest) { CcTest::dtor(this) }
}

impl CcTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).custom_v8_flags_); }

    #[inline]
    pub unsafe fn isolate() -> *mut Isolate {
        rt::check!(!(*CcTest_isolate_.p()).is_null(), V8_Fatal, c"(isolate_) != nullptr");
        Relaxed_Store_i32(CcTest_isolate_used_.p(), 1);
        *CcTest_isolate_.p()
    }

    #[inline]
    pub unsafe fn InitIsolateOnce() -> *mut crate::src::execution::isolate::Isolate {
        if !*CcTest_initialize_called_.p() {
            Self::InitializeVM();
        }
        Self::i_isolate()
    }

    #[inline]
    pub unsafe fn i_isolate() -> *mut crate::src::execution::isolate::Isolate {
        Self::isolate() as *mut crate::src::execution::isolate::Isolate
    }

    #[inline]
    pub unsafe fn default_platform() -> *mut Platform { *CcTest_default_platform_.p() }

    #[inline]
    pub unsafe fn array_buffer_allocator() -> *mut ArrayBuffer_Allocator { *CcTest_allocator_.p() }

    #[inline]
    pub unsafe fn set_array_buffer_allocator(allocator: *mut ArrayBuffer_Allocator) {
        *CcTest_allocator_.p() = allocator;
    }

    // Helper function to configure a context.
    // Must be in a HandleScope.
    #[inline]
    pub unsafe fn NewContext(isolate: *mut Isolate) -> Local_Context {
        Self::NewContext_initializer_list_CcTestExtensionId(initializer_list_CcTestExtensionId::new(), isolate)
    }

    #[inline]
    pub unsafe fn NewContext_initializer_list_CcTestExtensionId(
        extensions: initializer_list_CcTestExtensionId,
        isolate: *mut Isolate,
    ) -> Local_Context {
        Self::NewContext_CcTestExtensionFlags(CcTestExtensionFlags::new(extensions), isolate)
    }
}

// Switches between all the Api tests using the threading support.
// In order to get a surprising but repeatable pattern of thread
// switching it has extra semaphores to control the order in which
// the tests alternate, not relying solely on the big V8 lock.
//
// A test is augmented with calls to ApiTestFuzzer::Fuzz() in its
// callbacks.  This will have no effect when we are not running the
// thread fuzzing test.  In the thread fuzzing test it will
// pseudorandomly select a successor thread and switch execution
// to that thread, suspending the current test.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiTestFuzzer {
    pub base: SandboxableThread,
    pub test_number_: i32,
    pub gate_: Semaphore,
    pub active_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiTestFuzzer_vtable {
    pub destroy: unsafe fn(*mut ApiTestFuzzer),
    pub delete: unsafe fn(*mut ApiTestFuzzer),
    pub Run: unsafe fn(*mut ApiTestFuzzer),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ApiTestFuzzer),
    pub Dispatch: unsafe fn(*mut ApiTestFuzzer),
}

pub static ApiTestFuzzer_VTABLE: rt::Const<(rt::VTable<ApiTestFuzzer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiTestFuzzer_vtable {
        destroy: ApiTestFuzzer::dtor,
        delete: |p0| unsafe {
            ApiTestFuzzer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ApiTestFuzzer::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl ApiTestFuzzer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const ApiTestFuzzer_VTABLE.0.0.slots as *const rt::Table;
        Semaphore::dtor(&raw mut (*this).gate_);
        SandboxableThread::dtor(this as *mut SandboxableThread);
    }
}

pub type ApiTestFuzzer_PartOfTest = u32;
impl ApiTestFuzzer {
    pub const FIRST_PART: ApiTestFuzzer_PartOfTest = 0;
    pub const SECOND_PART: ApiTestFuzzer_PartOfTest = 1;
    pub const THIRD_PART: ApiTestFuzzer_PartOfTest = 2;
    pub const FOURTH_PART: ApiTestFuzzer_PartOfTest = 3;
    pub const FIFTH_PART: ApiTestFuzzer_PartOfTest = 4;
    pub const SIXTH_PART: ApiTestFuzzer_PartOfTest = 5;
    pub const SEVENTH_PART: ApiTestFuzzer_PartOfTest = 6;
    pub const EIGHTH_PART: ApiTestFuzzer_PartOfTest = 7;
    pub const LAST_PART: ApiTestFuzzer_PartOfTest = ApiTestFuzzer::EIGHTH_PART;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, num: i32) {
        SandboxableThread::ctor(
            this as *mut SandboxableThread,
            &Thread_Options::new_i8_ptr_i32(c"ApiTestFuzzer".as_ptr(), 0),
        );
        (*this).base.base.vptr = &raw const ApiTestFuzzer_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_number_ = num;
        Semaphore::ctor(&raw mut (*this).gate_, 0);
        (*this).active_ = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterThreadedTest {
    pub callback_: Option<unsafe fn()>,
    pub name_: *const i8,
}

impl RegisterThreadedTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, callback: Option<unsafe fn()>, name: *const i8) {
        (*this).callback_ = callback;
        (*this).name_ = name;
        vector_const_RegisterThreadedTest_ptr::push_back(RegisterThreadedTest_tests_.p(), &mut (this as *const Self));
    }

    #[inline]
    pub unsafe fn count() -> i32 { vector_const_RegisterThreadedTest_ptr::size(RegisterThreadedTest_tests_.p()) as i32 }

    #[inline]
    pub unsafe fn nth(i: i32) -> *const Self {
        // Added tests used to be prepended to a linked list and therefore the last
        // one to be added was at index 0. This ensures that we keep this behavior.
        *vector_const_RegisterThreadedTest_ptr::op_index(
            RegisterThreadedTest_tests_.p(),
            Self::count().wrapping_sub(i).wrapping_sub(1) as usize,
        )
    }

    #[inline]
    pub unsafe fn callback(self) -> Option<unsafe fn()> { self.callback_ }

    #[inline]
    pub unsafe fn name(self) -> *const i8 { self.name_ }
}

// A LocalContext holds a reference to a v8::Context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalContext_vtable {
    pub destroy: unsafe fn(*mut LocalContext),
    pub delete: unsafe fn(*mut LocalContext),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalContext {
    pub vptr: *const rt::Table,
    pub context_: Persistent_Context,
    pub isolate_: *mut Isolate,
}

impl rt::Destroy for LocalContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalContext) { LocalContext::dtor(this) }
}

pub static LocalContext_VTABLE: rt::Const<(rt::VTable<LocalContext_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocalContext_vtable {
        destroy: LocalContext::dtor,
        delete: |p0| unsafe {
            LocalContext::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl LocalContext {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr(
        this: *mut Self,
        isolate: *mut Isolate,
        extensions: *mut ExtensionConfiguration,
        global_template: Local_ObjectTemplate,
        global_object: Local_Value,
    ) {
        (*this).vptr = &raw const LocalContext_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Persistent_Context::new();
        (*this).isolate_ = isolate;
        Self::Initialize(this, extensions, global_template, global_object);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        extensions: *mut ExtensionConfiguration,
        global_template: Local_ObjectTemplate,
        global_object: Local_Value,
    ) {
        Self::ctor_Isolate_ptr(this, CcTest::isolate(), extensions, global_template, global_object);
    }

    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Context {
        ValueHelper::HandleAsValue_Persistent_c05f(&raw const (*this).context_)
    }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Context { Self::op_arrow(this) }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        (*this).isolate_ as *mut crate::src::execution::isolate::Isolate
    }

    #[inline]
    pub unsafe fn local(this: *const Self) -> Local_Context {
        Local_Context::New_PersistentBase_Context_ref((*this).isolate_, &raw const (*this).context_.base)
    }
}

#[inline]
pub unsafe fn AsciiToTwoByteString(source: *const i8) -> *mut u16 {
    let array_length: usize = rt::strlen(source).wrapping_add(1);
    let converted = NewArray_u16(array_length);
    for i in 0..array_length {
        *converted.add(i) = *source.add(i) as u16;
    }
    converted
}

#[inline]
pub unsafe fn AsciiToTwoByteString_u16_ptr(source: *const u16, length_out: *mut usize) -> *mut u16 {
    let array_length: usize = char_traits_u16::length(source).wrapping_add(1);
    let converted = NewArray_u16(array_length);
    for i in 0..array_length {
        *converted.add(i) = *source.add(i);
    }
    if !length_out.is_null() {
        *length_out = array_length.wrapping_sub(1);
    }
    converted
}

#[inline]
pub unsafe fn v8_num(x: f64) -> Local_Number { Number::New(Isolate::GetCurrent(), x) }

#[inline]
pub unsafe fn v8_int(x: i32) -> Local_Integer { Integer::New(Isolate::GetCurrent(), x) }

#[inline]
pub unsafe fn v8_uint(x: u32) -> Local_Integer { Integer::NewFromUnsigned(Isolate::GetCurrent(), x) }

#[inline]
pub unsafe fn v8_bigint(x: isize) -> Local_BigInt { BigInt::New(Isolate::GetCurrent(), x) }

#[inline]
pub unsafe fn v8_str(x: *const i8) -> Local_String_ {
    MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
        Isolate::GetCurrent(),
        x,
        new_string_type::kNormal,
        -1,
    ))
}

#[inline]
pub unsafe fn v8_str_Isolate_ptr(isolate: *mut Isolate, x: *const i8) -> Local_String_ {
    MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(isolate, x, new_string_type::kNormal, -1))
}

#[inline]
pub unsafe fn v8_symbol(name: *const i8) -> Local_Symbol { Symbol::New(Isolate::GetCurrent(), v8_str(name)) }

#[inline]
pub unsafe fn v8_compile_Local_String_(x: Local_String_) -> v8_Local_Script_c65f6 {
    let mut result = v8_Local_Script_c65f6::new();
    rt::check!(
        v8_MaybeLocal_Script_d6e5f::ToLocal_Script(
            &Script::Compile(
                Isolate::GetCurrentContext(Isolate::GetCurrent()),
                x,
                std::ptr::null_mut::<ScriptOrigin>()
            ),
            &raw mut result
        ),
        V8_Fatal,
        c"v8::Script::Compile(v8::Isolate::GetCurrent()->GetCurrentContext(), x) .ToLocal(&result)"
    );
    result
}

#[inline]
pub unsafe fn v8_compile(x: *const i8) -> v8_Local_Script_c65f6 { v8_compile_Local_String_(v8_str(x)) }

#[inline]
pub unsafe fn v8_try_compile_Local_String_(x: Local_String_) -> v8_MaybeLocal_Script_d6e5f {
    Script::Compile(Isolate::GetCurrentContext(Isolate::GetCurrent()), x, std::ptr::null_mut::<ScriptOrigin>())
}

#[inline]
pub unsafe fn v8_try_compile(x: *const i8) -> v8_MaybeLocal_Script_d6e5f { v8_try_compile_Local_String_(v8_str(x)) }

#[inline]
pub unsafe fn CompileWithOrigin_Local_String__Local_String__bool(
    source: Local_String_,
    origin_url: Local_String_,
    is_shared_cross_origin: bool,
) -> v8_Local_Script_c65f6 {
    let isolate = Isolate::GetCurrent();
    let mut origin = rt::room!(ScriptOrigin);
    ScriptOrigin::ctor(
        &raw mut origin,
        Local_Value::new_String_(origin_url),
        0,
        0,
        is_shared_cross_origin,
        -1,
        Local_Value::new(),
        false,
        false,
        false,
        Local_Data::new(),
    );
    let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
        source,
        &raw const origin,
        std::ptr::null_mut::<ScriptCompiler_CachedData>(),
        std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
    );
    let _script_source = rt::guard(&raw mut script_source);
    v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut ScriptCompiler::Compile(
        Isolate::GetCurrentContext(isolate),
        &raw mut script_source,
        ScriptCompiler::kNoCompileOptions,
        ScriptCompiler::kNoCacheNoReason,
    ))
}

#[inline]
pub unsafe fn CompileWithOrigin_Local_String__i8_ptr_bool(
    source: Local_String_,
    origin_url: *const i8,
    is_shared_cross_origin: bool,
) -> v8_Local_Script_c65f6 {
    CompileWithOrigin_Local_String__Local_String__bool(source, v8_str(origin_url), is_shared_cross_origin)
}

#[inline]
pub unsafe fn CompileWithOrigin(
    source: *const i8,
    origin_url: *const i8,
    is_shared_cross_origin: bool,
) -> v8_Local_Script_c65f6 {
    CompileWithOrigin_Local_String__Local_String__bool(v8_str(source), v8_str(origin_url), is_shared_cross_origin)
}

// Helper functions that compile and run the source.
#[inline]
pub unsafe fn CompileRun_Local_Context_i8_ptr(context: Local_Context, source: *const i8) -> MaybeLocal_Value {
    Script::Run(
        v8_Local_Script_c65f6::op_arrow(&v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
            context,
            v8_str(source),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        context,
    )
}

#[inline]
pub unsafe fn CompileRunChecked(isolate: *mut Isolate, source: *const i8) -> Local_Value {
    let source_string =
        MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(isolate, source, new_string_type::kNormal, -1));
    let context = Isolate::GetCurrentContext(isolate);
    let script = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
        context,
        source_string,
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    MaybeLocal_Value::ToLocalChecked(&mut Script::Run(v8_Local_Script_c65f6::op_arrow(&raw const script), context))
}

#[inline]
pub unsafe fn CompileRun_Local_String_(source: Local_String_) -> Local_Value {
    let mut result = Local_Value::new();
    if MaybeLocal_Value::ToLocal_Value(
        &Script::Run(
            v8_Local_Script_c65f6::op_arrow(&v8_compile_Local_String_(source)),
            Isolate::GetCurrentContext(Isolate::GetCurrent()),
        ),
        &raw mut result,
    ) {
        return result;
    }
    Local_Value::new()
}

// Helper functions that compile and run the source.
#[inline]
pub unsafe fn CompileRun(source: *const i8) -> Local_Value { CompileRun_Local_String_(v8_str(source)) }

#[inline]
pub unsafe fn v8_run_int32value(script: v8_Local_Script_c65f6) -> i32 {
    let isolate = Isolate::GetCurrent();
    let context = Isolate::GetCurrentContext(isolate);
    Maybe_i32::FromJust(&mut Value::Int32Value(
        Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
            v8_Local_Script_c65f6::op_arrow(&raw const script),
            context,
        ))),
        context,
    ))
}

#[inline]
pub unsafe fn v8_run_int32(source: *const i8) -> i32 {
    let isolate = Isolate::GetCurrent();
    let context = Isolate::GetCurrentContext(isolate);
    Maybe_i32::FromJust(&mut Value::Int32Value(Local_Value::op_arrow(&CompileRunChecked(isolate, source)), context))
}

#[inline]
pub unsafe fn v8_run_bool(source: *const i8) -> bool {
    let isolate = Isolate::GetCurrent();
    Value::BooleanValue(Local_Value::op_arrow(&CompileRunChecked(isolate, source)), isolate)
}

#[inline]
pub unsafe fn CompileRun_Local_Context_Source_ptr_CompileOptions(
    context: Local_Context,
    script_source: *mut ScriptCompiler_Source,
    options: ScriptCompiler_CompileOptions,
) -> Local_Value {
    let mut result = Local_Value::new();
    if MaybeLocal_Value::ToLocal_Value(
        &Script::Run(
            v8_Local_Script_c65f6::op_arrow(&v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut ScriptCompiler::Compile(
                context,
                script_source,
                options,
                ScriptCompiler::kNoCacheNoReason,
            ))),
            context,
        ),
        &raw mut result,
    ) {
        return result;
    }
    Local_Value::new()
}

// Helper functions that compile and run the source with given origin.
#[inline]
pub unsafe fn CompileRunWithOrigin_i32(
    source: *const i8,
    origin_url: *const i8,
    line_number: i32,
    column_number: i32,
) -> Local_Value {
    let isolate = Isolate::GetCurrent();
    let context = Isolate::GetCurrentContext(isolate);
    let mut origin = rt::room!(ScriptOrigin);
    ScriptOrigin::ctor(
        &raw mut origin,
        Local_Value::new_String_(v8_str(origin_url)),
        line_number,
        column_number,
        false,
        -1,
        Local_Value::new(),
        false,
        false,
        false,
        Local_Data::new(),
    );
    let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
        v8_str(source),
        &raw const origin,
        std::ptr::null_mut::<ScriptCompiler_CachedData>(),
        std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
    );
    let _script_source = rt::guard(&raw mut script_source);
    CompileRun_Local_Context_Source_ptr_CompileOptions(context, &raw mut script_source, 0)
}

#[inline]
pub unsafe fn CompileRunWithOrigin_Local_String_(source: Local_String_, origin_url: *const i8) -> Local_Value {
    let isolate = Isolate::GetCurrent();
    let context = Isolate::GetCurrentContext(isolate);
    let mut script_source: ScriptCompiler_Source = {
        let mut t_1 = rt::room!(ScriptOrigin);
        ScriptOrigin::ctor(
            &raw mut t_1,
            Local_Value::new_String_(v8_str(origin_url)),
            0,
            0,
            false,
            -1,
            Local_Value::new(),
            false,
            false,
            false,
            Local_Data::new(),
        );
        ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source,
            &raw mut t_1,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        )
    };
    let _script_source = rt::guard(&raw mut script_source);
    CompileRun_Local_Context_Source_ptr_CompileOptions(context, &raw mut script_source, 0)
}

#[inline]
pub unsafe fn CompileRunWithOrigin(source: *const i8, origin_url: *const i8) -> Local_Value {
    CompileRunWithOrigin_Local_String_(v8_str(source), origin_url)
}

// Run a ScriptStreamingTask in a separate thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamerThread {
    pub base: Thread,
    pub task_: *mut ScriptCompiler_ScriptStreamingTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamerThread_vtable {
    pub destroy: unsafe fn(*mut StreamerThread),
    pub delete: unsafe fn(*mut StreamerThread),
    pub Run: unsafe fn(*mut StreamerThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut StreamerThread),
    pub Dispatch: unsafe fn(*mut StreamerThread),
}

impl rt::Destroy for StreamerThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut StreamerThread) { StreamerThread::dtor(this) }
}

pub static StreamerThread_VTABLE: rt::Const<(rt::VTable<StreamerThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamerThread_vtable {
        destroy: StreamerThread::dtor,
        delete: |p0| unsafe {
            StreamerThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: StreamerThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl StreamerThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn StartThreadForTaskAndJoin(
        task: *mut ScriptCompiler_ScriptStreamingTask,
        i_isolate: *mut crate::src::execution::isolate::Isolate,
    ) {
        rt::large!(thread, Self);
        Self::ctor(thread, task);
        let _thread = rt::guard(thread);
        rt::check!(Thread::Start(thread as *mut Thread), V8_Fatal, c"thread.Start()");
        LocalHeap::internal_ExecuteWhileParked_Lambda_Lambda_87_9b603(
            crate::src::execution::isolate::Isolate::main_thread_local_heap(i_isolate),
            StreamerThread_StartThreadForTaskAndJoin_Lambda { thread },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamerThread_StartThreadForTaskAndJoin_Lambda {
    pub thread: *mut StreamerThread,
}

impl StreamerThread_StartThreadForTaskAndJoin_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { Thread::Join((*this).thread as *mut Thread); }
}

impl StreamerThread {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, task: *mut ScriptCompiler_ScriptStreamingTask) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new());
        (*this).base.vptr = &raw const StreamerThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).task_ = task;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) { ScriptCompiler_ScriptStreamingTask::Run((*this).task_); }
}

#[inline]
pub unsafe fn ExpectString(code: *const i8, expected: *const i8) {
    let result = CompileRun(code);
    rt::check!(Value::IsString(Local_Value::op_arrow(&raw const result)), V8_Fatal, c"result->IsString()");
    let mut utf8 = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(&raw mut utf8, Isolate::GetCurrent(), result);
    let _utf8 = rt::guard(&raw mut utf8);
    let _cmp = CmpEQImpl_i32_i32(0, strcmp(expected, String__Utf8Value::op_deref(&raw mut utf8)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(expected, *utf8)");
}

#[inline]
pub unsafe fn ExpectInt32(code: *const i8, expected: i32) {
    let result = CompileRun(code);
    rt::check!(Value::IsInt32(Local_Value::op_arrow(&raw const result)), V8_Fatal, c"result->IsInt32()");
    let _cmp = CmpEQImpl_i32_i32(
        expected,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            Isolate::GetCurrentContext(Isolate::GetCurrent()),
        )),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"expected == result->Int32Value(v8::Isolate::GetCurrent()->GetCurrentContext()) .FromJust()"
    );
}

#[inline]
pub unsafe fn ExpectBoolean(code: *const i8, expected: bool) {
    let result = CompileRun(code);
    rt::check!(Value::IsBoolean(Local_Value::op_arrow(&raw const result)), V8_Fatal, c"result->IsBoolean()");
    let _cmp = CmpEQImpl_bool_bool(
        expected,
        Value::BooleanValue(Local_Value::op_arrow(&raw const result), Isolate::GetCurrent()),
    );
    rt::check!(_cmp, V8_Fatal, c"expected == result->BooleanValue(v8::Isolate::GetCurrent())");
}

#[inline]
pub unsafe fn ExpectTrue(code: *const i8) { ExpectBoolean(code, true); }

#[inline]
pub unsafe fn ExpectFalse(code: *const i8) { ExpectBoolean(code, false); }

#[inline]
pub unsafe fn ExpectObject(code: *const i8, expected: Local_Value) {
    let result = CompileRun(code);
    rt::check!(
        Value::SameValue(Local_Value::op_arrow(&raw const result), expected),
        V8_Fatal,
        c"result->SameValue(expected)"
    );
}

#[inline]
pub unsafe fn ExpectUndefined(code: *const i8) {
    let result = CompileRun(code);
    rt::check!(Value::IsUndefined(Local_Value::op_arrow(&raw const result)), V8_Fatal, c"result->IsUndefined()");
}

#[inline]
pub unsafe fn CheckDoubleEquals(expected: f64, actual: f64) {
    let kEpsilon: f64 = 1e-10;
    let _cmp = CmpLEImpl_f64_f64(expected, actual + kEpsilon);
    rt::check!(_cmp, V8_Fatal, c"expected <= actual + kEpsilon");
    let _cmp = CmpGEImpl_f64_f64(expected, actual - kEpsilon);
    rt::check!(_cmp, V8_Fatal, c"expected >= actual - kEpsilon");
}

pub static dummy_delegate: rt::Global<DebugDelegate> =
    rt::Global::new(DebugDelegate { vptr: &raw const DebugDelegate_VTABLE.0.0.slots as *const rt::Table });

#[inline]
pub unsafe fn EnableDebugger(isolate: *mut Isolate) { SetDebugDelegate(isolate, dummy_delegate.p()); }

#[inline]
pub unsafe fn DisableDebugger(isolate: *mut Isolate) {
    SetDebugDelegate(isolate, std::ptr::null_mut::<DebugDelegate>());
}

#[inline]
pub unsafe fn EmptyMessageQueues(isolate: *mut Isolate) {
    while PumpMessageLoop(CcTest::default_platform(), isolate, message_loop_behavior::kDoNotWait) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializedHandleScope {
    pub main_isolate_: *mut crate::src::execution::isolate::Isolate,
    pub initialized_handle_scope_impl_: unique_ptr_InitializedHandleScopeImpl,
}

impl InitializedHandleScope {
    // Prefixing the below with main_ reduces a lot of naming clashes.
    #[inline]
    pub unsafe fn main_isolate(this: *mut Self) -> *mut crate::src::execution::isolate::Isolate {
        (*this).main_isolate_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleAndZoneScope {
    pub base: InitializedHandleScope,
    pub allocator_: AccountingAllocator,
    pub main_zone_: unique_ptr_Zone,
}

// This is a base class that can be overridden to implement a test platform. It
// delegates all operations to the default platform.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPlatform {
    pub base: Platform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPlatform_vtable {
    pub destroy: unsafe fn(*mut TestPlatform),
    pub delete: unsafe fn(*mut TestPlatform),
    pub GetPageAllocator: unsafe fn(*mut TestPlatform) -> *mut PageAllocator,
    pub GetThreadIsolatedAllocator: unsafe fn(*mut TestPlatform) -> *mut ThreadIsolatedAllocator,
    pub GetZeroSegmentSize: unsafe fn(*mut TestPlatform) -> usize,
    pub OnCriticalMemoryPressure: unsafe fn(*mut TestPlatform),
    pub NumberOfWorkerThreads: unsafe fn(*mut TestPlatform) -> i32,
    pub GetForegroundTaskRunner: unsafe fn(*mut TestPlatform, *mut Isolate, TaskPriority) -> shared_ptr_TaskRunner,
    pub IdleTasksEnabled: unsafe fn(*mut TestPlatform, *mut Isolate) -> bool,
    pub CreateBoostablePriorityScope: unsafe fn(*mut TestPlatform) -> unique_ptr_ScopedBoostablePriority,
    pub CreateBlockingScope: unsafe fn(*mut TestPlatform, BlockingType) -> unique_ptr_ScopedBlockingCall,
    pub MonotonicallyIncreasingTime: unsafe fn(*mut TestPlatform) -> f64,
    pub CurrentClockTimeMilliseconds: unsafe fn(*mut TestPlatform) -> isize,
    pub CurrentClockTimeMillis: unsafe fn(*mut TestPlatform) -> f64,
    pub CurrentClockTimeMillisecondsHighResolution: unsafe fn(*mut TestPlatform) -> f64,
    pub GetStackTracePrinter: unsafe fn(*mut TestPlatform) -> Option<unsafe fn()>,
    pub GetTracingController: unsafe fn(*mut TestPlatform) -> *mut TracingController,
    pub DumpWithoutCrashing: unsafe fn(*mut TestPlatform),
    pub GetHighAllocationThroughputObserver: unsafe fn(*mut TestPlatform) -> *mut HighAllocationThroughputObserver,
    pub CreateJobImpl: unsafe fn(*mut TestPlatform, TaskPriority, usize, *const SourceLocation) -> unique_ptr_JobHandle,
    pub PostTaskOnWorkerThreadImpl: unsafe fn(*mut TestPlatform, TaskPriority, usize, *const SourceLocation),
    pub PostDelayedTaskOnWorkerThreadImpl:
        unsafe fn(*mut TestPlatform, TaskPriority, usize, f64, *const SourceLocation),
}

pub static TestPlatform_VTABLE: rt::Const<(rt::VTable<TestPlatform_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestPlatform_vtable {
        destroy: TestPlatform::dtor,
        delete: |p0| unsafe {
            TestPlatform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetPageAllocator: TestPlatform::GetPageAllocator,
        GetThreadIsolatedAllocator: TestPlatform::GetThreadIsolatedAllocator,
        GetZeroSegmentSize: |p0| unsafe { Platform::GetZeroSegmentSize(p0 as *mut Platform) },
        OnCriticalMemoryPressure: TestPlatform::OnCriticalMemoryPressure,
        NumberOfWorkerThreads: TestPlatform::NumberOfWorkerThreads,
        GetForegroundTaskRunner: TestPlatform::GetForegroundTaskRunner,
        IdleTasksEnabled: TestPlatform::IdleTasksEnabled,
        CreateBoostablePriorityScope: |p0| unsafe { Platform::CreateBoostablePriorityScope(p0 as *mut Platform) },
        CreateBlockingScope: |p0, p1| unsafe { Platform::CreateBlockingScope(p0 as *mut Platform, p1) },
        MonotonicallyIncreasingTime: TestPlatform::MonotonicallyIncreasingTime,
        CurrentClockTimeMilliseconds: |p0| unsafe { Platform::CurrentClockTimeMilliseconds(p0 as *mut Platform) },
        CurrentClockTimeMillis: TestPlatform::CurrentClockTimeMillis,
        CurrentClockTimeMillisecondsHighResolution: |p0| unsafe {
            Platform::CurrentClockTimeMillisecondsHighResolution(p0 as *mut Platform)
        },
        GetStackTracePrinter: |p0| unsafe { Platform::GetStackTracePrinter(p0 as *mut Platform) },
        GetTracingController: TestPlatform::GetTracingController,
        DumpWithoutCrashing: |p0| unsafe { Platform::DumpWithoutCrashing(p0 as *mut Platform) },
        GetHighAllocationThroughputObserver: |p0| unsafe {
            Platform::GetHighAllocationThroughputObserver(p0 as *mut Platform)
        },
        CreateJobImpl: |p0, p1, p2, p3| unsafe { TestPlatform::CreateJobImpl(p0, p1, rt::same_bytes(p2), p3) },
        PostTaskOnWorkerThreadImpl: |p0, p1, p2, p3| unsafe {
            TestPlatform::PostTaskOnWorkerThreadImpl(p0, p1, rt::same_bytes(p2), p3)
        },
        PostDelayedTaskOnWorkerThreadImpl: |p0, p1, p2, p3, p4| unsafe {
            TestPlatform::PostDelayedTaskOnWorkerThreadImpl(p0, p1, rt::same_bytes(p2), p3, p4)
        },
    },
},));

impl TestPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Platform::dtor(this as *mut Platform); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Platform::new() };
        this.base.vptr = &raw const TestPlatform_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub const kV8WrapperObjectIndex: i32 = 1;

pub type ApiCheckerResult = u8;
pub mod api_checker_result {
    pub const kNotCalled: u8 = 0;
    pub const kSlowCalled: u8 = 1 << 0;
    pub const kFastCalled: u8 = 1 << 1;
}

pub unsafe fn GetInternalField_RecursiveReentrantJSChecker(
    wrapper: *mut Object,
    tag: u16,
) -> *mut RecursiveReentrantJSChecker {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag) as *mut RecursiveReentrantJSChecker
}

pub unsafe fn GetInternalField_AllocationChecker(wrapper: *mut Object, tag: u16) -> *mut AllocationChecker {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag) as *mut AllocationChecker
}

pub unsafe fn GetInternalField_ApiNumberChecker_bool(wrapper: *mut Object, tag: u16) -> *mut ApiNumberChecker_bool {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag) as *mut ApiNumberChecker_bool
}

pub unsafe fn GetInternalField_ApiNumberChecker_f64(wrapper: *mut Object, tag: u16) -> *mut ApiNumberChecker_f64 {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag) as *mut ApiNumberChecker_f64
}

pub unsafe fn GetInternalField_ApiNumberChecker_f32(wrapper: *mut Object, tag: u16) -> *mut ApiNumberChecker_f32 {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag) as *mut ApiNumberChecker_f32
}

pub unsafe fn GetInternalField_ApiNumberChecker_i32(wrapper: *mut Object, tag: u16) -> *mut ApiNumberChecker_i32 {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag) as *mut ApiNumberChecker_i32
}

pub unsafe fn GetInternalField_ApiNumberChecker_isize(wrapper: *mut Object, tag: u16) -> *mut ApiNumberChecker_isize {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag) as *mut ApiNumberChecker_isize
}

pub unsafe fn GetInternalField_ApiNumberChecker_u32(wrapper: *mut Object, tag: u16) -> *mut ApiNumberChecker_u32 {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag) as *mut ApiNumberChecker_u32
}

pub unsafe fn GetInternalField_ApiNumberChecker_usize(wrapper: *mut Object, tag: u16) -> *mut ApiNumberChecker_usize {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag) as *mut ApiNumberChecker_usize
}

pub unsafe fn GetInternalField_ApiObjectChecker(wrapper: *mut Object, tag: u16) -> *mut ApiObjectChecker {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag) as *mut ApiObjectChecker
}

pub unsafe fn GetInternalField_EmbedderType(wrapper: *mut Object, tag: u16) -> *mut EmbedderType {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag) as *mut EmbedderType
}

pub unsafe fn GetInternalField_ReturnValueChecker_bool(wrapper: *mut Object, tag: u16) -> *mut ReturnValueChecker_bool {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag) as *mut ReturnValueChecker_bool
}

pub unsafe fn GetInternalField_ReturnValueChecker_f64(wrapper: *mut Object, tag: u16) -> *mut ReturnValueChecker_f64 {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag) as *mut ReturnValueChecker_f64
}

pub unsafe fn GetInternalField_ReturnValueChecker_f32(wrapper: *mut Object, tag: u16) -> *mut ReturnValueChecker_f32 {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag) as *mut ReturnValueChecker_f32
}

pub unsafe fn GetInternalField_ReturnValueChecker_i32(wrapper: *mut Object, tag: u16) -> *mut ReturnValueChecker_i32 {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag) as *mut ReturnValueChecker_i32
}

pub unsafe fn GetInternalField_ReturnValueChecker_u32(wrapper: *mut Object, tag: u16) -> *mut ReturnValueChecker_u32 {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag) as *mut ReturnValueChecker_u32
}

pub unsafe fn GetInternalField_ThrowInReentrantJSChecker(
    wrapper: *mut Object,
    tag: u16,
) -> *mut ThrowInReentrantJSChecker {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag) as *mut ThrowInReentrantJSChecker
}

pub unsafe fn GetInternalField_UnexpectedObjectChecker(wrapper: *mut Object, tag: u16) -> *mut UnexpectedObjectChecker {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag) as *mut UnexpectedObjectChecker
}

pub unsafe fn GetInternalField_SeqOneByteStringChecker_bool_0(
    wrapper: *mut Object,
    tag: u16,
) -> *mut SeqOneByteStringChecker_bool_0 {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag)
        as *mut SeqOneByteStringChecker_bool_0
}

pub unsafe fn GetInternalField_SeqOneByteStringChecker_f64_0(
    wrapper: *mut Object,
    tag: u16,
) -> *mut SeqOneByteStringChecker_f64_0 {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag)
        as *mut SeqOneByteStringChecker_f64_0
}

pub unsafe fn GetInternalField_SeqOneByteStringChecker_f32_0(
    wrapper: *mut Object,
    tag: u16,
) -> *mut SeqOneByteStringChecker_f32_0 {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag)
        as *mut SeqOneByteStringChecker_f32_0
}

pub unsafe fn GetInternalField_SeqOneByteStringChecker_i32_0(
    wrapper: *mut Object,
    tag: u16,
) -> *mut SeqOneByteStringChecker_i32_0 {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag)
        as *mut SeqOneByteStringChecker_i32_0
}

pub unsafe fn GetInternalField_SeqOneByteStringChecker_isize_1(
    wrapper: *mut Object,
    tag: u16,
) -> *mut SeqOneByteStringChecker_isize_1 {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag)
        as *mut SeqOneByteStringChecker_isize_1
}

pub unsafe fn GetInternalField_SeqOneByteStringChecker_isize_0(
    wrapper: *mut Object,
    tag: u16,
) -> *mut SeqOneByteStringChecker_isize_0 {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag)
        as *mut SeqOneByteStringChecker_isize_0
}

pub unsafe fn GetInternalField_SeqOneByteStringChecker_u32_0(
    wrapper: *mut Object,
    tag: u16,
) -> *mut SeqOneByteStringChecker_u32_0 {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag)
        as *mut SeqOneByteStringChecker_u32_0
}

pub unsafe fn GetInternalField_SeqOneByteStringChecker_usize_1(
    wrapper: *mut Object,
    tag: u16,
) -> *mut SeqOneByteStringChecker_usize_1 {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag)
        as *mut SeqOneByteStringChecker_usize_1
}

pub unsafe fn GetInternalField_SeqOneByteStringChecker_usize_0(
    wrapper: *mut Object,
    tag: u16,
) -> *mut SeqOneByteStringChecker_usize_0 {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag)
        as *mut SeqOneByteStringChecker_usize_0
}

pub unsafe fn GetInternalField_5d3c(wrapper: *mut Object, tag: u16) -> *mut SeqOneByteStringChecker_void_ptr_0 {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag)
        as *mut SeqOneByteStringChecker_void_ptr_0
}

pub unsafe fn GetInternalField_SeqOneByteStringChecker_void_0(
    wrapper: *mut Object,
    tag: u16,
) -> *mut SeqOneByteStringChecker_void_0 {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag)
        as *mut SeqOneByteStringChecker_void_0
}

pub unsafe fn GetInternalField_FastApiReceiver(wrapper: *mut Object, tag: u16) -> *mut FastApiReceiver {
    Object::GetAlignedPointerFromInternalField(wrapper, kV8WrapperObjectIndex, tag) as *mut FastApiReceiver
}
