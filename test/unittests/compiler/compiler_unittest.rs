// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/compiler-unittest.cc

use crate::include::v8_context::{Context_Scope, ExtensionConfiguration};
use crate::include::v8_debug::{StackFrame, StackTrace};
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, Local_Context, Local_Data, Local_Function, Local_Int32, Local_Object, Local_StackFrame,
    Local_StackTrace, Local_String_, Local_Value, MaybeLocal_Function, MaybeLocal_Int32, MaybeLocal_ObjectTemplate,
    MaybeLocal_String_, MaybeLocal_Value, v8_Local_Script_c65f6, v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_maybe::{Just_ShouldThrow_148, Maybe_bool, Maybe_f64, Maybe_i32};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_primitive::{Int32, Integer, Number, String__Utf8Value};
use crate::include::v8_profiler::{CpuProfiler, kLazyLogging, kStandardNaming};
use crate::include::v8_script::{
    ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_CompilationDetails, ScriptCompiler_ConsumeCodeCacheTask,
    ScriptCompiler_ExternalSourceStream, ScriptCompiler_Source, ScriptCompiler_StreamedSource, script_type,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_statistics::HeapStatistics;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__vector::vector::vector_usize;
use crate::lib::span::span_i8;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::{RegisterExtension, Utils};
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::strings::SNPrintF;
use crate::src::base::vector::{
    Vector_const_DirectHandle_Object,
    base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69,
};
use crate::src::codegen::background_merge_task::BackgroundMergeTask;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::codegen::compiler::{BackgroundCompileTask, Compiler, ScriptStreamingData};
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::assert_scope::DisallowCompilation;
use crate::src::common::globals::{
    NOT_NATIVES_CODE, allocation_type, concurrency_mode, kDontThrow, kRelaxedLoad, script_event_type, store_origin,
};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::base::logging::{CmpEQImpl_62a1, CmpEQImpl_deaa};
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_BackgroundCompileTask, unique_ptr_Extension, unique_ptr_ExternalSourceStream,
    unique_ptr_ExternalSourceStreamBase, unique_ptr_ScriptStreamingTask,
};
use crate::src::copies::lib::initializer_list::initializer_list_bool;
use crate::src::execution::execution::Execution;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::{FlagValue_bool, FlagValue_const_i8_ptr, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_Context, DirectHandle_FeedbackVector, DirectHandle_JSAny, DirectHandle_JSFunction,
    DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Object, DirectHandle_Script,
    DirectHandle_SharedFunctionInfo, DirectHandle_String_, DirectHandle_Union_String__Undefined, Handle_JSFunction,
    Handle_Script, Handle_String_, direct_handle_Object, direct_handle_WeakFixedArray,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_Script;
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::maglev::maglev_concurrent_dispatcher::MaglevConcurrentDispatcher;
use crate::src::objects::casting::{
    Cast_JSFunction_JSReceiver_Handle, Cast_JSFunction_Object_DirectHandle, Cast_JSFunction_Object_Handle,
    Cast_JSFunction_Object_Tagged, Cast_JSFunction_d281, Cast_Script_HeapObject_Tagged,
};
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::TaggedArrayBase_WeakFixedArray_MaybeObject;
use crate::src::objects::heap_object::{
    IsJSFunction, IsJSFunction_Tagged_HeapObject, IsSharedFunctionInfo_Tagged_HeapObject,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    MakeWeak_SharedFunctionInfo, Tagged_HeapObject, Tagged_JSFunction, Tagged_JSObject, Tagged_Object,
};
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::memcopy::MemCopy;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::test_::common::flag_utils::FlagScope_bool;
use crate::test_::shared::copies::lib::array::array_i8_512;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_0836_712_50836, __Cr_make_unique_46c6_712_846c6, __Cr_make_unique_6c06_712_86c06,
    __Cr_make_unique_6ec5_712_26ec5, __Cr_make_unique_a288_712_8a288, __Cr_make_unique_a8f9_712_da8f9,
    __Cr_make_unique_b9d8_712_fb9d8, __Cr_make_unique_be8c_712_5be8c, __Cr_unique_ptr_59aa_159aa, make_unique_071d,
    make_unique_17d5, make_unique_1aff, make_unique_25a8, make_unique_4c7e, make_unique_5476, make_unique_59b1,
    make_unique_6432, make_unique_6891, make_unique_79db, make_unique_854d, make_unique_8601, make_unique_8a7b,
    make_unique_939c, make_unique_9711, make_unique_DummySourceStream_i8_ptr_ref_0, make_unique_PrintExtension_0,
    make_unique_a0b3, make_unique_c68a, make_unique_c777, make_unique_d1a0, make_unique_e69c, make_unique_eea1,
    make_unique_f063, make_unique_fa34, unique_ptr_0056, unique_ptr_063c, unique_ptr_0f48, unique_ptr_1127,
    unique_ptr_1d26, unique_ptr_1e67, unique_ptr_2635, unique_ptr_2870, unique_ptr_554c, unique_ptr_5d29,
    unique_ptr_6c43, unique_ptr_878a, unique_ptr_9977, unique_ptr_9b17, unique_ptr_afc0, unique_ptr_b4ab,
    unique_ptr_b79f, unique_ptr_ba04, unique_ptr_bfb8, unique_ptr_c974, unique_ptr_e007, unique_ptr_e254,
    unique_ptr_e467, unique_ptr_e90f, unique_ptr_e9e0, unique_ptr_efcb, unique_ptr_f558, unique_ptr_f700,
    unique_ptr_fc47,
};
use crate::test_::unittests::copies::lib::array::array_i8_1016;
use crate::test_::unittests::copies::src::base::logging::CmpNEImpl_6cc9;
use crate::test_::unittests::copies::src::objects::casting::Is_Undefined_MaybeObject;
use crate::test_::unittests::copies::test_::common::flag_utils::FlagScope_const_i8_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGT_i32_i32, CmpHelperLE_usize_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_CompilerTestWithPrintExtension, GetTypeId_TestWithContext, GetTypeId_TestWithNativeContext,
    SuiteApiResolver_CompilerTestWithPrintExtension, SuiteApiResolver_TestWithContext,
    SuiteApiResolver_TestWithNativeContext,
};
use crate::test_::unittests::heap::heap_utils::ManualGCScope;
use crate::test_::unittests::test_utils::{
    PrintExtension_kName, StreamerThread, TestWithContext, TestWithNativeContext, v8_TestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub unsafe fn GetGlobalProperty(name: *const i8) -> DirectHandle_Object {
    let isolate = Isolate::GetCurrent() as *mut crate::src::execution::isolate::Isolate;
    DirectHandle_Object::new_Object(
        JSReceiver::GetProperty(
            isolate,
            DirectHandle_JSReceiver::new_JSGlobalObject(crate::src::execution::isolate::Isolate::global_object(
                isolate,
            )),
            name,
        )
        .ToHandleChecked(),
    )
}

pub unsafe fn SetGlobalProperty(name: *const i8, value: Tagged_Object) {
    let isolate = Isolate::GetCurrent() as *mut crate::src::execution::isolate::Isolate;
    let object = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(value, isolate);
    let internalized_name = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        crate::src::execution::isolate::Isolate::factory(isolate),
        string_view::__Cr_new_i8_ptr_1bb49(name),
    ));
    let global = DirectHandle_JSObject::new_Tagged_JSObject(
        Tagged_JSObject::new_JSGlobalObject(Context::global_object(
            crate::src::execution::isolate::Isolate::context(isolate).op_arrow(),
        )),
        isolate,
    );
    Runtime::SetObjectProperty(
        isolate,
        DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(global),
        DirectHandle_Object::new_String__DirectHandle_String_(internalized_name),
        object,
        store_origin::kMaybeKeyed,
        Just_ShouldThrow_148(kDontThrow),
    )
    .Check();
}

pub unsafe fn Compile(source: *const i8) -> DirectHandle_JSFunction {
    let isolate = Isolate::GetCurrent() as *mut crate::src::execution::isolate::Isolate;
    let source_code: Handle_String_ = Factory::NewStringFromUtf8(
        crate::src::execution::isolate::Isolate::factory(isolate),
        string_view::__Cr_new_i8_ptr_1bb49(source),
        allocation_type::kYoung,
    )
    .ToHandleChecked();
    let mut compilation_details = ScriptCompiler_CompilationDetails::new();
    let shared: DirectHandle_SharedFunctionInfo = Compiler::GetSharedFunctionInfoForScript(
        isolate,
        source_code,
        &ScriptDetails::new(),
        ScriptCompiler::kNoCompileOptions,
        ScriptCompiler::kNoCacheNoReason,
        NOT_NATIVES_CODE,
        &raw mut compilation_details,
    )
    .ToHandleChecked();
    {
        let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
        Factory_JSFunctionBuilder::ctor(
            &raw mut t_1,
            isolate,
            shared,
            DirectHandle_Context::new_NativeContext(crate::src::execution::isolate::Isolate::native_context(isolate)),
        );
        DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(&raw mut t_1))
    }
}

pub unsafe fn Inc(isolate: *mut crate::src::execution::isolate::Isolate, x: i32) -> f64 {
    let source: *const i8 = c"result = %d + 1;".as_ptr();
    rt::large!(buffer, array_i8_512);
    SNPrintF(span_i8::new_i8_512(buffer), source, rt::va!(x));
    let fun = Compile(array_i8_512::data(buffer));
    if fun.is_null() {
        return -1.0;
    }
    let global = DirectHandle_JSObject::new_Tagged_JSObject(
        Tagged_JSObject::new_JSGlobalObject(Context::global_object(
            crate::src::execution::isolate::Isolate::context(isolate).op_arrow(),
        )),
        isolate,
    );
    Execution::CallScript(
        isolate,
        fun,
        DirectHandle_Object::new_JSObject_DirectHandle_JSObject(global),
        DirectHandle_Object::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
            crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase_Factory,
        )),
    )
    .Check();
    Object::NumberValue_Tagged_Object(GetGlobalProperty(c"result".as_ptr()).op_deref())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_Inc_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_Inc_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_Inc_Test),
    pub delete: unsafe fn(*mut CompilerTest_Inc_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_Inc_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_Inc_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_Inc_Test),
    pub Setup: unsafe fn(*mut CompilerTest_Inc_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_Inc_Test_VTABLE: rt::Const<(rt::VTable<CompilerTest_Inc_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompilerTest_Inc_Test_vtable {
            destroy: CompilerTest_Inc_Test::dtor,
            delete: |p0| unsafe {
                CompilerTest_Inc_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CompilerTest_Inc_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CompilerTest_Inc_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = &raw const CompilerTest_Inc_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"4.0".as_ptr(),
                c"Inc(i_isolate(), 3)".as_ptr(),
                &4.0,
                &Inc(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), 3),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        92,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static CompilerTest_Inc_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_Inc_Test_test_info_() {
    *CompilerTest_Inc_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f558);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Inc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    90,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                90,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                90,
            ),
            unique_ptr_f558::release({
                *t_4.p() = __Cr_make_unique_a288_712_8a288();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_Inc_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub unsafe fn Add(isolate: *mut crate::src::execution::isolate::Isolate, x: i32, y: i32) -> f64 {
    let fun = Compile(c"result = x + y;".as_ptr());
    if fun.is_null() {
        return -1.0;
    }
    SetGlobalProperty(c"x".as_ptr(), Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(x).base));
    SetGlobalProperty(c"y".as_ptr(), Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(y).base));
    let global = DirectHandle_JSObject::new_Tagged_JSObject(
        Tagged_JSObject::new_JSGlobalObject(Context::global_object(
            crate::src::execution::isolate::Isolate::context(isolate).op_arrow(),
        )),
        isolate,
    );
    Execution::CallScript(
        isolate,
        fun,
        DirectHandle_Object::new_JSObject_DirectHandle_JSObject(global),
        DirectHandle_Object::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
            crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase_Factory,
        )),
    )
    .Check();
    Object::NumberValue_Tagged_Object(GetGlobalProperty(c"result".as_ptr()).op_deref())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_Add_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_Add_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_Add_Test),
    pub delete: unsafe fn(*mut CompilerTest_Add_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_Add_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_Add_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_Add_Test),
    pub Setup: unsafe fn(*mut CompilerTest_Add_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_Add_Test_VTABLE: rt::Const<(rt::VTable<CompilerTest_Add_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompilerTest_Add_Test_vtable {
            destroy: CompilerTest_Add_Test::dtor,
            delete: |p0| unsafe {
                CompilerTest_Add_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CompilerTest_Add_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CompilerTest_Add_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = &raw const CompilerTest_Add_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"5.0".as_ptr(),
                c"Add(i_isolate(), 2, 3)".as_ptr(),
                &5.0,
                &Add(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), 2, 3),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static CompilerTest_Add_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_Add_Test_test_info_() {
    *CompilerTest_Add_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b79f);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Add".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    108,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                108,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                108,
            ),
            unique_ptr_b79f::release({
                *t_4.p() = make_unique_a0b3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_Add_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub unsafe fn Abs(isolate: *mut crate::src::execution::isolate::Isolate, x: i32) -> f64 {
    let fun = Compile(c"if (x < 0) result = -x; else result = x;".as_ptr());
    if fun.is_null() {
        return -1.0;
    }
    SetGlobalProperty(c"x".as_ptr(), Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(x).base));
    let global = DirectHandle_JSObject::new_Tagged_JSObject(
        Tagged_JSObject::new_JSGlobalObject(Context::global_object(
            crate::src::execution::isolate::Isolate::context(isolate).op_arrow(),
        )),
        isolate,
    );
    Execution::CallScript(
        isolate,
        fun,
        DirectHandle_Object::new_JSObject_DirectHandle_JSObject(global),
        DirectHandle_Object::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
            crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase_Factory,
        )),
    )
    .Check();
    Object::NumberValue_Tagged_Object(GetGlobalProperty(c"result".as_ptr()).op_deref())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_Abs_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_Abs_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_Abs_Test),
    pub delete: unsafe fn(*mut CompilerTest_Abs_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_Abs_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_Abs_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_Abs_Test),
    pub Setup: unsafe fn(*mut CompilerTest_Abs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_Abs_Test_VTABLE: rt::Const<(rt::VTable<CompilerTest_Abs_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompilerTest_Abs_Test_vtable {
            destroy: CompilerTest_Abs_Test::dtor,
            delete: |p0| unsafe {
                CompilerTest_Abs_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CompilerTest_Abs_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CompilerTest_Abs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = &raw const CompilerTest_Abs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"3.0".as_ptr(),
                c"Abs(i_isolate(), -3)".as_ptr(),
                &3.0,
                &Abs(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), -3),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static CompilerTest_Abs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_Abs_Test_test_info_() {
    *CompilerTest_Abs_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2635);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Abs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                126,
            ),
            unique_ptr_2635::release({
                *t_4.p() = make_unique_939c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_Abs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub unsafe fn Sum(isolate: *mut crate::src::execution::isolate::Isolate, n: i32) -> f64 {
    let fun = Compile(c"s = 0; while (n > 0) { s += n; n -= 1; }; result = s;".as_ptr());
    if fun.is_null() {
        return -1.0;
    }
    SetGlobalProperty(c"n".as_ptr(), Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(n).base));
    let global = DirectHandle_JSObject::new_Tagged_JSObject(
        Tagged_JSObject::new_JSGlobalObject(Context::global_object(
            crate::src::execution::isolate::Isolate::context(isolate).op_arrow(),
        )),
        isolate,
    );
    Execution::CallScript(
        isolate,
        fun,
        DirectHandle_Object::new_JSObject_DirectHandle_JSObject(global),
        DirectHandle_Object::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
            crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase_Factory,
        )),
    )
    .Check();
    Object::NumberValue_Tagged_Object(GetGlobalProperty(c"result".as_ptr()).op_deref())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_Sum_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_Sum_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_Sum_Test),
    pub delete: unsafe fn(*mut CompilerTest_Sum_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_Sum_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_Sum_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_Sum_Test),
    pub Setup: unsafe fn(*mut CompilerTest_Sum_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_Sum_Test_VTABLE: rt::Const<(rt::VTable<CompilerTest_Sum_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompilerTest_Sum_Test_vtable {
            destroy: CompilerTest_Sum_Test::dtor,
            delete: |p0| unsafe {
                CompilerTest_Sum_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CompilerTest_Sum_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CompilerTest_Sum_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = &raw const CompilerTest_Sum_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"5050.0".as_ptr(),
                c"Sum(i_isolate(), 100)".as_ptr(),
                &5050.0,
                &Sum(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), 100),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static CompilerTest_Sum_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_Sum_Test_test_info_() {
    *CompilerTest_Sum_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9977);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Sum".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    144,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                144,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                144,
            ),
            unique_ptr_9977::release({
                *t_4.p() = make_unique_e69c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_Sum_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestWithPrintExtension {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestWithPrintExtension_vtable {
    pub destroy: unsafe fn(*mut CompilerTestWithPrintExtension),
    pub delete: unsafe fn(*mut CompilerTestWithPrintExtension),
    pub SetUp: unsafe fn(*mut CompilerTestWithPrintExtension),
    pub TearDown: unsafe fn(*mut CompilerTestWithPrintExtension),
    pub TestBody: unsafe fn(*mut CompilerTestWithPrintExtension),
    pub Setup: unsafe fn(*mut CompilerTestWithPrintExtension) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTestWithPrintExtension_VTABLE: rt::Const<(rt::VTable<CompilerTestWithPrintExtension_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompilerTestWithPrintExtension_vtable {
            destroy: CompilerTestWithPrintExtension::dtor,
            delete: |p0| unsafe {
                CompilerTestWithPrintExtension::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CompilerTestWithPrintExtension {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTestWithPrintExtension_VTABLE.0.0.slots as *const rt::Table;
        RegisterExtension(unique_ptr_Extension::new_PrintExtension_ef46(
            &mut rt::scoped(make_unique_PrintExtension_0()).0,
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestWithPrintExtension_Print_Test {
    pub base: CompilerTestWithPrintExtension,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestWithPrintExtension_Print_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTestWithPrintExtension_Print_Test),
    pub delete: unsafe fn(*mut CompilerTestWithPrintExtension_Print_Test),
    pub SetUp: unsafe fn(*mut CompilerTestWithPrintExtension_Print_Test),
    pub TearDown: unsafe fn(*mut CompilerTestWithPrintExtension_Print_Test),
    pub TestBody: unsafe fn(*mut CompilerTestWithPrintExtension_Print_Test),
    pub Setup: unsafe fn(*mut CompilerTestWithPrintExtension_Print_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTestWithPrintExtension_Print_Test_VTABLE: rt::Const<(
    rt::VTable<CompilerTestWithPrintExtension_Print_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTestWithPrintExtension_Print_Test_vtable {
        destroy: CompilerTestWithPrintExtension_Print_Test::dtor,
        delete: |p0| unsafe {
            CompilerTestWithPrintExtension_Print_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTestWithPrintExtension_Print_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTestWithPrintExtension_Print_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompilerTestWithPrintExtension::ctor(this as *mut CompilerTestWithPrintExtension);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTestWithPrintExtension_Print_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut extension_names: [*const i8; 1] = [*PrintExtension_kName.p()];
        let mut config = ExtensionConfiguration::new_i32(1, &raw mut extension_names as *mut *const i8);
        let context = crate::include::v8_context::Context::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut config,
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        let source: *const i8 = c"for (n = 0; n < 100; ++n) print(n, 1, 2);".as_ptr();
        let fun = Compile(source);
        if fun.is_null() {
            return;
        }
        let global = DirectHandle_JSObject::new_Tagged_JSObject(
            Tagged_JSObject::new_JSGlobalObject(Context::global_object(
                crate::src::execution::isolate::Isolate::context(v8_TestWithIsolate::i_isolate(
                    this as *const v8_TestWithIsolate,
                ))
                .op_arrow(),
            )),
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
        );
        Execution::CallScript(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            fun,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(global),
            DirectHandle_Object::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                crate::src::execution::isolate::Isolate::factory(v8_TestWithIsolate::i_isolate(
                    this as *const v8_TestWithIsolate,
                )) as *mut FactoryBase_Factory,
            )),
        )
        .Check();
    }
}

pub static CompilerTestWithPrintExtension_Print_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTestWithPrintExtension_Print_Test_test_info_() {
    *CompilerTestWithPrintExtension_Print_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bfb8);
        string::ctor_0(t_1.p(), c"CompilerTestWithPrintExtension".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Print".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    156,
                );
                t_2.live()
            },
            GetTypeId_CompilerTestWithPrintExtension(),
            SuiteApiResolver_CompilerTestWithPrintExtension::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                156,
            ),
            SuiteApiResolver_CompilerTestWithPrintExtension::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                156,
            ),
            unique_ptr_bfb8::release({
                *t_4.p() = make_unique_25a8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestWithPrintExtension_Print_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CompilerTestWithPrintExtension::dtor(this as *mut CompilerTestWithPrintExtension);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_Stuff_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_Stuff_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_Stuff_Test),
    pub delete: unsafe fn(*mut CompilerTest_Stuff_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_Stuff_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_Stuff_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_Stuff_Test),
    pub Setup: unsafe fn(*mut CompilerTest_Stuff_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_Stuff_Test_VTABLE: rt::Const<(rt::VTable<CompilerTest_Stuff_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompilerTest_Stuff_Test_vtable {
            destroy: CompilerTest_Stuff_Test::dtor,
            delete: |p0| unsafe {
                CompilerTest_Stuff_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CompilerTest_Stuff_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CompilerTest_Stuff_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = &raw const CompilerTest_Stuff_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let source: *const i8 = c"r = 0;\na = new Object;\nif (a == a) r+=1;\nif (a != new Object()) r+=2;\na.x = 42;\nif (a.x == 42) r+=4;\nfunction foo() { var x = 87; return x; }\nif (foo() == 87) r+=8;\nfunction bar() { var x; x = 99; return x; }\nif (bar() == 99) r+=16;\nfunction baz() { var x = 1, y, z = 2; y = 3; return x + y + z; }\nif (baz() == 6) r+=32;\nfunction Cons0() { this.x = 42; this.y = 87; }\nif (new Cons0().x == 42) r+=64;\nif (new Cons0().y == 87) r+=128;\nfunction Cons2(x, y) { this.sum = x + y; }\nif (new Cons2(3,4).sum == 7) r+=256;".as_ptr();
        let fun = Compile(source);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!fun.is_null()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        196,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!fun.is_null()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let global = DirectHandle_JSObject::new_Tagged_JSObject(
            Tagged_JSObject::new_JSGlobalObject(Context::global_object(
                crate::src::execution::isolate::Isolate::context(v8_TestWithIsolate::i_isolate(
                    this as *const v8_TestWithIsolate,
                ))
                .op_arrow(),
            )),
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
        );
        Execution::CallScript(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            fun,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(global),
            DirectHandle_Object::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                crate::src::execution::isolate::Isolate::factory(v8_TestWithIsolate::i_isolate(
                    this as *const v8_TestWithIsolate,
                )) as *mut FactoryBase_Factory,
            )),
        )
        .Check();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"511.0".as_ptr(),
                c"Object::NumberValue(*GetGlobalProperty(\"r\"))".as_ptr(),
                &511.0,
                &Object::NumberValue_Tagged_Object(GetGlobalProperty(c"r".as_ptr()).op_deref()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static CompilerTest_Stuff_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_Stuff_Test_test_info_() {
    *CompilerTest_Stuff_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b4ab);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Stuff".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    174,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                174,
            ),
            unique_ptr_b4ab::release({
                *t_4.p() = make_unique_6891();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_Stuff_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_UncaughtThrow_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_UncaughtThrow_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_UncaughtThrow_Test),
    pub delete: unsafe fn(*mut CompilerTest_UncaughtThrow_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_UncaughtThrow_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_UncaughtThrow_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_UncaughtThrow_Test),
    pub Setup: unsafe fn(*mut CompilerTest_UncaughtThrow_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_UncaughtThrow_Test_VTABLE: rt::Const<(rt::VTable<CompilerTest_UncaughtThrow_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompilerTest_UncaughtThrow_Test_vtable {
            destroy: CompilerTest_UncaughtThrow_Test::dtor,
            delete: |p0| unsafe {
                CompilerTest_UncaughtThrow_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CompilerTest_UncaughtThrow_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CompilerTest_UncaughtThrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_UncaughtThrow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let source: *const i8 = c"throw 42;".as_ptr();
        let fun = Compile(source);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!fun.is_null()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        210,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!fun.is_null()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let global = DirectHandle_JSObject::new_Tagged_JSObject(
            Tagged_JSObject::new_JSGlobalObject(Context::global_object(
                crate::src::execution::isolate::Isolate::context(isolate).op_arrow(),
            )),
            isolate,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    Execution::CallScript(
                        isolate,
                        fun,
                        DirectHandle_Object::new_JSObject_DirectHandle_JSObject(global),
                        DirectHandle_Object::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                            crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        )),
                    )
                    .base
                    .is_null(),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        215,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_8.p(), &raw const gtest_are_.assertion_result, c"Execution::CallScript(isolate, fun, global, isolate->factory()->empty_fixed_array()) .is_null()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"42.0".as_ptr(),
                c"Object::NumberValue(isolate->exception())".as_ptr(),
                &42.0,
                &Object::NumberValue_Tagged_Object(crate::src::execution::isolate::Isolate::exception(isolate)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        216,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static CompilerTest_UncaughtThrow_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_UncaughtThrow_Test_test_info_() {
    *CompilerTest_UncaughtThrow_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5d29);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UncaughtThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                205,
            ),
            unique_ptr_5d29::release({
                *t_4.p() = make_unique_eea1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_UncaughtThrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestWithPrintExtension_C2JSFrames_Test {
    pub base: CompilerTestWithPrintExtension,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestWithPrintExtension_C2JSFrames_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTestWithPrintExtension_C2JSFrames_Test),
    pub delete: unsafe fn(*mut CompilerTestWithPrintExtension_C2JSFrames_Test),
    pub SetUp: unsafe fn(*mut CompilerTestWithPrintExtension_C2JSFrames_Test),
    pub TearDown: unsafe fn(*mut CompilerTestWithPrintExtension_C2JSFrames_Test),
    pub TestBody: unsafe fn(*mut CompilerTestWithPrintExtension_C2JSFrames_Test),
    pub Setup:
        unsafe fn(*mut CompilerTestWithPrintExtension_C2JSFrames_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTestWithPrintExtension_C2JSFrames_Test_VTABLE: rt::Const<(
    rt::VTable<CompilerTestWithPrintExtension_C2JSFrames_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTestWithPrintExtension_C2JSFrames_Test_vtable {
        destroy: CompilerTestWithPrintExtension_C2JSFrames_Test::dtor,
        delete: |p0| unsafe {
            CompilerTestWithPrintExtension_C2JSFrames_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTestWithPrintExtension_C2JSFrames_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTestWithPrintExtension_C2JSFrames_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompilerTestWithPrintExtension::ctor(this as *mut CompilerTestWithPrintExtension);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTestWithPrintExtension_C2JSFrames_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).expose_gc, true);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut extension_names: [*const i8; 2] = [c"v8/gc".as_ptr(), *PrintExtension_kName.p()];
        let mut config = ExtensionConfiguration::new_i32(2, &raw mut extension_names as *mut *const i8);
        let context = crate::include::v8_context::Context::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut config,
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        let source: *const i8 = c"function foo(a) { gc(), print(a); }".as_ptr();
        let fun0 = Compile(source);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!fun0.is_null()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        236,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!fun0.is_null()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        // Run the generated code to populate the global object with 'foo'.
        let global = DirectHandle_JSObject::new_Tagged_JSObject(
            Tagged_JSObject::new_JSGlobalObject(Context::global_object(
                crate::src::execution::isolate::Isolate::context(isolate).op_arrow(),
            )),
            isolate,
        );
        Execution::CallScript(
            isolate,
            fun0,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(global),
            DirectHandle_Object::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
        )
        .Check();
        let fun1 = DirectHandle_Object::new_Object(
            JSReceiver::GetProperty(
                isolate,
                DirectHandle_JSReceiver::new_JSGlobalObject(crate::src::execution::isolate::Isolate::global_object(
                    isolate,
                )),
                c"foo".as_ptr(),
            )
            .ToHandleChecked(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsJSFunction(fun1.op_deref())),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        248,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsJSFunction(*fun1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let mut args: [DirectHandle_Object; 1] =
            [DirectHandle_Object::new_InternalizedString(FactoryBase_Factory::InternalizeString(
                crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase_Factory,
                string_view { __data_: c"hello".as_ptr(), __size_: 5 },
            ))];
        Execution::Call(
            isolate,
            DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(Cast_JSFunction_Object_DirectHandle(
                fun1,
                SourceLocation::CurrentIfDebug(),
            )),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(global),
            base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(&raw mut args)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        )
        .Check();
    }
}

pub static CompilerTestWithPrintExtension_C2JSFrames_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTestWithPrintExtension_C2JSFrames_Test_test_info_() {
    *CompilerTestWithPrintExtension_C2JSFrames_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e90f);
        string::ctor_0(t_1.p(), c"CompilerTestWithPrintExtension".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"C2JSFrames".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    225,
                );
                t_2.live()
            },
            GetTypeId_CompilerTestWithPrintExtension(),
            SuiteApiResolver_CompilerTestWithPrintExtension::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver_CompilerTestWithPrintExtension::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                225,
            ),
            unique_ptr_e90f::release({
                *t_4.p() = make_unique_854d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestWithPrintExtension_C2JSFrames_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CompilerTestWithPrintExtension::dtor(this as *mut CompilerTestWithPrintExtension);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_Regression236_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_Regression236_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_Regression236_Test),
    pub delete: unsafe fn(*mut CompilerTest_Regression236_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_Regression236_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_Regression236_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_Regression236_Test),
    pub Setup: unsafe fn(*mut CompilerTest_Regression236_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_Regression236_Test_VTABLE: rt::Const<(rt::VTable<CompilerTest_Regression236_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompilerTest_Regression236_Test_vtable {
            destroy: CompilerTest_Regression236_Test::dtor,
            delete: |p0| unsafe {
                CompilerTest_Regression236_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CompilerTest_Regression236_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CompilerTest_Regression236_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_Regression236_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = crate::src::execution::isolate::Isolate::factory(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let script = DirectHandle_Script::new_Script(FactoryBase_Factory::NewScript(
            factory as *mut FactoryBase_Factory,
            DirectHandle_Union_String__Undefined::new_Undefined(FactoryBase_Factory::undefined_value(
                factory as *mut FactoryBase_Factory,
            )),
            script_event_type::kCreate,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Script::GetLineNumber(script, 0)".as_ptr(),
                &-1,
                &Script::GetLineNumber_DirectHandle_Script(script, 0),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Script::GetLineNumber(script, 100)".as_ptr(),
                &-1,
                &Script::GetLineNumber_DirectHandle_Script(script, 100),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        264,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Script::GetLineNumber(script, -1)".as_ptr(),
                &-1,
                &Script::GetLineNumber_DirectHandle_Script(script, -1),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        265,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static CompilerTest_Regression236_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_Regression236_Test_test_info_() {
    *CompilerTest_Regression236_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fc47);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regression236".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    258,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                258,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                258,
            ),
            unique_ptr_fc47::release({
                *t_4.p() = __Cr_make_unique_6c06_712_86c06();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_Regression236_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_GetScriptLineNumber_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_GetScriptLineNumber_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_GetScriptLineNumber_Test),
    pub delete: unsafe fn(*mut CompilerTest_GetScriptLineNumber_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_GetScriptLineNumber_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_GetScriptLineNumber_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_GetScriptLineNumber_Test),
    pub Setup: unsafe fn(*mut CompilerTest_GetScriptLineNumber_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_GetScriptLineNumber_Test_VTABLE: rt::Const<(
    rt::VTable<CompilerTest_GetScriptLineNumber_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTest_GetScriptLineNumber_Test_vtable {
        destroy: CompilerTest_GetScriptLineNumber_Test::dtor,
        delete: |p0| unsafe {
            CompilerTest_GetScriptLineNumber_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTest_GetScriptLineNumber_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTest_GetScriptLineNumber_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_GetScriptLineNumber_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut origin = rt::room!(ScriptOrigin);
        ScriptOrigin::ctor(
            &raw mut origin,
            Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"test".as_ptr())),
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
        let max_rows: i32 = 1000;
        let buffer_size: i32 = max_rows.wrapping_add(size_of::<[i8; 16]>() as i32);
        rt::large!(buffer, array_i8_1016);
        rt::memset_inline(
            array_i8_1016::data(buffer) as *mut rt::c_void,
            b'\n' as i32,
            buffer_size.wrapping_sub(1) as usize,
        );
        *array_i8_1016::op_index(buffer, buffer_size.wrapping_sub(1) as usize) = 0;
        let mut i: i32 = 0;
        while i < max_rows {
            if i > 0 {
                *array_i8_1016::op_index(buffer, i.wrapping_sub(1) as usize) = b'\n' as i8;
            }
            MemCopy(
                array_i8_1016::op_index(buffer, i as usize) as *mut rt::c_void,
                CompilerTest_GetScriptLineNumber_Test_TestBody_function_f.p() as *const rt::c_void,
                size_of::<[i8; 16]>() - 1,
            );
            let script_body =
                v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, array_i8_1016::data(buffer));
            MaybeLocal_Value::ToLocalChecked(&mut crate::include::v8_script::Script::Run(
                v8_Local_Script_c65f6::op_arrow(&v8_MaybeLocal_Script_d6e5f::ToLocalChecked(
                    &mut crate::include::v8_script::Script::Compile(
                        TestWithContext::context(this as *const TestWithContext),
                        script_body,
                        &raw mut origin,
                    ),
                )),
                TestWithContext::context(this as *const TestWithContext),
            ));
            let f = Local_Function::Cast_Value(MaybeLocal_Value::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                        &TestWithContext::context(this as *const TestWithContext),
                    ))),
                    TestWithContext::context(this as *const TestWithContext),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"f".as_ptr(),
                    )),
                ),
            ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"i".as_ptr(),
                    c"f->GetScriptLineNumber()".as_ptr(),
                    &raw const i,
                    &Function::GetScriptLineNumber(Local_Function::op_arrow(&raw const f)),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            288,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static CompilerTest_GetScriptLineNumber_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_GetScriptLineNumber_Test_test_info_() {
    *CompilerTest_GetScriptLineNumber_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0056);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetScriptLineNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    268,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                268,
            ),
            unique_ptr_0056::release({
                *t_4.p() = make_unique_d1a0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_GetScriptLineNumber_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub static CompilerTest_GetScriptLineNumber_Test_TestBody_function_f: rt::Const<[i8; 16]> =
    rt::Const::new(rt::chars(b"function f() {}"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_FeedbackVectorPreservedAcrossRecompiles_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_FeedbackVectorPreservedAcrossRecompiles_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_FeedbackVectorPreservedAcrossRecompiles_Test),
    pub delete: unsafe fn(*mut CompilerTest_FeedbackVectorPreservedAcrossRecompiles_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_FeedbackVectorPreservedAcrossRecompiles_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_FeedbackVectorPreservedAcrossRecompiles_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_FeedbackVectorPreservedAcrossRecompiles_Test),
    pub Setup: unsafe fn(
        *mut CompilerTest_FeedbackVectorPreservedAcrossRecompiles_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_FeedbackVectorPreservedAcrossRecompiles_Test_VTABLE: rt::Const<(
    rt::VTable<CompilerTest_FeedbackVectorPreservedAcrossRecompiles_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTest_FeedbackVectorPreservedAcrossRecompiles_Test_vtable {
        destroy: CompilerTest_FeedbackVectorPreservedAcrossRecompiles_Test::dtor,
        delete: |p0| unsafe {
            CompilerTest_FeedbackVectorPreservedAcrossRecompiles_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTest_FeedbackVectorPreservedAcrossRecompiles_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTest_FeedbackVectorPreservedAcrossRecompiles_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_FeedbackVectorPreservedAcrossRecompiles_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).turbofan.to_bool() {
            return;
        }
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        if !crate::src::execution::isolate::Isolate::use_optimizer(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        )) {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        // Make sure function f has a call that uses a type feedback slot.
        v8_TestWithIsolate::RunJS(
            this as *mut v8_TestWithIsolate,
            c"function fun() {};fun1 = fun;%PrepareFunctionForOptimization(f);function f(a) { a(); } f(fun1);".as_ptr(),
        );
        let f = Cast_JSFunction_d281(
            Utils::OpenDirectHandle_Function_ptr(
                Local_Function::op_deref(&Local_Function::Cast_Value(MaybeLocal_Value::ToLocalChecked(
                    &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                        Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                            &TestWithContext::context(this as *const TestWithContext),
                        ))),
                        TestWithContext::context(this as *const TestWithContext),
                        Local_Value::new_String_(v8_TestWithIsolate::NewString(
                            this as *mut v8_TestWithIsolate,
                            c"f".as_ptr(),
                        )),
                    ),
                ))),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // Verify that we gathered feedback.
        let feedback_vector = DirectHandle_FeedbackVector::new_Tagged_FeedbackVector(
            JSFunction::feedback_vector(f.op_arrow().op_arrow().op_arrow()),
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!FeedbackVector::is_empty(
                    feedback_vector.op_arrow().op_arrow().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        312,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!feedback_vector->is_empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let slot_for_a = FeedbackSlot::new_i32(0);
        let mut object = FeedbackVector::Get(feedback_vector.op_arrow().op_arrow().op_arrow(), slot_for_a);
        let mut heap_object = Tagged_HeapObject::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(object.base.GetHeapObjectIfWeak(&raw mut heap_object)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        317,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"object.GetHeapObjectIfWeak(&heap_object)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsJSFunction_Tagged_HeapObject(heap_object)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        318,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsJSFunction(heap_object)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        v8_TestWithIsolate::RunJS(
            this as *mut v8_TestWithIsolate,
            c"%OptimizeFunctionOnNextCall(f); f(fun1);".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(JSFunction::HasAttachedOptimizedCode(
                    f.op_arrow().op_arrow().op_arrow(),
                    IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        325,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"f->HasAttachedOptimizedCode(i_isolate())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        object =
            FeedbackVector::Get(JSFunction::feedback_vector(f.op_arrow().op_arrow().op_arrow()).op_arrow(), slot_for_a);
        let mut heap_object = Tagged_HeapObject::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(object.base.GetHeapObjectIfWeak(&raw mut heap_object)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        329,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"object.GetHeapObjectIfWeak(&heap_object)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsJSFunction_Tagged_HeapObject(heap_object)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        330,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsJSFunction(heap_object)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }
}

pub static CompilerTest_FeedbackVectorPreservedAcrossRecompiles_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CompilerTest_FeedbackVectorPreservedAcrossRecompiles_Test_test_info_() {
    *CompilerTest_FeedbackVectorPreservedAcrossRecompiles_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_efcb);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FeedbackVectorPreservedAcrossRecompiles".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    292,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                292,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                292,
            ),
            unique_ptr_efcb::release({
                *t_4.p() = make_unique_1aff();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_FeedbackVectorPreservedAcrossRecompiles_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_FeedbackVectorUnaffectedByScopeChanges_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_FeedbackVectorUnaffectedByScopeChanges_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_FeedbackVectorUnaffectedByScopeChanges_Test),
    pub delete: unsafe fn(*mut CompilerTest_FeedbackVectorUnaffectedByScopeChanges_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_FeedbackVectorUnaffectedByScopeChanges_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_FeedbackVectorUnaffectedByScopeChanges_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_FeedbackVectorUnaffectedByScopeChanges_Test),
    pub Setup: unsafe fn(
        *mut CompilerTest_FeedbackVectorUnaffectedByScopeChanges_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_FeedbackVectorUnaffectedByScopeChanges_Test_VTABLE: rt::Const<(
    rt::VTable<CompilerTest_FeedbackVectorUnaffectedByScopeChanges_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTest_FeedbackVectorUnaffectedByScopeChanges_Test_vtable {
        destroy: CompilerTest_FeedbackVectorUnaffectedByScopeChanges_Test::dtor,
        delete: |p0| unsafe {
            CompilerTest_FeedbackVectorUnaffectedByScopeChanges_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTest_FeedbackVectorUnaffectedByScopeChanges_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTest_FeedbackVectorUnaffectedByScopeChanges_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_FeedbackVectorUnaffectedByScopeChanges_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).lazy.to_bool() || (*v8_flags.p()).lite_mode.to_bool() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"function builder() {  call_target = function() { return 3; };  return (function() {    eval('');    return function() {      'use strict';      call_target();    }  })();}morphing_call = builder();".as_ptr());
        let f = Cast_JSFunction_d281(
            Utils::OpenDirectHandle_Function_ptr(
                Local_Function::op_deref(&Local_Function::Cast_Value(MaybeLocal_Value::ToLocalChecked(
                    &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                        Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                            &TestWithContext::context(this as *const TestWithContext),
                        ))),
                        TestWithContext::context(this as *const TestWithContext),
                        Local_Value::new_String_(v8_TestWithIsolate::NewString(
                            this as *mut v8_TestWithIsolate,
                            c"morphing_call".as_ptr(),
                        )),
                    ),
                ))),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!SharedFunctionInfo::is_compiled(
                    JSFunction::shared(f.op_arrow().op_arrow().op_arrow()).op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        362,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!f->shared()->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"morphing_call();".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    JSFunction::shared(f.op_arrow().op_arrow().op_arrow()).op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        367,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"f->shared()->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    JSFunction::has_feedback_vector(f.op_arrow().op_arrow().op_arrow())
                        || JSFunction::has_closure_feedback_cell_array(f.op_arrow().op_arrow().op_arrow()),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        368,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"f->has_feedback_vector() || f->has_closure_feedback_cell_array()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static CompilerTest_FeedbackVectorUnaffectedByScopeChanges_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CompilerTest_FeedbackVectorUnaffectedByScopeChanges_Test_test_info_() {
    *CompilerTest_FeedbackVectorUnaffectedByScopeChanges_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_554c);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FeedbackVectorUnaffectedByScopeChanges".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    334,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                334,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                334,
            ),
            unique_ptr_554c::release({
                *t_4.p() = make_unique_5476();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_FeedbackVectorUnaffectedByScopeChanges_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_OptimizedCodeSharing1_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_OptimizedCodeSharing1_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_OptimizedCodeSharing1_Test),
    pub delete: unsafe fn(*mut CompilerTest_OptimizedCodeSharing1_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_OptimizedCodeSharing1_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_OptimizedCodeSharing1_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_OptimizedCodeSharing1_Test),
    pub Setup: unsafe fn(*mut CompilerTest_OptimizedCodeSharing1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_OptimizedCodeSharing1_Test_VTABLE: rt::Const<(
    rt::VTable<CompilerTest_OptimizedCodeSharing1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTest_OptimizedCodeSharing1_Test_vtable {
        destroy: CompilerTest_OptimizedCodeSharing1_Test::dtor,
        delete: |p0| unsafe {
            CompilerTest_OptimizedCodeSharing1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTest_OptimizedCodeSharing1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTest_OptimizedCodeSharing1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_OptimizedCodeSharing1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).stress_compaction, false);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        for i in 0..3i32 {
            Maybe_bool::FromJust(&mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                    &TestWithContext::context(this as *const TestWithContext),
                ))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"x".as_ptr())),
                Local_Value::new_Integer(Integer::New(
                    v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                    i,
                )),
            ));
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"function MakeClosure() {  return function() { return x; };}var closure0 = MakeClosure();var closure1 = MakeClosure();%PrepareFunctionForOptimization(closure0);%DebugPrint(closure0());%OptimizeFunctionOnNextCall(closure0);%DebugPrint(closure0());closure1();var closure2 = MakeClosure(); closure2();".as_ptr());
            let fun1 = Cast_JSFunction_d281(
                Utils::OpenDirectHandle_Function_ptr(
                    Local_Function::op_deref(&Local_Function::Cast_Value(MaybeLocal_Value::ToLocalChecked(
                        &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                            Local_Object::op_arrow(&crate::include::v8_context::Context::Global(
                                Local_Context::op_arrow(&TestWithContext::context(this as *const TestWithContext)),
                            )),
                            TestWithContext::context(this as *const TestWithContext),
                            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                                this as *mut v8_TestWithIsolate,
                                c"closure1".as_ptr(),
                            )),
                        ),
                    ))),
                    false,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            let fun2 = Cast_JSFunction_d281(
                Utils::OpenDirectHandle_Function_ptr(
                    Local_Function::op_deref(&Local_Function::Cast_Value(MaybeLocal_Value::ToLocalChecked(
                        &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                            Local_Object::op_arrow(&crate::include::v8_context::Context::Global(
                                Local_Context::op_arrow(&TestWithContext::context(this as *const TestWithContext)),
                            )),
                            TestWithContext::context(this as *const TestWithContext),
                            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                                this as *mut v8_TestWithIsolate,
                                c"closure2".as_ptr(),
                            )),
                        ),
                    ))),
                    false,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        JSFunction::HasAttachedOptimizedCode(
                            fun1.op_arrow().op_arrow().op_arrow(),
                            IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(
                                this as *const v8_TestWithIsolate,
                            )),
                        ) || !crate::src::execution::isolate::Isolate::use_optimizer(v8_TestWithIsolate::i_isolate(
                            this as *const v8_TestWithIsolate,
                        )),
                    ),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            407,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"fun1->HasAttachedOptimizedCode(i_isolate()) || !i_isolate()->use_optimizer()"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        JSFunction::HasAttachedOptimizedCode(
                            fun2.op_arrow().op_arrow().op_arrow(),
                            IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(
                                this as *const v8_TestWithIsolate,
                            )),
                        ) || !crate::src::execution::isolate::Isolate::use_optimizer(v8_TestWithIsolate::i_isolate(
                            this as *const v8_TestWithIsolate,
                        )),
                    ),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, string);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            409,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"fun2->HasAttachedOptimizedCode(i_isolate()) || !i_isolate()->use_optimizer()"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Tagged_Code_Tagged_Code(
                    &raw mut gtest_ar,
                    c"fun1->code(i_isolate())".as_ptr(),
                    c"fun2->code(i_isolate())".as_ptr(),
                    &JSFunction::code(
                        fun1.op_arrow().op_arrow().op_arrow(),
                        IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(
                            this as *const v8_TestWithIsolate,
                        )),
                    ),
                    &JSFunction::code(
                        fun2.op_arrow().op_arrow().op_arrow(),
                        IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(
                            this as *const v8_TestWithIsolate,
                        )),
                    ),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            410,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
        }
    }
}

pub static CompilerTest_OptimizedCodeSharing1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_OptimizedCodeSharing1_Test_test_info_() {
    *CompilerTest_OptimizedCodeSharing1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f700);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OptimizedCodeSharing1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    372,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                372,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                372,
            ),
            unique_ptr_f700::release({
                *t_4.p() = make_unique_59b1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_OptimizedCodeSharing1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_CompileFunction_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_CompileFunction_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_CompileFunction_Test),
    pub delete: unsafe fn(*mut CompilerTest_CompileFunction_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_CompileFunction_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_CompileFunction_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_CompileFunction_Test),
    pub Setup: unsafe fn(*mut CompilerTest_CompileFunction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_CompileFunction_Test_VTABLE: rt::Const<
    (rt::VTable<CompilerTest_CompileFunction_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTest_CompileFunction_Test_vtable {
        destroy: CompilerTest_CompileFunction_Test::dtor,
        delete: |p0| unsafe {
            CompilerTest_CompileFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTest_CompileFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTest_CompileFunction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_CompileFunction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var r = 10;".as_ptr());
        let mut math = Local_Object::Cast_Value(MaybeLocal_Value::ToLocalChecked(
            &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                    &TestWithContext::context(this as *const TestWithContext),
                ))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"Math".as_ptr(),
                )),
            ),
        ));
        let mut script_source = ScriptCompiler_Source::new(
            v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"a = PI * r * r;x = r * cos(PI);y = r * sin(PI / 2);".as_ptr(),
            ),
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let fun = MaybeLocal_Function::ToLocalChecked(&mut ScriptCompiler::CompileFunction(
            TestWithContext::context(this as *const TestWithContext),
            &raw mut script_source,
            0,
            std::ptr::null_mut::<Local_String_>(),
            1,
            &raw mut math,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!fun.base.base.IsEmpty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        427,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!fun.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut no_compile = rt::room!(DisallowCompilation);
        DisallowCompilation::ctor_Isolate_ptr(
            &raw mut no_compile,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
        );
        let _no_compile = rt::guard(&raw mut no_compile);
        MaybeLocal_Value::ToLocalChecked(&mut Function::Call(
            Local_Function::op_arrow(&raw const fun),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_Object(crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                &TestWithContext::context(this as *const TestWithContext),
            ))),
            0,
            std::ptr::null_mut::<Local_Value>(),
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe_bool::FromJust(
                    &mut crate::include::v8_object::Object::Has_Local_Value(
                        Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                            &TestWithContext::context(this as *const TestWithContext),
                        ))),
                        TestWithContext::context(this as *const TestWithContext),
                        Local_Value::new_String_(v8_TestWithIsolate::NewString(
                            this as *mut v8_TestWithIsolate,
                            c"a".as_ptr(),
                        )),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        431,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context()->Global()->Has(context(), NewString(\"a\")).FromJust()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let a =
            MaybeLocal_Value::ToLocalChecked(&mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                    &TestWithContext::context(this as *const TestWithContext),
                ))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"a".as_ptr())),
            ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsNumber(Local_Value::op_arrow(&raw const a))),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        434,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a->IsNumber()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe_bool::FromJust(
                    &mut crate::include::v8_object::Object::Has_Local_Value(
                        Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                            &TestWithContext::context(this as *const TestWithContext),
                        ))),
                        TestWithContext::context(this as *const TestWithContext),
                        Local_Value::new_String_(v8_TestWithIsolate::NewString(
                            this as *mut v8_TestWithIsolate,
                            c"x".as_ptr(),
                        )),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        435,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context()->Global()->Has(context(), NewString(\"x\")).FromJust()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let x =
            MaybeLocal_Value::ToLocalChecked(&mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                    &TestWithContext::context(this as *const TestWithContext),
                ))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"x".as_ptr())),
            ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsNumber(Local_Value::op_arrow(&raw const x))),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        438,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"x->IsNumber()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe_bool::FromJust(
                    &mut crate::include::v8_object::Object::Has_Local_Value(
                        Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                            &TestWithContext::context(this as *const TestWithContext),
                        ))),
                        TestWithContext::context(this as *const TestWithContext),
                        Local_Value::new_String_(v8_TestWithIsolate::NewString(
                            this as *mut v8_TestWithIsolate,
                            c"y".as_ptr(),
                        )),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        439,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context()->Global()->Has(context(), NewString(\"y\")).FromJust()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        let y =
            MaybeLocal_Value::ToLocalChecked(&mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                    &TestWithContext::context(this as *const TestWithContext),
                ))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"y".as_ptr())),
            ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsNumber(Local_Value::op_arrow(&raw const y))),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        442,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"y->IsNumber()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"314.1592653589793".as_ptr(),
                c"a->NumberValue(context()).FromJust()".as_ptr(),
                &314.1592653589793,
                &Maybe_f64::FromJust(&mut Value::NumberValue(
                    Local_Value::op_arrow(&raw const a),
                    TestWithContext::context(this as *const TestWithContext),
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        443,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"-10.0".as_ptr(),
                c"x->NumberValue(context()).FromJust()".as_ptr(),
                &-10.0,
                &Maybe_f64::FromJust(&mut Value::NumberValue(
                    Local_Value::op_arrow(&raw const x),
                    TestWithContext::context(this as *const TestWithContext),
                )),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor(
                        t_34.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        444,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"10.0".as_ptr(),
                c"y->NumberValue(context()).FromJust()".as_ptr(),
                &10.0,
                &Maybe_f64::FromJust(&mut Value::NumberValue(
                    Local_Value::op_arrow(&raw const y),
                    TestWithContext::context(this as *const TestWithContext),
                )),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        445,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
    }
}

pub static CompilerTest_CompileFunction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_CompileFunction_Test_test_info_() {
    *CompilerTest_CompileFunction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e467);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    414,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                414,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                414,
            ),
            unique_ptr_e467::release({
                *t_4.p() = make_unique_17d5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_CompileFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_CompileFunctionComplex_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_CompileFunctionComplex_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_CompileFunctionComplex_Test),
    pub delete: unsafe fn(*mut CompilerTest_CompileFunctionComplex_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_CompileFunctionComplex_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_CompileFunctionComplex_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_CompileFunctionComplex_Test),
    pub Setup: unsafe fn(*mut CompilerTest_CompileFunctionComplex_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_CompileFunctionComplex_Test_VTABLE: rt::Const<(
    rt::VTable<CompilerTest_CompileFunctionComplex_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTest_CompileFunctionComplex_Test_vtable {
        destroy: CompilerTest_CompileFunctionComplex_Test::dtor,
        delete: |p0| unsafe {
            CompilerTest_CompileFunctionComplex_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTest_CompileFunctionComplex_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTest_CompileFunctionComplex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_CompileFunctionComplex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        v8_TestWithIsolate::RunJS(
            this as *mut v8_TestWithIsolate,
            c"var x = 1;var y = 2;var z = 4;var a = {x: 8, y: 16};var b = {x: 32};".as_ptr(),
        );
        let mut ext: [Local_Object; 2] = {
            let mut v_1 = rt::room!([Local_Object; 2]);
            rt::construct_array(&raw mut v_1 as *mut Local_Object, 2usize, |e_2| *e_2 = Local_Object::new());
            v_1
        };
        ext[0] = Local_Object::Cast_Value(MaybeLocal_Value::ToLocalChecked(
            &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                    &TestWithContext::context(this as *const TestWithContext),
                ))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"a".as_ptr())),
            ),
        ));
        ext[1] = Local_Object::Cast_Value(MaybeLocal_Value::ToLocalChecked(
            &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                    &TestWithContext::context(this as *const TestWithContext),
                ))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"b".as_ptr())),
            ),
        ));
        let mut script_source = ScriptCompiler_Source::new(
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"result = x + y + z".as_ptr()),
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let fun = MaybeLocal_Function::ToLocalChecked(&mut ScriptCompiler::CompileFunction(
            TestWithContext::context(this as *const TestWithContext),
            &raw mut script_source,
            0,
            std::ptr::null_mut::<Local_String_>(),
            2,
            &raw mut ext as *mut Local_Object,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!fun.base.base.IsEmpty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_6, string);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        466,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_6.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!fun.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_6.live()
                        }),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        MaybeLocal_Value::ToLocalChecked(&mut Function::Call(
            Local_Function::op_arrow(&raw const fun),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_Object(crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                &TestWithContext::context(this as *const TestWithContext),
            ))),
            0,
            std::ptr::null_mut::<Local_Value>(),
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe_bool::FromJust(
                    &mut crate::include::v8_object::Object::Has_Local_Value(
                        Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                            &TestWithContext::context(this as *const TestWithContext),
                        ))),
                        TestWithContext::context(this as *const TestWithContext),
                        Local_Value::new_String_(v8_TestWithIsolate::NewString(
                            this as *mut v8_TestWithIsolate,
                            c"result".as_ptr(),
                        )),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        469,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context()->Global()->Has(context(), NewString(\"result\")).FromJust()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        let result =
            MaybeLocal_Value::ToLocalChecked(&mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                    &TestWithContext::context(this as *const TestWithContext),
                ))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"result".as_ptr(),
                )),
            ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsNumber(Local_Value::op_arrow(
                    &raw const result,
                ))),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        472,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result->IsNumber()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"52.0".as_ptr(),
                c"result->NumberValue(context()).FromJust()".as_ptr(),
                &52.0,
                &Maybe_f64::FromJust(&mut Value::NumberValue(
                    Local_Value::op_arrow(&raw const result),
                    TestWithContext::context(this as *const TestWithContext),
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        473,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
    }
}

pub static CompilerTest_CompileFunctionComplex_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_CompileFunctionComplex_Test_test_info_() {
    *CompilerTest_CompileFunctionComplex_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e9e0);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileFunctionComplex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    448,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                448,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                448,
            ),
            unique_ptr_e9e0::release({
                *t_4.p() = __Cr_make_unique_be8c_712_5be8c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_CompileFunctionComplex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_CompileFunctionArgs_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_CompileFunctionArgs_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_CompileFunctionArgs_Test),
    pub delete: unsafe fn(*mut CompilerTest_CompileFunctionArgs_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_CompileFunctionArgs_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_CompileFunctionArgs_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_CompileFunctionArgs_Test),
    pub Setup: unsafe fn(*mut CompilerTest_CompileFunctionArgs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_CompileFunctionArgs_Test_VTABLE: rt::Const<(
    rt::VTable<CompilerTest_CompileFunctionArgs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTest_CompileFunctionArgs_Test_vtable {
        destroy: CompilerTest_CompileFunctionArgs_Test::dtor,
        delete: |p0| unsafe {
            CompilerTest_CompileFunctionArgs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTest_CompileFunctionArgs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTest_CompileFunctionArgs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_CompileFunctionArgs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var a = {x: 23};".as_ptr());
        let mut ext: [Local_Object; 1] = {
            let mut v_1 = rt::room!([Local_Object; 1]);
            rt::construct_array(&raw mut v_1 as *mut Local_Object, 1usize, |e_2| *e_2 = Local_Object::new());
            v_1
        };
        ext[0] = Local_Object::Cast_Value(MaybeLocal_Value::ToLocalChecked(
            &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                    &TestWithContext::context(this as *const TestWithContext),
                ))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"a".as_ptr())),
            ),
        ));
        let mut script_source = ScriptCompiler_Source::new(
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"result = x + abc".as_ptr()),
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let mut arg = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"abc".as_ptr());
        let fun = MaybeLocal_Function::ToLocalChecked(&mut ScriptCompiler::CompileFunction(
            TestWithContext::context(this as *const TestWithContext),
            &raw mut script_source,
            1,
            &raw mut arg,
            1,
            &raw mut ext as *mut Local_Object,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"1".as_ptr(), c"fun->Get(context(), NewString(\"length\")) .ToLocalChecked() ->ToInt32(context()) .ToLocalChecked() ->Value()".as_ptr(), &1, &Int32::Value(Local_Int32::op_arrow(&MaybeLocal_Int32::ToLocalChecked(&mut Value::ToInt32(Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(Local_Function::op_arrow(&raw const fun) as *mut crate::include::v8_object::Object, TestWithContext::context(this as *const TestWithContext), Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"length".as_ptr()))))), TestWithContext::context(this as *const TestWithContext))))));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        491,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        let mut arg_value =
            Local_Value::new_Number(Number::New(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), 42.0));
        MaybeLocal_Value::ToLocalChecked(&mut Function::Call(
            Local_Function::op_arrow(&raw const fun),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_Object(crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                &TestWithContext::context(this as *const TestWithContext),
            ))),
            1,
            &raw mut arg_value,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe_bool::FromJust(
                    &mut crate::include::v8_object::Object::Has_Local_Value(
                        Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                            &TestWithContext::context(this as *const TestWithContext),
                        ))),
                        TestWithContext::context(this as *const TestWithContext),
                        Local_Value::new_String_(v8_TestWithIsolate::NewString(
                            this as *mut v8_TestWithIsolate,
                            c"result".as_ptr(),
                        )),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_9, string);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        495,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context()->Global()->Has(context(), NewString(\"result\")).FromJust()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        let result =
            MaybeLocal_Value::ToLocalChecked(&mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                    &TestWithContext::context(this as *const TestWithContext),
                ))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"result".as_ptr(),
                )),
            ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsNumber(Local_Value::op_arrow(
                    &raw const result,
                ))),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, string);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        498,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result->IsNumber()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"65.0".as_ptr(),
                c"result->NumberValue(context()).FromJust()".as_ptr(),
                &65.0,
                &Maybe_f64::FromJust(&mut Value::NumberValue(
                    Local_Value::op_arrow(&raw const result),
                    TestWithContext::context(this as *const TestWithContext),
                )),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        499,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static CompilerTest_CompileFunctionArgs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_CompileFunctionArgs_Test_test_info_() {
    *CompilerTest_CompileFunctionArgs_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1127);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileFunctionArgs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    476,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                476,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                476,
            ),
            unique_ptr_1127::release({
                *t_4.p() = __Cr_make_unique_0836_712_50836();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_CompileFunctionArgs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_CompileFunctionComments_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_CompileFunctionComments_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_CompileFunctionComments_Test),
    pub delete: unsafe fn(*mut CompilerTest_CompileFunctionComments_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_CompileFunctionComments_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_CompileFunctionComments_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_CompileFunctionComments_Test),
    pub Setup: unsafe fn(*mut CompilerTest_CompileFunctionComments_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_CompileFunctionComments_Test_VTABLE: rt::Const<(
    rt::VTable<CompilerTest_CompileFunctionComments_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTest_CompileFunctionComments_Test_vtable {
        destroy: CompilerTest_CompileFunctionComments_Test::dtor,
        delete: |p0| unsafe {
            CompilerTest_CompileFunctionComments_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTest_CompileFunctionComments_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTest_CompileFunctionComments_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_CompileFunctionComments_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var a = {x: 23, y: 1, z: 2};".as_ptr());
        let mut ext: [Local_Object; 1] = {
            let mut v_1 = rt::room!([Local_Object; 1]);
            rt::construct_array(&raw mut v_1 as *mut Local_Object, 1usize, |e_2| *e_2 = Local_Object::new());
            v_1
        };
        ext[0] = Local_Object::Cast_Value(MaybeLocal_Value::ToLocalChecked(
            &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                    &TestWithContext::context(this as *const TestWithContext),
                ))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"a".as_ptr())),
            ),
        ));
        let source: Local_String_ = v8_TestWithIsolate::RunJS(
            this as *mut v8_TestWithIsolate,
            c"'result = /* y + */ x + a\\u4e00 // + z'".as_ptr(),
        )
        .As_String_();
        let mut script_source = ScriptCompiler_Source::new(
            source,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let mut arg: Local_String_ =
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"'a\\u4e00'".as_ptr()).As_String_();
        let fun = MaybeLocal_Function::ToLocalChecked(&mut ScriptCompiler::CompileFunction(
            TestWithContext::context(this as *const TestWithContext),
            &raw mut script_source,
            1,
            &raw mut arg,
            1,
            &raw mut ext as *mut Local_Object,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!fun.base.base.IsEmpty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_6, string);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        515,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_6.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!fun.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_6.live()
                        }),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        let mut arg_value =
            Local_Value::new_Number(Number::New(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), 42.0));
        MaybeLocal_Value::ToLocalChecked(&mut Function::Call(
            Local_Function::op_arrow(&raw const fun),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_Object(crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                &TestWithContext::context(this as *const TestWithContext),
            ))),
            1,
            &raw mut arg_value,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe_bool::FromJust(
                    &mut crate::include::v8_object::Object::Has_Local_Value(
                        Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                            &TestWithContext::context(this as *const TestWithContext),
                        ))),
                        TestWithContext::context(this as *const TestWithContext),
                        Local_Value::new_String_(v8_TestWithIsolate::NewString(
                            this as *mut v8_TestWithIsolate,
                            c"result".as_ptr(),
                        )),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        519,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context()->Global()->Has(context(), NewString(\"result\")).FromJust()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        let result =
            MaybeLocal_Value::ToLocalChecked(&mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                    &TestWithContext::context(this as *const TestWithContext),
                ))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"result".as_ptr(),
                )),
            ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsNumber(Local_Value::op_arrow(
                    &raw const result,
                ))),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        522,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result->IsNumber()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"65.0".as_ptr(),
                c"result->NumberValue(context()).FromJust()".as_ptr(),
                &65.0,
                &Maybe_f64::FromJust(&mut Value::NumberValue(
                    Local_Value::op_arrow(&raw const result),
                    TestWithContext::context(this as *const TestWithContext),
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        523,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
    }
}

pub static CompilerTest_CompileFunctionComments_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_CompileFunctionComments_Test_test_info_() {
    *CompilerTest_CompileFunctionComments_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_878a);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileFunctionComments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    502,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                502,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                502,
            ),
            unique_ptr_878a::release({
                *t_4.p() = make_unique_071d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_CompileFunctionComments_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_CompileFunctionNonIdentifierArgs_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_CompileFunctionNonIdentifierArgs_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_CompileFunctionNonIdentifierArgs_Test),
    pub delete: unsafe fn(*mut CompilerTest_CompileFunctionNonIdentifierArgs_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_CompileFunctionNonIdentifierArgs_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_CompileFunctionNonIdentifierArgs_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_CompileFunctionNonIdentifierArgs_Test),
    pub Setup:
        unsafe fn(*mut CompilerTest_CompileFunctionNonIdentifierArgs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_CompileFunctionNonIdentifierArgs_Test_VTABLE: rt::Const<(
    rt::VTable<CompilerTest_CompileFunctionNonIdentifierArgs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTest_CompileFunctionNonIdentifierArgs_Test_vtable {
        destroy: CompilerTest_CompileFunctionNonIdentifierArgs_Test::dtor,
        delete: |p0| unsafe {
            CompilerTest_CompileFunctionNonIdentifierArgs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTest_CompileFunctionNonIdentifierArgs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTest_CompileFunctionNonIdentifierArgs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_CompileFunctionNonIdentifierArgs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut script_source = ScriptCompiler_Source::new(
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"result = 1".as_ptr()),
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let mut arg = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"b }".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    ScriptCompiler::CompileFunction(
                        TestWithContext::context(this as *const TestWithContext),
                        &raw mut script_source,
                        1,
                        &raw mut arg,
                        0,
                        std::ptr::null_mut::<Local_Object>(),
                        ScriptCompiler::kNoCompileOptions,
                        ScriptCompiler::kNoCacheNoReason,
                    )
                    .IsEmpty(),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        532,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v8::ScriptCompiler::CompileFunction(context(), &script_source, 1, &arg) .IsEmpty()"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static CompilerTest_CompileFunctionNonIdentifierArgs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_CompileFunctionNonIdentifierArgs_Test_test_info_() {
    *CompilerTest_CompileFunctionNonIdentifierArgs_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0f48);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileFunctionNonIdentifierArgs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    526,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                526,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                526,
            ),
            unique_ptr_0f48::release({
                *t_4.p() = __Cr_make_unique_b9d8_712_fb9d8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_CompileFunctionNonIdentifierArgs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_CompileFunctionRenderCallSite_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_CompileFunctionRenderCallSite_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_CompileFunctionRenderCallSite_Test),
    pub delete: unsafe fn(*mut CompilerTest_CompileFunctionRenderCallSite_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_CompileFunctionRenderCallSite_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_CompileFunctionRenderCallSite_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_CompileFunctionRenderCallSite_Test),
    pub Setup:
        unsafe fn(*mut CompilerTest_CompileFunctionRenderCallSite_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_CompileFunctionRenderCallSite_Test_VTABLE: rt::Const<(
    rt::VTable<CompilerTest_CompileFunctionRenderCallSite_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTest_CompileFunctionRenderCallSite_Test_vtable {
        destroy: CompilerTest_CompileFunctionRenderCallSite_Test::dtor,
        delete: |p0| unsafe {
            CompilerTest_CompileFunctionRenderCallSite_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTest_CompileFunctionRenderCallSite_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTest_CompileFunctionRenderCallSite_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_CompileFunctionRenderCallSite_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        {
            let mut script_source = ScriptCompiler_Source::new(
                v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    *CompilerTest_CompileFunctionRenderCallSite_Test_TestBody_source1.p(),
                ),
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _script_source = rt::guard(&raw mut script_source);
            let fun = MaybeLocal_Function::ToLocalChecked(&mut ScriptCompiler::CompileFunction(
                TestWithContext::context(this as *const TestWithContext),
                &raw mut script_source,
                0,
                std::ptr::null_mut::<Local_String_>(),
                0,
                std::ptr::null_mut::<Local_Object>(),
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(!fun.base.base.IsEmpty()),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            560,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"!fun.IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            let result = MaybeLocal_Value::ToLocalChecked(&mut Function::Call(
                Local_Function::op_arrow(&raw const fun),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_Object(crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                    &TestWithContext::context(this as *const TestWithContext),
                ))),
                0,
                std::ptr::null_mut::<Local_Value>(),
            ));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Value::IsString(Local_Value::op_arrow(
                        &raw const result,
                    ))),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, string);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            563,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result->IsString()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Maybe_bool::FromJust(&mut Value::Equals(
                        Local_String_::op_arrow(&Local_String_::Cast_Value(result)) as *const Value,
                        TestWithContext::context(this as *const TestWithContext),
                        Local_Value::new_String_(v8_TestWithIsolate::NewString(
                            this as *mut v8_TestWithIsolate,
                            *CompilerTest_CompileFunctionRenderCallSite_Test_TestBody_expect1.p(),
                        )),
                    ))),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_12, string);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            566,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(t_12.p(), &raw const gtest_are_.assertion_result, c"v8::Local<v8::String>::Cast(result) ->Equals(context(), NewString(expect1)) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_12.live()
                            }),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
        }
        {
            let mut script_source = ScriptCompiler_Source::new(
                v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    *CompilerTest_CompileFunctionRenderCallSite_Test_TestBody_source2.p(),
                ),
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _script_source_2 = rt::guard(&raw mut script_source);
            let fun = MaybeLocal_Function::ToLocalChecked(&mut ScriptCompiler::CompileFunction(
                TestWithContext::context(this as *const TestWithContext),
                &raw mut script_source,
                0,
                std::ptr::null_mut::<Local_String_>(),
                0,
                std::ptr::null_mut::<Local_Object>(),
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let result = MaybeLocal_Value::ToLocalChecked(&mut Function::Call(
                Local_Function::op_arrow(&raw const fun),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_Object(crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                    &TestWithContext::context(this as *const TestWithContext),
                ))),
                0,
                std::ptr::null_mut::<Local_Value>(),
            ));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Value::IsString(Local_Value::op_arrow(
                        &raw const result,
                    ))),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_16, string);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            575,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_16.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result->IsString()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_16.live()
                            }),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Maybe_bool::FromJust(&mut Value::Equals(
                        Local_String_::op_arrow(&Local_String_::Cast_Value(result)) as *const Value,
                        TestWithContext::context(this as *const TestWithContext),
                        Local_Value::new_String_(v8_TestWithIsolate::NewString(
                            this as *mut v8_TestWithIsolate,
                            *CompilerTest_CompileFunctionRenderCallSite_Test_TestBody_expect2.p(),
                        )),
                    ))),
                    expected_result: true,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_17, Message);
                        rt::temp!(t_20, string);
                        rt::temp!(t_19, AssertHelper);
                        Message::ctor(t_17.p());
                        let a_18 = t_17.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_19.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            578,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(t_20.p(), &raw const gtest_are_.assertion_result, c"v8::Local<v8::String>::Cast(result) ->Equals(context(), NewString(expect2)) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_20.live()
                            }),
                        );
                        AssertHelper::op_assign(t_19.live(), a_18);
                    }
                }
            }
        }
    }
}

pub static CompilerTest_CompileFunctionRenderCallSite_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_CompileFunctionRenderCallSite_Test_test_info_() {
    *CompilerTest_CompileFunctionRenderCallSite_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e254);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileFunctionRenderCallSite".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    535,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                535,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                535,
            ),
            unique_ptr_e254::release({
                *t_4.p() = make_unique_8a7b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_CompileFunctionRenderCallSite_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub static CompilerTest_CompileFunctionRenderCallSite_Test_TestBody_source1: rt::Global<*const i8> =
    rt::Global::new(c"try {  var a = [];  a[0]();} catch (e) {  return e.toString();}".as_ptr());

pub static CompilerTest_CompileFunctionRenderCallSite_Test_TestBody_expect1: rt::Global<*const i8> =
    rt::Global::new(c"TypeError: a[0] is not a function".as_ptr());

pub static CompilerTest_CompileFunctionRenderCallSite_Test_TestBody_source2: rt::Global<*const i8> = rt::Global::new(
    c"try {  (function() {    var a = [];    a[0]();  })()} catch (e) {  return e.toString();}".as_ptr(),
);

pub static CompilerTest_CompileFunctionRenderCallSite_Test_TestBody_expect2: rt::Global<*const i8> =
    rt::Global::new(c"TypeError: a[0] is not a function".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_CompileFunctionQuirks_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_CompileFunctionQuirks_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_CompileFunctionQuirks_Test),
    pub delete: unsafe fn(*mut CompilerTest_CompileFunctionQuirks_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_CompileFunctionQuirks_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_CompileFunctionQuirks_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_CompileFunctionQuirks_Test),
    pub Setup: unsafe fn(*mut CompilerTest_CompileFunctionQuirks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_CompileFunctionQuirks_Test_VTABLE: rt::Const<(
    rt::VTable<CompilerTest_CompileFunctionQuirks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTest_CompileFunctionQuirks_Test_vtable {
        destroy: CompilerTest_CompileFunctionQuirks_Test::dtor,
        delete: |p0| unsafe {
            CompilerTest_CompileFunctionQuirks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTest_CompileFunctionQuirks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTest_CompileFunctionQuirks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_CompileFunctionQuirks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        {
            let mut script_source = ScriptCompiler_Source::new(
                v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    *CompilerTest_CompileFunctionQuirks_Test_TestBody_source_585.p(),
                ),
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _script_source = rt::guard(&raw mut script_source);
            let fun = MaybeLocal_Function::ToLocalChecked(&mut ScriptCompiler::CompileFunction(
                TestWithContext::context(this as *const TestWithContext),
                &raw mut script_source,
                0,
                std::ptr::null_mut::<Local_String_>(),
                0,
                std::ptr::null_mut::<Local_Object>(),
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let result = MaybeLocal_Value::ToLocalChecked(&mut Function::Call(
                Local_Function::op_arrow(&raw const fun),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_Object(crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                    &TestWithContext::context(this as *const TestWithContext),
                ))),
                0,
                std::ptr::null_mut::<Local_Value>(),
            ));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Value::IsString(Local_Value::op_arrow(
                        &raw const result,
                    ))),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            595,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result->IsString()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Maybe_bool::FromJust(&mut Value::Equals(
                        Local_String_::op_arrow(&Local_String_::Cast_Value(result)) as *const Value,
                        TestWithContext::context(this as *const TestWithContext),
                        Local_Value::new_String_(v8_TestWithIsolate::NewString(
                            this as *mut v8_TestWithIsolate,
                            *CompilerTest_CompileFunctionQuirks_Test_TestBody_expect.p(),
                        )),
                    ))),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, string);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            598,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(t_8.p(), &raw const gtest_are_.assertion_result, c"v8::Local<v8::String>::Cast(result) ->Equals(context(), NewString(expect)) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
        }
        {
            let mut script_source = ScriptCompiler_Source::new(
                v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    *CompilerTest_CompileFunctionQuirks_Test_TestBody_source_601.p(),
                ),
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _script_source_2 = rt::guard(&raw mut script_source);
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _try_catch = rt::guard(&raw mut try_catch);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        ScriptCompiler::CompileFunction(
                            TestWithContext::context(this as *const TestWithContext),
                            &raw mut script_source,
                            0,
                            std::ptr::null_mut::<Local_String_>(),
                            0,
                            std::ptr::null_mut::<Local_Object>(),
                            ScriptCompiler::kNoCompileOptions,
                            ScriptCompiler::kNoCacheNoReason,
                        )
                        .IsEmpty(),
                    ),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_12, string);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            605,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_12.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v8::ScriptCompiler::CompileFunction(context(), &script_source) .IsEmpty()"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_12.live()
                            }),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(&raw const try_catch)),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_16, string);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            606,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_16.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_16.live()
                            }),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        }
        {
            let mut script_source = ScriptCompiler_Source::new(
                v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    *CompilerTest_CompileFunctionQuirks_Test_TestBody_source_609.p(),
                ),
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _script_source_3 = rt::guard(&raw mut script_source);
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _try_catch_2 = rt::guard(&raw mut try_catch);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        ScriptCompiler::CompileFunction(
                            TestWithContext::context(this as *const TestWithContext),
                            &raw mut script_source,
                            0,
                            std::ptr::null_mut::<Local_String_>(),
                            0,
                            std::ptr::null_mut::<Local_Object>(),
                            ScriptCompiler::kNoCompileOptions,
                            ScriptCompiler::kNoCacheNoReason,
                        )
                        .IsEmpty(),
                    ),
                    expected_result: true,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_17, Message);
                        rt::temp!(t_20, string);
                        rt::temp!(t_19, AssertHelper);
                        Message::ctor(t_17.p());
                        let a_18 = t_17.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_19.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            613,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_20.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v8::ScriptCompiler::CompileFunction(context(), &script_source) .IsEmpty()"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_20.live()
                            }),
                        );
                        AssertHelper::op_assign(t_19.live(), a_18);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(&raw const try_catch)),
                    expected_result: true,
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_21, Message);
                        rt::temp!(t_24, string);
                        rt::temp!(t_23, AssertHelper);
                        Message::ctor(t_21.p());
                        let a_22 = t_21.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_23.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            614,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_24.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_24.live()
                            }),
                        );
                        AssertHelper::op_assign(t_23.live(), a_22);
                    }
                }
            }
        }
    }
}

pub static CompilerTest_CompileFunctionQuirks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_CompileFunctionQuirks_Test_test_info_() {
    *CompilerTest_CompileFunctionQuirks_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_063c);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileFunctionQuirks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    582,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                582,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                582,
            ),
            unique_ptr_063c::release({
                *t_4.p() = make_unique_6432();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_CompileFunctionQuirks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub static CompilerTest_CompileFunctionQuirks_Test_TestBody_source_585: rt::Global<*const i8> =
    rt::Global::new(c"[x, y] = ['ab', 'cd'];return x + y".as_ptr());

pub static CompilerTest_CompileFunctionQuirks_Test_TestBody_expect: rt::Global<*const i8> =
    rt::Global::new(c"abcd".as_ptr());

pub static CompilerTest_CompileFunctionQuirks_Test_TestBody_source_601: rt::Global<*const i8> =
    rt::Global::new(c"'use strict'; var a = 077".as_ptr());

pub static CompilerTest_CompileFunctionQuirks_Test_TestBody_source_609: rt::Global<*const i8> =
    rt::Global::new(c"{ let x; { var x } }".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_CompileFunctionScriptOrigin_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_CompileFunctionScriptOrigin_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_CompileFunctionScriptOrigin_Test),
    pub delete: unsafe fn(*mut CompilerTest_CompileFunctionScriptOrigin_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_CompileFunctionScriptOrigin_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_CompileFunctionScriptOrigin_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_CompileFunctionScriptOrigin_Test),
    pub Setup: unsafe fn(*mut CompilerTest_CompileFunctionScriptOrigin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_CompileFunctionScriptOrigin_Test_VTABLE: rt::Const<(
    rt::VTable<CompilerTest_CompileFunctionScriptOrigin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTest_CompileFunctionScriptOrigin_Test_vtable {
        destroy: CompilerTest_CompileFunctionScriptOrigin_Test::dtor,
        delete: |p0| unsafe {
            CompilerTest_CompileFunctionScriptOrigin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTest_CompileFunctionScriptOrigin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTest_CompileFunctionScriptOrigin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_CompileFunctionScriptOrigin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut origin = rt::room!(ScriptOrigin);
        ScriptOrigin::ctor(
            &raw mut origin,
            Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"test".as_ptr())),
            22,
            41,
            false,
            -1,
            Local_Value::new(),
            false,
            false,
            false,
            Local_Data::new(),
        );
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"throw new Error()".as_ptr()),
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let fun = MaybeLocal_Function::ToLocalChecked(&mut ScriptCompiler::CompileFunction(
            TestWithContext::context(this as *const TestWithContext),
            &raw mut script_source,
            0,
            std::ptr::null_mut::<Local_String_>(),
            0,
            std::ptr::null_mut::<Local_Object>(),
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!fun.base.base.IsEmpty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        626,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!fun.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let fun_i = Cast_JSFunction_JSReceiver_Handle(
            Utils::OpenHandle_Function_ptr(Local_Function::op_deref(&raw const fun), false),
            SourceLocation::CurrentIfDebug(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSharedFunctionInfo_Tagged_HeapObject(
                    JSFunction::shared(fun_i.op_arrow().op_arrow()).base,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        628,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSharedFunctionInfo(fun_i->shared())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::StrictEquals(
                    Local_Value::op_arrow(&Utils::ToLocal_DirectHandle_Object(direct_handle_Object(
                        Script::name(
                            Cast_Script_HeapObject_Tagged(
                                SharedFunctionInfo::script(JSFunction::shared(fun_i.op_arrow().op_arrow()).op_arrow()),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                        ),
                        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    ))),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"test".as_ptr(),
                    )),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        633,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_12.p(), &raw const gtest_are_.assertion_result, c"Utils::ToLocal(i::direct_handle( i::Cast<i::Script>(fun_i->shared()->script())->name(), i_isolate())) ->StrictEquals(NewString(\"test\"))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        Isolate::SetCaptureStackTraceForUncaughtExceptions(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            true,
            10,
            StackTrace::kOverview,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    Function::Call(
                        Local_Function::op_arrow(&raw const fun),
                        TestWithContext::context(this as *const TestWithContext),
                        Local_Value::new_Object(crate::include::v8_context::Context::Global(Local_Context::op_arrow(
                            &TestWithContext::context(this as *const TestWithContext),
                        ))),
                        0,
                        std::ptr::null_mut::<Local_Value>(),
                    )
                    .IsEmpty(),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        636,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"fun->Call(context(), context()->Global(), 0, nullptr).IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(&raw const try_catch)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        637,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    !TryCatch::Exception(&raw const try_catch).base.base.IsEmpty(),
                ),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        638,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!try_catch.Exception().IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        let stack = Exception::GetStackTrace(TryCatch::Exception(&raw const try_catch));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!stack.base.base.IsEmpty()),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        641,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!stack.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_i32_i32(
                &raw mut gtest_ar,
                c"stack->GetFrameCount()".as_ptr(),
                c"0".as_ptr(),
                &StackTrace::GetFrameCount(Local_StackTrace::op_arrow(&raw const stack)),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        642,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        let frame = StackTrace::GetFrame(
            Local_StackTrace::op_arrow(&raw const stack),
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"23".as_ptr(),
                c"frame->GetLineNumber()".as_ptr(),
                &23,
                &StackFrame::GetLineNumber(Local_StackFrame::op_arrow(&raw const frame)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor(
                        t_34.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        644,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"42 + strlen(\"throw \")".as_ptr(),
                c"static_cast<unsigned>(frame->GetColumn())".as_ptr(),
                &42usize.wrapping_add(6),
                &(StackFrame::GetColumn(Local_StackFrame::op_arrow(&raw const frame)) as u32),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        645,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
    }
}

pub static CompilerTest_CompileFunctionScriptOrigin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_CompileFunctionScriptOrigin_Test_test_info_() {
    *CompilerTest_CompileFunctionScriptOrigin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1e67);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileFunctionScriptOrigin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    618,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                618,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                618,
            ),
            unique_ptr_1e67::release({
                *t_4.p() = __Cr_make_unique_a8f9_712_da8f9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_CompileFunctionScriptOrigin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_CompileFunctionFunctionToString_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_CompileFunctionFunctionToString_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_CompileFunctionFunctionToString_Test),
    pub delete: unsafe fn(*mut CompilerTest_CompileFunctionFunctionToString_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_CompileFunctionFunctionToString_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_CompileFunctionFunctionToString_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_CompileFunctionFunctionToString_Test),
    pub Setup:
        unsafe fn(*mut CompilerTest_CompileFunctionFunctionToString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_CompileFunctionFunctionToString_Test_VTABLE: rt::Const<(
    rt::VTable<CompilerTest_CompileFunctionFunctionToString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTest_CompileFunctionFunctionToString_Test_vtable {
        destroy: CompilerTest_CompileFunctionFunctionToString_Test::dtor,
        delete: |p0| unsafe {
            CompilerTest_CompileFunctionFunctionToString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTest_CompileFunctionFunctionToString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTest_CompileFunctionFunctionToString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_CompileFunctionFunctionToString_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
            // Regression test for v8:6190
            {
                let mut origin = rt::room!(ScriptOrigin);
                ScriptOrigin::ctor(
                    &raw mut origin,
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"test".as_ptr(),
                    )),
                    22,
                    41,
                    false,
                    -1,
                    Local_Value::new(),
                    false,
                    false,
                    false,
                    Local_Data::new(),
                );
                let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                    v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"return event".as_ptr()),
                    &raw const origin,
                    std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                    std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
                );
                let _script_source = rt::guard(&raw mut script_source);
                let mut params: [Local_String_; 1] =
                    [v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"event".as_ptr())];
                let mut try_catch = rt::room!(TryCatch);
                TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
                let _try_catch = rt::guard(&raw mut try_catch);
                let mut maybe_fun = ScriptCompiler::CompileFunction(
                    TestWithContext::context(this as *const TestWithContext),
                    &raw mut script_source,
                    size_of::<[i8; 1]>(),
                    &raw mut params as *mut Local_String_,
                    0,
                    std::ptr::null_mut::<Local_Object>(),
                    ScriptCompiler::kNoCompileOptions,
                    ScriptCompiler::kNoCacheNoReason,
                );
                let op: *const i8 = c"v8::ScriptCompiler::CompileFunction".as_ptr();
                if TryCatch::HasCaught(&raw const try_catch) {
                    let mut error = rt::room!(String__Utf8Value);
                    String__Utf8Value::ctor(
                        &raw mut error,
                        v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut Value::ToString(
                            Local_Value::op_arrow(&TryCatch::Exception(&raw const try_catch)),
                            TestWithContext::context(this as *const TestWithContext),
                        ))),
                    );
                    let _error = rt::guard(&raw mut error);
                    V8_Fatal(
                        c"Unexpected exception thrown during %s:\n\t%s\n".as_ptr(),
                        rt::va!(op, String__Utf8Value::op_deref(&raw mut error)),
                    );
                }
                let fun = MaybeLocal_Function::ToLocalChecked(&raw mut maybe_fun);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!fun.base.base.IsEmpty()),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                679,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!fun.IsEmpty()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!TryCatch::HasCaught(&raw const try_catch)),
                        expected_result: true,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_5, Message);
                            rt::temp!(t_8, string);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_7.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                680,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_8.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!try_catch.HasCaught()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_8.live()
                                }),
                            );
                            AssertHelper::op_assign(t_7.live(), a_6);
                        }
                    }
                }
                let result = MaybeLocal_String_::ToLocalChecked(&mut Value::ToString(
                    Local_Function::op_arrow(&raw const fun) as *const Value,
                    TestWithContext::context(this as *const TestWithContext),
                ));
                let expected = v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"function (event) {\nreturn event\n}".as_ptr(),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Maybe_bool::FromJust(&mut Value::Equals(
                            Local_String_::op_arrow(&raw const expected) as *const Value,
                            TestWithContext::context(this as *const TestWithContext),
                            Local_Value::new_String_(result),
                        ))),
                        expected_result: true,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_9, Message);
                            rt::temp!(t_12, string);
                            rt::temp!(t_11, AssertHelper);
                            Message::ctor(t_9.p());
                            let a_10 = t_9.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_11.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                686,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_12.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"expected->Equals(context(), result).FromJust()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_12.live()
                                }),
                            );
                            AssertHelper::op_assign(t_11.live(), a_10);
                        }
                    }
                }
            }
            // With no parameters:
            {
                let mut origin = rt::room!(ScriptOrigin);
                ScriptOrigin::ctor(
                    &raw mut origin,
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"test".as_ptr(),
                    )),
                    17,
                    31,
                    false,
                    -1,
                    Local_Value::new(),
                    false,
                    false,
                    false,
                    Local_Data::new(),
                );
                let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                    v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"return 0".as_ptr()),
                    &raw const origin,
                    std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                    std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
                );
                let _script_source_2 = rt::guard(&raw mut script_source);
                let mut try_catch = rt::room!(TryCatch);
                TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
                let _try_catch_2 = rt::guard(&raw mut try_catch);
                let mut maybe_fun = ScriptCompiler::CompileFunction(
                    TestWithContext::context(this as *const TestWithContext),
                    &raw mut script_source,
                    0,
                    std::ptr::null_mut::<Local_String_>(),
                    0,
                    std::ptr::null_mut::<Local_Object>(),
                    ScriptCompiler::kNoCompileOptions,
                    ScriptCompiler::kNoCacheNoReason,
                );
                let op: *const i8 = c"v8::ScriptCompiler::CompileFunction".as_ptr();
                if TryCatch::HasCaught(&raw const try_catch) {
                    let mut error = rt::room!(String__Utf8Value);
                    String__Utf8Value::ctor(
                        &raw mut error,
                        v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut Value::ToString(
                            Local_Value::op_arrow(&TryCatch::Exception(&raw const try_catch)),
                            TestWithContext::context(this as *const TestWithContext),
                        ))),
                    );
                    let _error_2 = rt::guard(&raw mut error);
                    V8_Fatal(
                        c"Unexpected exception thrown during %s:\n\t%s\n".as_ptr(),
                        rt::va!(op, String__Utf8Value::op_deref(&raw mut error)),
                    );
                }
                let fun = MaybeLocal_Function::ToLocalChecked(&raw mut maybe_fun);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!fun.base.base.IsEmpty()),
                        expected_result: true,
                    };
                    let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_13, Message);
                            rt::temp!(t_16, string);
                            rt::temp!(t_15, AssertHelper);
                            Message::ctor(t_13.p());
                            let a_14 = t_13.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_15.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                702,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_16.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!fun.IsEmpty()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_16.live()
                                }),
                            );
                            AssertHelper::op_assign(t_15.live(), a_14);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!TryCatch::HasCaught(&raw const try_catch)),
                        expected_result: true,
                    };
                    let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_17, Message);
                            rt::temp!(t_20, string);
                            rt::temp!(t_19, AssertHelper);
                            Message::ctor(t_17.p());
                            let a_18 = t_17.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_19.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                703,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_20.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!try_catch.HasCaught()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_20.live()
                                }),
                            );
                            AssertHelper::op_assign(t_19.live(), a_18);
                        }
                    }
                }
                let result = MaybeLocal_String_::ToLocalChecked(&mut Value::ToString(
                    Local_Function::op_arrow(&raw const fun) as *const Value,
                    TestWithContext::context(this as *const TestWithContext),
                ));
                let expected = v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"function () {\nreturn 0\n}".as_ptr(),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Maybe_bool::FromJust(&mut Value::Equals(
                            Local_String_::op_arrow(&raw const expected) as *const Value,
                            TestWithContext::context(this as *const TestWithContext),
                            Local_Value::new_String_(result),
                        ))),
                        expected_result: true,
                    };
                    let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_21, Message);
                            rt::temp!(t_24, string);
                            rt::temp!(t_23, AssertHelper);
                            Message::ctor(t_21.p());
                            let a_22 = t_21.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_23.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                709,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_24.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"expected->Equals(context(), result).FromJust()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_24.live()
                                }),
                            );
                            AssertHelper::op_assign(t_23.live(), a_22);
                        }
                    }
                }
            }
            // With a name:
            {
                let mut origin = rt::room!(ScriptOrigin);
                ScriptOrigin::ctor(
                    &raw mut origin,
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"test".as_ptr(),
                    )),
                    17,
                    31,
                    false,
                    -1,
                    Local_Value::new(),
                    false,
                    false,
                    false,
                    Local_Data::new(),
                );
                let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                    v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"return 0".as_ptr()),
                    &raw const origin,
                    std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                    std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
                );
                let _script_source_3 = rt::guard(&raw mut script_source);
                let mut try_catch = rt::room!(TryCatch);
                TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
                let _try_catch_3 = rt::guard(&raw mut try_catch);
                let mut maybe_fun = ScriptCompiler::CompileFunction(
                    TestWithContext::context(this as *const TestWithContext),
                    &raw mut script_source,
                    0,
                    std::ptr::null_mut::<Local_String_>(),
                    0,
                    std::ptr::null_mut::<Local_Object>(),
                    ScriptCompiler::kNoCompileOptions,
                    ScriptCompiler::kNoCacheNoReason,
                );
                let op: *const i8 = c"v8::ScriptCompiler::CompileFunction".as_ptr();
                if TryCatch::HasCaught(&raw const try_catch) {
                    let mut error = rt::room!(String__Utf8Value);
                    String__Utf8Value::ctor(
                        &raw mut error,
                        v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut Value::ToString(
                            Local_Value::op_arrow(&TryCatch::Exception(&raw const try_catch)),
                            TestWithContext::context(this as *const TestWithContext),
                        ))),
                    );
                    let _error_3 = rt::guard(&raw mut error);
                    V8_Fatal(
                        c"Unexpected exception thrown during %s:\n\t%s\n".as_ptr(),
                        rt::va!(op, String__Utf8Value::op_deref(&raw mut error)),
                    );
                }
                let fun = MaybeLocal_Function::ToLocalChecked(&raw mut maybe_fun);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!fun.base.base.IsEmpty()),
                        expected_result: true,
                    };
                    let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_25, Message);
                            rt::temp!(t_28, string);
                            rt::temp!(t_27, AssertHelper);
                            Message::ctor(t_25.p());
                            let a_26 = t_25.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_27.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                725,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_28.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!fun.IsEmpty()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_28.live()
                                }),
                            );
                            AssertHelper::op_assign(t_27.live(), a_26);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!TryCatch::HasCaught(&raw const try_catch)),
                        expected_result: true,
                    };
                    let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_29, Message);
                            rt::temp!(t_32, string);
                            rt::temp!(t_31, AssertHelper);
                            Message::ctor(t_29.p());
                            let a_30 = t_29.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_31.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                726,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_32.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!try_catch.HasCaught()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_32.live()
                                }),
                            );
                            AssertHelper::op_assign(t_31.live(), a_30);
                        }
                    }
                }
                Function::SetName(
                    Local_Function::op_arrow(&raw const fun),
                    v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"onclick".as_ptr()),
                );
                let result = MaybeLocal_String_::ToLocalChecked(&mut Value::ToString(
                    Local_Function::op_arrow(&raw const fun) as *const Value,
                    TestWithContext::context(this as *const TestWithContext),
                ));
                let expected = v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    c"function onclick() {\nreturn 0\n}".as_ptr(),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Maybe_bool::FromJust(&mut Value::Equals(
                            Local_String_::op_arrow(&raw const expected) as *const Value,
                            TestWithContext::context(this as *const TestWithContext),
                            Local_Value::new_String_(result),
                        ))),
                        expected_result: true,
                    };
                    let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_33, Message);
                            rt::temp!(t_36, string);
                            rt::temp!(t_35, AssertHelper);
                            Message::ctor(t_33.p());
                            let a_34 = t_33.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_35.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                    __size_: 50,
                                },
                                735,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_36.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"expected->Equals(context(), result).FromJust()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_36.live()
                                }),
                            );
                            AssertHelper::op_assign(t_35.live(), a_34);
                        }
                    }
                }
            }
        }
    }
}

pub static CompilerTest_CompileFunctionFunctionToString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_CompileFunctionFunctionToString_Test_test_info_() {
    *CompilerTest_CompileFunctionFunctionToString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e007);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileFunctionFunctionToString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    648,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                648,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                648,
            ),
            unique_ptr_e007::release({
                *t_4.p() = make_unique_4c7e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_CompileFunctionFunctionToString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_InvocationCount_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_InvocationCount_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_InvocationCount_Test),
    pub delete: unsafe fn(*mut CompilerTest_InvocationCount_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_InvocationCount_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_InvocationCount_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_InvocationCount_Test),
    pub Setup: unsafe fn(*mut CompilerTest_InvocationCount_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_InvocationCount_Test_VTABLE: rt::Const<
    (rt::VTable<CompilerTest_InvocationCount_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTest_InvocationCount_Test_vtable {
        destroy: CompilerTest_InvocationCount_Test::dtor,
        delete: |p0| unsafe {
            CompilerTest_InvocationCount_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTest_InvocationCount_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTest_InvocationCount_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_InvocationCount_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).lite_mode.to_bool() {
            return;
        }
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"function bar() {};%EnsureFeedbackVectorForFunction(bar);function foo() { return bar(); };%EnsureFeedbackVectorForFunction(foo);foo();".as_ptr());
        let foo =
            Cast_JSFunction_Object_DirectHandle(GetGlobalProperty(c"foo".as_ptr()), SourceLocation::CurrentIfDebug());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"foo->feedback_vector()->invocation_count()".as_ptr(),
                &1,
                &FeedbackVector::invocation_count(
                    JSFunction::feedback_vector(foo.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        753,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"foo()".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"foo->feedback_vector()->invocation_count()".as_ptr(),
                &2,
                &FeedbackVector::invocation_count(
                    JSFunction::feedback_vector(foo.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        755,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"bar()".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"foo->feedback_vector()->invocation_count()".as_ptr(),
                &2,
                &FeedbackVector::invocation_count(
                    JSFunction::feedback_vector(foo.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        757,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"foo(); foo()".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"foo->feedback_vector()->invocation_count()".as_ptr(),
                &4,
                &FeedbackVector::invocation_count(
                    JSFunction::feedback_vector(foo.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        759,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static CompilerTest_InvocationCount_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_InvocationCount_Test_test_info_() {
    *CompilerTest_InvocationCount_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9b17);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvocationCount".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    741,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                741,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                741,
            ),
            unique_ptr_9b17::release({
                *t_4.p() = make_unique_fa34();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_InvocationCount_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_ShallowEagerCompilation_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_ShallowEagerCompilation_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_ShallowEagerCompilation_Test),
    pub delete: unsafe fn(*mut CompilerTest_ShallowEagerCompilation_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_ShallowEagerCompilation_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_ShallowEagerCompilation_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_ShallowEagerCompilation_Test),
    pub Setup: unsafe fn(*mut CompilerTest_ShallowEagerCompilation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_ShallowEagerCompilation_Test_VTABLE: rt::Const<(
    rt::VTable<CompilerTest_ShallowEagerCompilation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTest_ShallowEagerCompilation_Test_vtable {
        destroy: CompilerTest_ShallowEagerCompilation_Test::dtor,
        delete: |p0| unsafe {
            CompilerTest_ShallowEagerCompilation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTest_ShallowEagerCompilation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTest_ShallowEagerCompilation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_ShallowEagerCompilation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let source = v8_TestWithIsolate::NewString(
            this as *mut v8_TestWithIsolate,
            c"function f(x) {  return x + x;}f(2)".as_ptr(),
        );
        let mut script_source = ScriptCompiler_Source::new(
            source,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let script = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut ScriptCompiler::Compile(
            TestWithContext::context(this as *const TestWithContext),
            &raw mut script_source,
            ScriptCompiler::kEagerCompile,
            ScriptCompiler::kNoCacheNoReason,
        ));
        {
            let mut no_compile_expected = rt::room!(DisallowCompilation);
            DisallowCompilation::ctor_Isolate_ptr(
                &raw mut no_compile_expected,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            );
            let _no_compile_expected = rt::guard(&raw mut no_compile_expected);
            let result = MaybeLocal_Value::ToLocalChecked(&mut crate::include::v8_script::Script::Run(
                v8_Local_Script_c65f6::op_arrow(&raw const script),
                TestWithContext::context(this as *const TestWithContext),
            ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"4".as_ptr(),
                    c"result->Int32Value(context()).FromJust()".as_ptr(),
                    &4,
                    &Maybe_i32::FromJust(&mut Value::Int32Value(
                        Local_Value::op_arrow(&raw const result),
                        TestWithContext::context(this as *const TestWithContext),
                    )),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            777,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }
}

pub static CompilerTest_ShallowEagerCompilation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_ShallowEagerCompilation_Test_test_info_() {
    *CompilerTest_ShallowEagerCompilation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1d26);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ShallowEagerCompilation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    762,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                762,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                762,
            ),
            unique_ptr_1d26::release({
                *t_4.p() = make_unique_c777();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_ShallowEagerCompilation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_DeepEagerCompilation_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_DeepEagerCompilation_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_DeepEagerCompilation_Test),
    pub delete: unsafe fn(*mut CompilerTest_DeepEagerCompilation_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_DeepEagerCompilation_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_DeepEagerCompilation_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_DeepEagerCompilation_Test),
    pub Setup: unsafe fn(*mut CompilerTest_DeepEagerCompilation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_DeepEagerCompilation_Test_VTABLE: rt::Const<(
    rt::VTable<CompilerTest_DeepEagerCompilation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTest_DeepEagerCompilation_Test_vtable {
        destroy: CompilerTest_DeepEagerCompilation_Test::dtor,
        delete: |p0| unsafe {
            CompilerTest_DeepEagerCompilation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTest_DeepEagerCompilation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTest_DeepEagerCompilation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_DeepEagerCompilation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let source = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"function f(x) {  function g(x) {    function h(x) {      return x ** x;    }    return h(x) * h(x);  }  return g(x) + g(x);}f(2)".as_ptr());
        let mut script_source = ScriptCompiler_Source::new(
            source,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let script = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut ScriptCompiler::Compile(
            TestWithContext::context(this as *const TestWithContext),
            &raw mut script_source,
            ScriptCompiler::kEagerCompile,
            ScriptCompiler::kNoCacheNoReason,
        ));
        {
            let mut no_compile_expected = rt::room!(DisallowCompilation);
            DisallowCompilation::ctor_Isolate_ptr(
                &raw mut no_compile_expected,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            );
            let _no_compile_expected = rt::guard(&raw mut no_compile_expected);
            let result = MaybeLocal_Value::ToLocalChecked(&mut crate::include::v8_script::Script::Run(
                v8_Local_Script_c65f6::op_arrow(&raw const script),
                TestWithContext::context(this as *const TestWithContext),
            ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"32".as_ptr(),
                    c"result->Int32Value(context()).FromJust()".as_ptr(),
                    &32,
                    &Maybe_i32::FromJust(&mut Value::Int32Value(
                        Local_Value::op_arrow(&raw const result),
                        TestWithContext::context(this as *const TestWithContext),
                    )),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            802,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }
}

pub static CompilerTest_DeepEagerCompilation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_DeepEagerCompilation_Test_test_info_() {
    *CompilerTest_DeepEagerCompilation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_afc0);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeepEagerCompilation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    781,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                781,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                781,
            ),
            unique_ptr_afc0::release({
                *t_4.p() = __Cr_make_unique_46c6_712_846c6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_DeepEagerCompilation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_DeepEagerCompilationPeakMemory_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_DeepEagerCompilationPeakMemory_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_DeepEagerCompilationPeakMemory_Test),
    pub delete: unsafe fn(*mut CompilerTest_DeepEagerCompilationPeakMemory_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_DeepEagerCompilationPeakMemory_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_DeepEagerCompilationPeakMemory_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_DeepEagerCompilationPeakMemory_Test),
    pub Setup:
        unsafe fn(*mut CompilerTest_DeepEagerCompilationPeakMemory_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_DeepEagerCompilationPeakMemory_Test_VTABLE: rt::Const<(
    rt::VTable<CompilerTest_DeepEagerCompilationPeakMemory_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTest_DeepEagerCompilationPeakMemory_Test_vtable {
        destroy: CompilerTest_DeepEagerCompilationPeakMemory_Test::dtor,
        delete: |p0| unsafe {
            CompilerTest_DeepEagerCompilationPeakMemory_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTest_DeepEagerCompilationPeakMemory_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTest_DeepEagerCompilationPeakMemory_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_DeepEagerCompilationPeakMemory_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let source = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"function f() {  function g1() {    function h1() {      function i1() {}      function i2() {}    }    function h2() {      function i1() {}      function i2() {}    }  }  function g2() {    function h1() {      function i1() {}      function i2() {}    }    function h2() {      function i1() {}      function i2() {}    }  }}".as_ptr());
        let mut script_source = ScriptCompiler_Source::new(
            source,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        CompilationCache::DisableScriptAndEval(crate::src::execution::isolate::Isolate::compilation_cache(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
        ));
        let mut heap_statistics = rt::room!(HeapStatistics);
        HeapStatistics::ctor(&raw mut heap_statistics);
        Isolate::GetHeapStatistics(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut heap_statistics,
        );
        let peak_mem_after_init = HeapStatistics::peak_malloced_memory(&raw mut heap_statistics);
        rt::printf(c"peak memory after init:          %8zu\n".as_ptr(), rt::va!(peak_mem_after_init));
        // Peak memory during lazy compilation should converge to the same value
        // (usually after 1-2 iterations).
        let mut peak_mem_after_lazy_compile = vector_usize::__Cr_new_ed013();
        let _peak_mem_after_lazy_compile = rt::guard(&raw mut peak_mem_after_lazy_compile);
        let kNumLazyCompiles: i32 = 5;
        for _ in 0..kNumLazyCompiles {
            v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut ScriptCompiler::Compile(
                TestWithContext::context(this as *const TestWithContext),
                &raw mut script_source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            Isolate::GetHeapStatistics(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut heap_statistics,
            );
            let peak_mem = HeapStatistics::peak_malloced_memory(&raw mut heap_statistics);
            rt::printf(c"peak memory after lazy compile:  %8zu\n".as_ptr(), rt::va!(peak_mem));
            vector_usize::__Cr_push_back_usize_ref_dd770(&raw mut peak_mem_after_lazy_compile, &raw const peak_mem);
        }
        let peak_mem_after_first_lazy_compile =
            *vector_usize::__Cr_op_index_usize_9ebea(&raw mut peak_mem_after_lazy_compile, 0);
        let peak_mem_after_second_to_last_lazy_compile = *vector_usize::__Cr_op_index_usize_9ebea(
            &raw mut peak_mem_after_lazy_compile,
            kNumLazyCompiles.wrapping_sub(2) as usize,
        );
        let peak_mem_after_last_lazy_compile = *vector_usize::__Cr_op_index_usize_9ebea(
            &raw mut peak_mem_after_lazy_compile,
            kNumLazyCompiles.wrapping_sub(1) as usize,
        );
        v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut ScriptCompiler::Compile(
            TestWithContext::context(this as *const TestWithContext),
            &raw mut script_source,
            ScriptCompiler::kEagerCompile,
            ScriptCompiler::kNoCacheNoReason,
        ));
        Isolate::GetHeapStatistics(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut heap_statistics,
        );
        let peak_mem_after_eager_compile = HeapStatistics::peak_malloced_memory(&raw mut heap_statistics);
        rt::printf(c"peak memory after eager compile: %8zu\n".as_ptr(), rt::va!(peak_mem_after_eager_compile));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"peak_mem_after_init".as_ptr(),
                c"peak_mem_after_first_lazy_compile".as_ptr(),
                &raw const peak_mem_after_init,
                &raw const peak_mem_after_first_lazy_compile,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        868,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"peak_mem_after_second_to_last_lazy_compile".as_ptr(),
                c"peak_mem_after_last_lazy_compile".as_ptr(),
                &raw const peak_mem_after_second_to_last_lazy_compile,
                &raw const peak_mem_after_last_lazy_compile,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        870,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"peak_mem_after_last_lazy_compile".as_ptr(),
                c"peak_mem_after_eager_compile".as_ptr(),
                &raw const peak_mem_after_last_lazy_compile,
                &raw const peak_mem_after_eager_compile,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        871,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"peak_mem_after_eager_compile - peak_mem_after_last_lazy_compile".as_ptr(),
                c"peak_mem_after_last_lazy_compile".as_ptr(),
                &peak_mem_after_eager_compile.wrapping_sub(peak_mem_after_last_lazy_compile),
                &raw const peak_mem_after_last_lazy_compile,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        875,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static CompilerTest_DeepEagerCompilationPeakMemory_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilerTest_DeepEagerCompilationPeakMemory_Test_test_info_() {
    *CompilerTest_DeepEagerCompilationPeakMemory_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2870);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeepEagerCompilationPeakMemory".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    806,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                806,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                806,
            ),
            unique_ptr_2870::release({
                *t_4.p() = make_unique_c68a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_DeepEagerCompilationPeakMemory_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_FailedConcurrentCompileReleasesZones_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_FailedConcurrentCompileReleasesZones_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_FailedConcurrentCompileReleasesZones_Test),
    pub delete: unsafe fn(*mut CompilerTest_FailedConcurrentCompileReleasesZones_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_FailedConcurrentCompileReleasesZones_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_FailedConcurrentCompileReleasesZones_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_FailedConcurrentCompileReleasesZones_Test),
    pub Setup: unsafe fn(
        *mut CompilerTest_FailedConcurrentCompileReleasesZones_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_FailedConcurrentCompileReleasesZones_Test_VTABLE: rt::Const<(
    rt::VTable<CompilerTest_FailedConcurrentCompileReleasesZones_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTest_FailedConcurrentCompileReleasesZones_Test_vtable {
        destroy: CompilerTest_FailedConcurrentCompileReleasesZones_Test::dtor,
        delete: |p0| unsafe {
            CompilerTest_FailedConcurrentCompileReleasesZones_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTest_FailedConcurrentCompileReleasesZones_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTest_FailedConcurrentCompileReleasesZones_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_FailedConcurrentCompileReleasesZones_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).turbofan.to_bool()
            || !crate::src::execution::isolate::Isolate::concurrent_recompilation_enabled(
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            )
        {
            return;
        }
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).compilation_cache, false);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).use_osr, false);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).parallel_compile_tasks_for_eager_toplevel, false);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).parallel_compile_tasks_for_lazy, false);
        FlagValue_const_i8_ptr::Set(&raw mut (*v8_flags.p()).turbo_filter, c"wide_target".as_ptr());
        FlagValue_const_i8_ptr::Set(&raw mut (*v8_flags.p()).maglev_filter, c"wide_target".as_ptr());
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).baseline_batch_compilation, false);
        // Keeping 1100 distinct values live across an earlier non-inlined call `cb()`
        // forces > 1024 spill slots (> 4KB on both 32-bit and 64-bit targets, even
        // with --turbo-instruction-scheduling), causing register allocation to bail
        // out while keeping bytecode small enough to enter concurrent compilation.
        // Build the source in C++ so no JS helper callbacks tier up concurrently.
        rt::large!(js_stream, ostringstream);
        ostringstream::ctor(js_stream);
        let _js_stream = rt::guard(js_stream);
        op_shl_char_traits_i8_i8_ptr(js_stream as *mut ostream, c"{\n  function cb() { return arguments.length; }\n  %NeverOptimizeFunction(cb);\n  function wide_target(x, p) {\n    let result = 0;\n    for (let i = 0; i < 10; ++i) {\n      if (x < 0) {\n".as_ptr());
        for k in 0..1100i32 {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(js_stream as *mut ostream, c"        const v".as_ptr()),
                            k,
                        ),
                        c" = p ^ ".as_ptr(),
                    ),
                    k.wrapping_add(1),
                ),
                c";\n".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(js_stream as *mut ostream, c"        cb();\n        return cb(".as_ptr());
        for k in 0..1100i32 {
            if k > 0 {
                op_shl_char_traits_i8_i8_ptr(js_stream as *mut ostream, c",".as_ptr());
            }
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(js_stream as *mut ostream, c"v".as_ptr()), k);
        }
        op_shl_char_traits_i8_i8_ptr(js_stream as *mut ostream, c");\n      }\n      result = (x + i) | 0;\n    }\n    return result;\n  }\n  %PrepareFunctionForOptimization(wide_target);\n  wide_target(-1, 1);\n  wide_target(1, 1);\n  globalThis.wide_target = wide_target;\n}\n".as_ptr());
        let mut js_source = rt::room!(string);
        ostringstream::str__const(&raw mut js_source, js_stream);
        let _js_source = rt::guard(&raw mut js_source);
        let prepare_wide_target = CompilerTest_FailedConcurrentCompileReleasesZones_Test_TestBody_Lambda {
            this_: this,
            js_source: &raw const js_source,
        };
        {
            let mut maglev = rt::room!(FlagScope_bool);
            FlagScope_bool::ctor(&raw mut maglev, &raw mut (*v8_flags.p()).maglev, false);
            let _maglev = rt::guard(&raw mut maglev);
            {
                let mut t_1 = rt::room!([bool; 2]);
                *(&raw mut t_1 as *mut bool) = false;
                *(&raw mut t_1 as *mut bool).add(1) = true;
                let range_1 = initializer_list_bool { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
                for turbolev in rt::values(range_1.begin(), range_1.end()) {
                    let mut turbolev_scope = rt::room!(FlagScope_bool);
                    FlagScope_bool::ctor(&raw mut turbolev_scope, &raw mut (*v8_flags.p()).turbolev, turbolev);
                    let _turbolev_scope = rt::guard(&raw mut turbolev_scope);
                    let _scope =
                        rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
                    let wide = CompilerTest_FailedConcurrentCompileReleasesZones_Test_TestBody_Lambda::call(
                        &raw const prepare_wide_target,
                    );
                    OptimizingCompileDispatcher::set_finalize(
                        crate::src::execution::isolate::Isolate::optimizing_compile_dispatcher(
                            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        ),
                        false,
                    );
                    Compiler::CompileOptimized(
                        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        wide,
                        concurrency_mode::kConcurrent,
                        code_kind::TURBOFAN_JS,
                    );
                    OptimizingCompileDispatcher::WaitUntilCompilationJobsDone(
                        crate::src::execution::isolate::Isolate::optimizing_compile_dispatcher(
                            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        ),
                    );
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(OptimizingCompileDispatcher::HasJobs(
                                crate::src::execution::isolate::Isolate::optimizing_compile_dispatcher(
                                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                                ),
                            )),
                            expected_result: true,
                        };
                        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_5, string);
                                rt::temp!(t_4, AssertHelper);
                                Message::ctor(t_2.p());
                                let a_3 = t_2.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_4.p(),
                                    TestPartResult::kFatalFailure,
                                    string_view {
                                        __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                        __size_: 50,
                                    },
                                    961,
                                    string::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_5.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"i_isolate()->optimizing_compile_dispatcher()->HasJobs()".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_5.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_4.live(), a_3);
                            }
                            return;
                        }
                    }
                    v8_TestWithIsolate::InvokeMajorGC(
                        this as *mut v8_TestWithIsolate,
                        std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
                    );
                    let queued_zone_bytes =
                        AccountingAllocator::GetCurrentMemoryUsage(crate::src::execution::isolate::Isolate::allocator(
                            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        ));
                    OptimizingCompileDispatcher::InstallOptimizedFunctions(
                        crate::src::execution::isolate::Isolate::optimizing_compile_dispatcher(
                            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        ),
                    );
                    OptimizingCompileDispatcher::set_finalize(
                        crate::src::execution::isolate::Isolate::optimizing_compile_dispatcher(
                            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        ),
                        true,
                    );
                    let finalized_zone_bytes =
                        AccountingAllocator::GetCurrentMemoryUsage(crate::src::execution::isolate::Isolate::allocator(
                            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        ));
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_usize_usize(
                            &raw mut gtest_ar,
                            c"queued_zone_bytes".as_ptr(),
                            c"finalized_zone_bytes".as_ptr(),
                            &raw const queued_zone_bytes,
                            &raw const finalized_zone_bytes,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_6, Message);
                                rt::temp!(t_8, AssertHelper);
                                Message::ctor(t_6.p());
                                let a_7 = t_6.live() as *const Message;
                                AssertHelper::ctor(
                                    t_8.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                    969,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_8.live(), a_7);
                            }
                        }
                    }
                }
            }
        }
        if MaglevConcurrentDispatcher::is_enabled(
            crate::src::execution::isolate::Isolate::maglev_concurrent_dispatcher(v8_TestWithIsolate::i_isolate(
                this as *const v8_TestWithIsolate,
            )),
        ) {
            let mut maglev = rt::room!(FlagScope_bool);
            FlagScope_bool::ctor(&raw mut maglev, &raw mut (*v8_flags.p()).maglev, true);
            let _maglev_2 = rt::guard(&raw mut maglev);
            let mut destroy_sync = rt::room!(FlagScope_bool);
            FlagScope_bool::ctor(&raw mut destroy_sync, &raw mut (*v8_flags.p()).maglev_destroy_on_background, false);
            let _destroy_sync = rt::guard(&raw mut destroy_sync);
            let _scope_2 = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
            let wide = CompilerTest_FailedConcurrentCompileReleasesZones_Test_TestBody_Lambda::call(
                &raw const prepare_wide_target,
            );
            Compiler::CompileOptimized(
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                wide,
                concurrency_mode::kConcurrent,
                code_kind::MAGLEV,
            );
            MaglevConcurrentDispatcher::AwaitCompileJobs(
                crate::src::execution::isolate::Isolate::maglev_concurrent_dispatcher(v8_TestWithIsolate::i_isolate(
                    this as *const v8_TestWithIsolate,
                )),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(JSFunction::tiering_in_progress(
                        wide.op_arrow().op_arrow().op_arrow(),
                    )),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_12, string);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_11.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            984,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_12.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"wide->tiering_in_progress()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_12.live()
                            }),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                    return;
                }
            }
            v8_TestWithIsolate::InvokeMajorGC(
                this as *mut v8_TestWithIsolate,
                std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
            );
            let queued_zone_bytes =
                AccountingAllocator::GetCurrentMemoryUsage(crate::src::execution::isolate::Isolate::allocator(
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                ));
            MaglevConcurrentDispatcher::FinalizeFinishedJobs(
                crate::src::execution::isolate::Isolate::maglev_concurrent_dispatcher(v8_TestWithIsolate::i_isolate(
                    this as *const v8_TestWithIsolate,
                )),
            );
            StackGuard::ClearInstallMaglevCode(crate::src::execution::isolate::Isolate::stack_guard(
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            ));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(JSFunction::tiering_in_progress(
                        wide.op_arrow().op_arrow().op_arrow(),
                    )),
                    expected_result: false,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_16, string);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size_: 50,
                            },
                            990,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_16.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"wide->tiering_in_progress()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_16.live()
                            }),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
            let finalized_zone_bytes =
                AccountingAllocator::GetCurrentMemoryUsage(crate::src::execution::isolate::Isolate::allocator(
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"queued_zone_bytes".as_ptr(),
                    c"finalized_zone_bytes".as_ptr(),
                    &raw const queued_zone_bytes,
                    &raw const finalized_zone_bytes,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_17, Message);
                        rt::temp!(t_19, AssertHelper);
                        Message::ctor(t_17.p());
                        let a_18 = t_17.live() as *const Message;
                        AssertHelper::ctor(
                            t_19.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            993,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_19.live(), a_18);
                    }
                }
            }
        }
    }
}

pub static CompilerTest_FailedConcurrentCompileReleasesZones_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CompilerTest_FailedConcurrentCompileReleasesZones_Test_test_info_() {
    *CompilerTest_FailedConcurrentCompileReleasesZones_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ba04);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FailedConcurrentCompileReleasesZones".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    878,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                878,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                878,
            ),
            unique_ptr_ba04::release({
                *t_4.p() = make_unique_f063();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_FailedConcurrentCompileReleasesZones_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_FailedConcurrentCompileReleasesZones_Test_TestBody_Lambda {
    pub this_: *mut CompilerTest_FailedConcurrentCompileReleasesZones_Test,
    pub js_source: *const string,
}

impl CompilerTest_FailedConcurrentCompileReleasesZones_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> DirectHandle_JSFunction {
        let mut no_turbo = rt::room!(FlagScope_const_i8_ptr);
        FlagScope_const_i8_ptr::ctor(&raw mut no_turbo, &raw mut (*v8_flags.p()).turbo_filter, c"~".as_ptr());
        let _no_turbo = rt::guard(&raw mut no_turbo);
        let mut no_maglev = rt::room!(FlagScope_const_i8_ptr);
        FlagScope_const_i8_ptr::ctor(&raw mut no_maglev, &raw mut (*v8_flags.p()).maglev_filter, c"~".as_ptr());
        let _no_maglev = rt::guard(&raw mut no_maglev);
        v8_TestWithIsolate::RunJS((*this).this_ as *mut v8_TestWithIsolate, string::c_str((*this).js_source));
        crate::src::execution::isolate::Isolate::WaitForConcurrentOptimizationJobs(v8_TestWithIsolate::i_isolate(
            (*this).this_ as *const v8_TestWithIsolate,
        ));
        Cast_JSFunction_Object_DirectHandle(
            GetGlobalProperty(c"wide_target".as_ptr()),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

// Dummy external source stream which returns the whole source in one go.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummySourceStream {
    pub base: ScriptCompiler_ExternalSourceStream,
    pub source_length_: i32,
    pub source_buffer_: *const i8,
    pub done_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummySourceStream_vtable {
    pub destroy: unsafe fn(*mut DummySourceStream),
    pub delete: unsafe fn(*mut DummySourceStream),
    pub GetMoreData: unsafe fn(*mut DummySourceStream, *mut *const u8) -> usize,
}

pub static DummySourceStream_VTABLE: rt::Const<(rt::VTable<DummySourceStream_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DummySourceStream_vtable {
            destroy: DummySourceStream::dtor,
            delete: |p0| unsafe {
                DummySourceStream::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetMoreData: DummySourceStream::GetMoreData,
        },
    },));

impl DummySourceStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ScriptCompiler_ExternalSourceStream::dtor(this as *mut ScriptCompiler_ExternalSourceStream);
    }

    #[inline]
    pub unsafe fn new(source: *const i8) -> Self {
        let mut this = Self {
            base: ScriptCompiler_ExternalSourceStream::new(),
            source_length_: 0,
            source_buffer_: std::ptr::null::<i8>(),
            done_: false,
        };
        this.base.base.vptr = &raw const DummySourceStream_VTABLE.0.0.slots as *const rt::Table;
        this.source_length_ = rt::strlen(source) as i32;
        this.source_buffer_ = source;
        this
    }

    #[inline]
    pub unsafe fn GetMoreData(this: *mut Self, dest: *mut *const u8) -> usize {
        if (*this).done_ {
            return 0;
        }
        let n_1 = (*this).source_length_.wrapping_add(1) as usize;
        let buf: *mut u8 = rt::operator_new(rt::array_size::<u8>(n_1, 0)) as *mut u8;
        rt::memcpy(
            buf as *mut rt::c_void,
            (*this).source_buffer_ as *const rt::c_void,
            (*this).source_length_.wrapping_add(1) as usize,
        );
        *dest = buf;
        (*this).done_ = true;
        (*this).source_length_ as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_ProfilerEnabledDuringBackgroundCompile_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTest_ProfilerEnabledDuringBackgroundCompile_Test_vtable {
    pub destroy: unsafe fn(*mut CompilerTest_ProfilerEnabledDuringBackgroundCompile_Test),
    pub delete: unsafe fn(*mut CompilerTest_ProfilerEnabledDuringBackgroundCompile_Test),
    pub SetUp: unsafe fn(*mut CompilerTest_ProfilerEnabledDuringBackgroundCompile_Test),
    pub TearDown: unsafe fn(*mut CompilerTest_ProfilerEnabledDuringBackgroundCompile_Test),
    pub TestBody: unsafe fn(*mut CompilerTest_ProfilerEnabledDuringBackgroundCompile_Test),
    pub Setup: unsafe fn(
        *mut CompilerTest_ProfilerEnabledDuringBackgroundCompile_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilerTest_ProfilerEnabledDuringBackgroundCompile_Test_VTABLE: rt::Const<(
    rt::VTable<CompilerTest_ProfilerEnabledDuringBackgroundCompile_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilerTest_ProfilerEnabledDuringBackgroundCompile_Test_vtable {
        destroy: CompilerTest_ProfilerEnabledDuringBackgroundCompile_Test::dtor,
        delete: |p0| unsafe {
            CompilerTest_ProfilerEnabledDuringBackgroundCompile_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilerTest_ProfilerEnabledDuringBackgroundCompile_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilerTest_ProfilerEnabledDuringBackgroundCompile_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CompilerTest_ProfilerEnabledDuringBackgroundCompile_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let source: *const i8 = c"var a = 0;".as_ptr();
        let mut streamed_source = rt::room!(ScriptCompiler_StreamedSource);
        ScriptCompiler_StreamedSource::ctor_unique_ptr_ExternalSourceStream(
            &raw mut streamed_source,
            unique_ptr_ExternalSourceStream::new_c4c6(
                &mut rt::scoped(make_unique_DummySourceStream_i8_ptr_ref_0(source)).0,
            ),
            ScriptCompiler_StreamedSource::UTF8,
        );
        let _streamed_source = rt::guard(&raw mut streamed_source);
        let mut task = unique_ptr_ScriptStreamingTask::new_3768(ScriptCompiler::StartStreaming(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut streamed_source,
            script_type::kClassic,
            ScriptCompiler::kNoCompileOptions,
            None,
            std::ptr::null_mut::<rt::c_void>(),
        ));
        let _task = rt::guard(&raw mut task);
        // Run the background compilation task. DummySourceStream::GetMoreData won't
        // block, so it's OK to just join the background task.
        StreamerThread::StartThreadForTaskAndJoin(task.get());
        // Enable the CPU profiler.
        let cpu_profiler = CpuProfiler::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            kStandardNaming,
            kLazyLogging,
        );
        let profile = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"profile".as_ptr());
        CpuProfiler::StartProfiling(cpu_profiler, profile, false);
        // Finalize the background compilation task ensuring it completed
        // successfully.
        let script: v8_Local_Script_c65f6 = {
            let mut t_1 = rt::room!(ScriptOrigin);
            v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut ScriptCompiler::Compile_StreamedSource_ptr(
                Isolate::GetCurrentContext(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)),
                &raw mut streamed_source,
                v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, source),
                {
                    ScriptOrigin::ctor(
                        &raw mut t_1,
                        Local_Value::new_String_(v8_TestWithIsolate::NewString(
                            this as *mut v8_TestWithIsolate,
                            c"foo".as_ptr(),
                        )),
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
                    &raw mut t_1
                },
            ))
        };
        let obj = DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(
            Utils::v8_OpenDirectHandle_Script_ptr_bool_c5fad(v8_Local_Script_c65f6::op_deref(&raw const script), false),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::AreSourcePositionsAvailable_Isolate(
                    JSFunction::shared(
                        Cast_JSFunction_Object_Tagged(obj.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                    )
                    .op_arrow(),
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size_: 50,
                        },
                        1060,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i::Cast<i::JSFunction>(*obj)->shared()->AreSourcePositionsAvailable( i_isolate())"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        CpuProfiler::StopProfiling(cpu_profiler, profile);
    }
}

pub static CompilerTest_ProfilerEnabledDuringBackgroundCompile_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CompilerTest_ProfilerEnabledDuringBackgroundCompile_Test_test_info_() {
    *CompilerTest_ProfilerEnabledDuringBackgroundCompile_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6c43);
        string::ctor_0(t_1.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ProfilerEnabledDuringBackgroundCompile".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1030,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                1030,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                1030,
            ),
            unique_ptr_6c43::release({
                *t_4.p() = make_unique_79db();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTest_ProfilerEnabledDuringBackgroundCompile_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundMergeTest_GCDuringMerge_Test {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundMergeTest_GCDuringMerge_Test_vtable {
    pub destroy: unsafe fn(*mut BackgroundMergeTest_GCDuringMerge_Test),
    pub delete: unsafe fn(*mut BackgroundMergeTest_GCDuringMerge_Test),
    pub SetUp: unsafe fn(*mut BackgroundMergeTest_GCDuringMerge_Test),
    pub TearDown: unsafe fn(*mut BackgroundMergeTest_GCDuringMerge_Test),
    pub TestBody: unsafe fn(*mut BackgroundMergeTest_GCDuringMerge_Test),
    pub Setup: unsafe fn(*mut BackgroundMergeTest_GCDuringMerge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BackgroundMergeTest_GCDuringMerge_Test_VTABLE: rt::Const<(
    rt::VTable<BackgroundMergeTest_GCDuringMerge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundMergeTest_GCDuringMerge_Test_vtable {
        destroy: BackgroundMergeTest_GCDuringMerge_Test::dtor,
        delete: |p0| unsafe {
            BackgroundMergeTest_GCDuringMerge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BackgroundMergeTest_GCDuringMerge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BackgroundMergeTest_GCDuringMerge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const BackgroundMergeTest_GCDuringMerge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).verify_code_merge, true);
        let _handle_scope = rt::scoped(crate::src::handles::handles::HandleScope::new(TestWithNativeContext::isolate(
            this as *const TestWithNativeContext,
        )));
        let source: *const i8 = c"f = (function f(x) {  let b = x;  return function g() {    return function h() {      return b;    }  }})".as_ptr();
        let mut source_string: Handle_String_ = Factory::NewStringFromUtf8(
            crate::src::execution::isolate::Isolate::factory(TestWithNativeContext::isolate(
                this as *const TestWithNativeContext,
            )),
            string_view::__Cr_new_i8_ptr_1bb49(source),
            allocation_type::kYoung,
        )
        .ToHandleChecked();
        let kTopLevelId: i32 = 0;
        let kFId: i32 = 1;
        let kGId: i32 = 2;
        let kHId: i32 = 3;
        // Compile the script once to warm up the compilation cache.
        let mut old_g = Handle_JSFunction::new();
        BackgroundMergeTest_GCDuringMerge_Test_TestBody_Lambda::call(
            &BackgroundMergeTest_GCDuringMerge_Test_TestBody_Lambda {
                this_: this,
                source_string: &raw mut source_string,
                old_g: &raw mut old_g,
            },
        );
        let old_script = Handle_Script::new_Tagged_Script_Isolate_ptr(
            Cast_Script_HeapObject_Tagged(
                SharedFunctionInfo::script(JSFunction::shared(old_g.op_arrow().op_arrow()).op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        // Make sure bytecode is cleared...
        for _ in 0..3i32 {
            // We need to invoke GC without stack, otherwise some objects may not be
            // reclaimed because of conservative stack scanning.
            let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                &raw mut no_stack_scanning,
                crate::src::execution::isolate::Isolate::heap(TestWithNativeContext::isolate(
                    this as *const TestWithNativeContext,
                )),
            );
            let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
            v8_TestWithIsolate::InvokeMajorGC(
                this as *mut v8_TestWithIsolate,
                std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
            );
        }
        rt::check!(
            !JSFunction::is_compiled(
                old_g.op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(TestWithNativeContext::isolate(this as *const TestWithNativeContext))
            ),
            V8_Fatal,
            c"!old_g->is_compiled(isolate())"
        );
        rt::check!(
            TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                Script::infos(old_script.op_arrow().op_arrow()).op_arrow()
                    as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                kTopLevelId as u32
            )
            .base
            .IsCleared(),
            V8_Fatal,
            c"old_script->infos()->get(kTopLevelId).IsCleared()"
        );
        rt::check!(
            !TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                Script::infos(old_script.op_arrow().op_arrow()).op_arrow()
                    as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                kFId as u32
            )
            .base
            .IsCleared(),
            V8_Fatal,
            c"!old_script->infos()->get(kFId).IsCleared()"
        );
        rt::check!(
            !TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                Script::infos(old_script.op_arrow().op_arrow()).op_arrow()
                    as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                kGId as u32
            )
            .base
            .IsCleared(),
            V8_Fatal,
            c"!old_script->infos()->get(kGId).IsCleared()"
        );
        rt::check!(
            TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                Script::infos(old_script.op_arrow().op_arrow()).op_arrow()
                    as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                kHId as u32
            )
            .base
            .IsCleared(),
            V8_Fatal,
            c"old_script->infos()->get(kHId).IsCleared()"
        );
        // Copy the old_script_infos WeakFixedArray, so that we can inspect it after
        // the merge mutated the original.
        let unmutated_old_script_list = Factory::CopyWeakFixedArray(
            crate::src::execution::isolate::Isolate::factory(TestWithNativeContext::isolate(
                this as *const TestWithNativeContext,
            )),
            direct_handle_WeakFixedArray(
                Script::infos(old_script.op_arrow().op_arrow()),
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            ),
        );
        {
            let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(TestWithNativeContext::isolate(
                this as *const TestWithNativeContext,
            )));
            let mut streamed_source = rt::room!(ScriptStreamingData);
            ScriptStreamingData::ctor(
                &raw mut streamed_source,
                unique_ptr_ExternalSourceStreamBase::new_c689(
                    &mut rt::scoped(make_unique_DummySourceStream_i8_ptr_ref_0(source)).0,
                ),
                ScriptCompiler_StreamedSource::UTF8,
            );
            let _streamed_source = rt::guard(&raw mut streamed_source);
            let mut details = ScriptCompiler_CompilationDetails::new();
            unique_ptr_BackgroundCompileTask::op_assign(
                &raw mut streamed_source.task,
                &mut rt::scoped(make_unique_9711(
                    &raw mut streamed_source,
                    TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                    script_type::kClassic,
                    ScriptCompiler::kNoCompileOptions,
                    &raw mut details,
                ))
                .0,
            );
            BackgroundCompileTask::RunOnMainThread(
                streamed_source.task.op_arrow(),
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            );
            let mut top_level_sfi = DirectHandle_SharedFunctionInfo::new();
            {
                // Use a manual GC scope, because we want to test a GC in a very precise
                // spot in the merge.
                let mut manual_gc = rt::room!(ManualGCScope);
                ManualGCScope::ctor(
                    &raw mut manual_gc,
                    TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                );
                let _manual_gc = rt::guard(&raw mut manual_gc);
                rt::check!(
                    !TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                        Script::infos(old_script.op_arrow().op_arrow()).op_arrow()
                            as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                        kGId as u32
                    )
                    .base
                    .IsCleared(),
                    V8_Fatal,
                    c"!old_script->infos()->get(kGId).IsCleared()"
                );
                rt::check!(
                    !TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                        unmutated_old_script_list.op_arrow().op_arrow().op_arrow()
                            as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                        kGId as u32
                    )
                    .base
                    .IsCleared(),
                    V8_Fatal,
                    c"!unmutated_old_script_list->get(kGId).IsCleared()"
                );
                Handle_JSFunction::PatchValue(&raw mut old_g, Tagged_JSFunction::new());
                rt::check!(
                    !TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                        Script::infos(old_script.op_arrow().op_arrow()).op_arrow()
                            as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                        kFId as u32
                    )
                    .base
                    .IsCleared(),
                    V8_Fatal,
                    c"!old_script->infos()->get(kFId).IsCleared()"
                );
                BackgroundMergeTask::ForceGCDuringNextMergeForTesting();
                top_level_sfi = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(
                    BackgroundCompileTask::FinalizeScript(
                        streamed_source.task.op_arrow(),
                        TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                        DirectHandle_String_::new_String_(source_string),
                        &ScriptDetails::new(),
                        MaybeDirectHandle_Script::new_Script(old_script),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    !TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                        Script::infos(old_script.op_arrow().op_arrow()).op_arrow()
                            as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                        kFId as u32
                    )
                    .base
                    .IsCleared(),
                    V8_Fatal,
                    c"!old_script->infos()->get(kFId).IsCleared()"
                );
            }
            let _cmp = CmpEQImpl_deaa(
                SharedFunctionInfo::script(top_level_sfi.op_arrow().op_arrow().op_arrow()),
                old_script.op_deref(),
            );
            rt::check!(_cmp, V8_Fatal, c"top_level_sfi->script() == *old_script");
            let top_level: DirectHandle_JSFunction = {
                let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
                Factory_JSFunctionBuilder::ctor(
                    &raw mut t_1,
                    TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                    top_level_sfi,
                    DirectHandle_Context::new_NativeContext(crate::src::execution::isolate::Isolate::native_context(
                        TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                    )),
                );
                DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(&raw mut t_1))
            };
            let global = DirectHandle_JSObject::new_Tagged_JSObject(
                Tagged_JSObject::new_JSGlobalObject(Context::global_object(
                    crate::src::execution::isolate::Isolate::context(TestWithNativeContext::isolate(
                        this as *const TestWithNativeContext,
                    ))
                    .op_arrow(),
                )),
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            );
            let f = DirectHandle_JSFunction::new_JSFunction(Cast_JSFunction_Object_Handle(
                JSReceiver::GetProperty(
                    TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                    DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(global),
                    c"f".as_ptr(),
                )
                .ToHandleChecked(),
                SourceLocation::CurrentIfDebug(),
            ));
            // Execute f to get g's SFI (no g bytecode yet)
            let g = DirectHandle_JSFunction::new_JSFunction(Cast_JSFunction_Object_Handle(
                Execution::Call(
                    TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                    DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(f),
                    DirectHandle_Object::new_JSObject_DirectHandle_JSObject(global),
                    Vector_const_DirectHandle_Object::new(),
                )
                .ToHandleChecked(),
                SourceLocation::CurrentIfDebug(),
            ));
            rt::check!(
                !JSFunction::is_compiled(
                    g.op_arrow().op_arrow().op_arrow(),
                    IsolateForSandbox::new_Isolate(TestWithNativeContext::isolate(
                        this as *const TestWithNativeContext
                    ))
                ),
                V8_Fatal,
                c"!g->is_compiled(isolate())"
            );
            // Execute g's SFI to initialize g's bytecode, and to get h.
            let h = DirectHandle_JSFunction::new_JSFunction(Cast_JSFunction_Object_Handle(
                Execution::Call(
                    TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                    DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(g),
                    DirectHandle_Object::new_JSObject_DirectHandle_JSObject(global),
                    Vector_const_DirectHandle_Object::new(),
                )
                .ToHandleChecked(),
                SourceLocation::CurrentIfDebug(),
            ));
            rt::check!(
                JSFunction::is_compiled(
                    g.op_arrow().op_arrow().op_arrow(),
                    IsolateForSandbox::new_Isolate(TestWithNativeContext::isolate(
                        this as *const TestWithNativeContext
                    ))
                ),
                V8_Fatal,
                c"g->is_compiled(isolate())"
            );
            rt::check!(
                !JSFunction::is_compiled(
                    h.op_arrow().op_arrow().op_arrow(),
                    IsolateForSandbox::new_Isolate(TestWithNativeContext::isolate(
                        this as *const TestWithNativeContext
                    ))
                ),
                V8_Fatal,
                c"!h->is_compiled(isolate())"
            );
            let _cmp = CmpEQImpl_i32_i32(
                SharedFunctionInfo::function_literal_id(
                    JSFunction::shared(top_level.op_arrow().op_arrow().op_arrow()).op_arrow(),
                    kRelaxedLoad,
                ),
                kTopLevelId,
            );
            rt::check!(_cmp, V8_Fatal, c"top_level->shared()->function_literal_id(kRelaxedLoad) == kTopLevelId");
            let _cmp = CmpEQImpl_i32_i32(
                SharedFunctionInfo::function_literal_id(
                    JSFunction::shared(f.op_arrow().op_arrow().op_arrow()).op_arrow(),
                    kRelaxedLoad,
                ),
                kFId,
            );
            rt::check!(_cmp, V8_Fatal, c"f->shared()->function_literal_id(kRelaxedLoad) == kFId");
            let _cmp = CmpEQImpl_i32_i32(
                SharedFunctionInfo::function_literal_id(
                    JSFunction::shared(g.op_arrow().op_arrow().op_arrow()).op_arrow(),
                    kRelaxedLoad,
                ),
                kGId,
            );
            rt::check!(_cmp, V8_Fatal, c"g->shared()->function_literal_id(kRelaxedLoad) == kGId");
            let _cmp = CmpEQImpl_i32_i32(
                SharedFunctionInfo::function_literal_id(
                    JSFunction::shared(h.op_arrow().op_arrow().op_arrow()).op_arrow(),
                    kRelaxedLoad,
                ),
                kHId,
            );
            rt::check!(_cmp, V8_Fatal, c"h->shared()->function_literal_id(kRelaxedLoad) == kHId");
            let _cmp = CmpEQImpl_deaa(
                SharedFunctionInfo::script(JSFunction::shared(top_level.op_arrow().op_arrow().op_arrow()).op_arrow()),
                old_script.op_deref(),
            );
            rt::check!(_cmp, V8_Fatal, c"top_level->shared()->script() == *old_script");
            let _cmp = CmpEQImpl_deaa(
                SharedFunctionInfo::script(JSFunction::shared(f.op_arrow().op_arrow().op_arrow()).op_arrow()),
                old_script.op_deref(),
            );
            rt::check!(_cmp, V8_Fatal, c"f->shared()->script() == *old_script");
            let _cmp = CmpEQImpl_deaa(
                SharedFunctionInfo::script(JSFunction::shared(g.op_arrow().op_arrow().op_arrow()).op_arrow()),
                old_script.op_deref(),
            );
            rt::check!(_cmp, V8_Fatal, c"g->shared()->script() == *old_script");
            let _cmp = CmpEQImpl_deaa(
                SharedFunctionInfo::script(JSFunction::shared(h.op_arrow().op_arrow().op_arrow()).op_arrow()),
                old_script.op_deref(),
            );
            rt::check!(_cmp, V8_Fatal, c"h->shared()->script() == *old_script");
            let _cmp = CmpEQImpl_62a1(
                MakeWeak_SharedFunctionInfo(JSFunction::shared(top_level.op_arrow().op_arrow().op_arrow())),
                TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                    Script::infos(old_script.op_arrow().op_arrow()).op_arrow()
                        as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                    kTopLevelId as u32,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"MakeWeak(top_level->shared()) == old_script->infos()->get(kTopLevelId)");
            let _cmp = CmpEQImpl_62a1(
                MakeWeak_SharedFunctionInfo(JSFunction::shared(f.op_arrow().op_arrow().op_arrow())),
                TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                    Script::infos(old_script.op_arrow().op_arrow()).op_arrow()
                        as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                    kFId as u32,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"MakeWeak(f->shared()) == old_script->infos()->get(kFId)");
            let _cmp = CmpEQImpl_62a1(
                MakeWeak_SharedFunctionInfo(JSFunction::shared(g.op_arrow().op_arrow().op_arrow())),
                TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                    Script::infos(old_script.op_arrow().op_arrow()).op_arrow()
                        as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                    kGId as u32,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"MakeWeak(g->shared()) == old_script->infos()->get(kGId)");
            let _cmp = CmpEQImpl_62a1(
                MakeWeak_SharedFunctionInfo(JSFunction::shared(h.op_arrow().op_arrow().op_arrow())),
                TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                    Script::infos(old_script.op_arrow().op_arrow()).op_arrow()
                        as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                    kHId as u32,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"MakeWeak(h->shared()) == old_script->infos()->get(kHId)");
            let _cmp = CmpNEImpl_6cc9(
                MakeWeak_SharedFunctionInfo(JSFunction::shared(top_level.op_arrow().op_arrow().op_arrow())),
                TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                    unmutated_old_script_list.op_arrow().op_arrow().op_arrow()
                        as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                    kTopLevelId as u32,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"MakeWeak(top_level->shared()) != unmutated_old_script_list->get(kTopLevelId)");
            let _cmp = CmpEQImpl_62a1(
                MakeWeak_SharedFunctionInfo(JSFunction::shared(f.op_arrow().op_arrow().op_arrow())),
                TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                    unmutated_old_script_list.op_arrow().op_arrow().op_arrow()
                        as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                    kFId as u32,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"MakeWeak(f->shared()) == unmutated_old_script_list->get(kFId)");
            let _cmp = CmpEQImpl_62a1(
                MakeWeak_SharedFunctionInfo(JSFunction::shared(g.op_arrow().op_arrow().op_arrow())),
                TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                    unmutated_old_script_list.op_arrow().op_arrow().op_arrow()
                        as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                    kGId as u32,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"MakeWeak(g->shared()) == unmutated_old_script_list->get(kGId)");
            let _cmp = CmpNEImpl_6cc9(
                MakeWeak_SharedFunctionInfo(JSFunction::shared(h.op_arrow().op_arrow().op_arrow())),
                TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                    unmutated_old_script_list.op_arrow().op_arrow().op_arrow()
                        as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                    kHId as u32,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"MakeWeak(h->shared()) != unmutated_old_script_list->get(kHId)");
        }
    }
}

pub static BackgroundMergeTest_GCDuringMerge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BackgroundMergeTest_GCDuringMerge_Test_test_info_() {
    *BackgroundMergeTest_GCDuringMerge_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c974);
        string::ctor_0(t_1.p(), c"BackgroundMergeTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GCDuringMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1068,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                1068,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                1068,
            ),
            unique_ptr_c974::release({
                *t_4.p() = make_unique_8601();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BackgroundMergeTest_GCDuringMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundMergeTest_GCDuringMerge_Test_TestBody_Lambda {
    pub this_: *mut BackgroundMergeTest_GCDuringMerge_Test,
    pub source_string: *mut Handle_String_,
    pub old_g: *mut Handle_JSFunction,
}

impl BackgroundMergeTest_GCDuringMerge_Test_TestBody_Lambda {
    #[inline(never)]
    pub unsafe fn call(this: *const Self) {
        // Compile in a new handle scope inside a non-inlined function, so that the
        // script can die while select inner functions stay alive.
        let mut scope = crate::src::handles::handles::HandleScope::new(TestWithNativeContext::isolate(
            (*this).this_ as *const TestWithNativeContext,
        ));
        let _scope = rt::guard(&raw mut scope);
        let mut compilation_details = ScriptCompiler_CompilationDetails::new();
        let top_level_sfi: DirectHandle_SharedFunctionInfo = Compiler::GetSharedFunctionInfoForScript(
            TestWithNativeContext::isolate((*this).this_ as *const TestWithNativeContext),
            *(*this).source_string,
            &ScriptDetails::new(),
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
            NOT_NATIVES_CODE,
            &raw mut compilation_details,
        )
        .ToHandleChecked();
        let script = Cast_Script_HeapObject_Tagged(
            SharedFunctionInfo::script(top_level_sfi.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(
            !TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                Script::infos(script.op_arrow()).op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                0
            )
            .base
            .IsCleared(),
            V8_Fatal,
            c"!script->infos()->get(kTopLevelId).IsCleared()"
        );
        rt::check!(
            !TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                Script::infos(script.op_arrow()).op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                1
            )
            .base
            .IsCleared(),
            V8_Fatal,
            c"!script->infos()->get(kFId).IsCleared()"
        );
        rt::check!(
            !TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                Script::infos(script.op_arrow()).op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                2
            )
            .base
            .IsCleared(),
            V8_Fatal,
            c"!script->infos()->get(kGId).IsCleared()"
        );
        rt::check!(
            Is_Undefined_MaybeObject(TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                Script::infos(script.op_arrow()).op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                3
            )),
            V8_Fatal,
            c"Is<Undefined>(script->infos()->get(kHId))"
        );
        let top_level: DirectHandle_JSFunction = {
            let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                &raw mut t_1,
                TestWithNativeContext::isolate((*this).this_ as *const TestWithNativeContext),
                top_level_sfi,
                DirectHandle_Context::new_NativeContext(crate::src::execution::isolate::Isolate::native_context(
                    TestWithNativeContext::isolate((*this).this_ as *const TestWithNativeContext),
                )),
            );
            DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(&raw mut t_1))
        };
        let global = DirectHandle_JSObject::new_Tagged_JSObject(
            Tagged_JSObject::new_JSGlobalObject(Context::global_object(
                crate::src::execution::isolate::Isolate::context(TestWithNativeContext::isolate(
                    (*this).this_ as *const TestWithNativeContext,
                ))
                .op_arrow(),
            )),
            TestWithNativeContext::isolate((*this).this_ as *const TestWithNativeContext),
        );
        Execution::CallScript(
            TestWithNativeContext::isolate((*this).this_ as *const TestWithNativeContext),
            top_level,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(global),
            DirectHandle_Object::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                crate::src::execution::isolate::Isolate::factory(TestWithNativeContext::isolate(
                    (*this).this_ as *const TestWithNativeContext,
                )) as *mut FactoryBase_Factory,
            )),
        )
        .Check();
        let f = DirectHandle_JSFunction::new_JSFunction(Cast_JSFunction_Object_Handle(
            JSReceiver::GetProperty(
                TestWithNativeContext::isolate((*this).this_ as *const TestWithNativeContext),
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(global),
                c"f".as_ptr(),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
        rt::check!(
            JSFunction::is_compiled(
                f.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(TestWithNativeContext::isolate(
                    (*this).this_ as *const TestWithNativeContext
                ))
            ),
            V8_Fatal,
            c"f->is_compiled(isolate())"
        );
        // Execute f to get g's SFI (no g bytecode yet)
        let g = Cast_JSFunction_Object_Handle(
            Execution::Call(
                TestWithNativeContext::isolate((*this).this_ as *const TestWithNativeContext),
                DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(f),
                DirectHandle_Object::new_JSObject_DirectHandle_JSObject(global),
                Vector_const_DirectHandle_Object::new(),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(
            !JSFunction::is_compiled(
                g.op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(TestWithNativeContext::isolate(
                    (*this).this_ as *const TestWithNativeContext
                ))
            ),
            V8_Fatal,
            c"!g->is_compiled(isolate())"
        );
        // Execute g's SFI to initialize g's bytecode, and to get h.
        let h = DirectHandle_JSFunction::new_JSFunction(Cast_JSFunction_Object_Handle(
            Execution::Call(
                TestWithNativeContext::isolate((*this).this_ as *const TestWithNativeContext),
                DirectHandle_Object::new_JSFunction(g),
                DirectHandle_Object::new_JSObject_DirectHandle_JSObject(global),
                Vector_const_DirectHandle_Object::new(),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
        rt::check!(
            JSFunction::is_compiled(
                g.op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(TestWithNativeContext::isolate(
                    (*this).this_ as *const TestWithNativeContext
                ))
            ),
            V8_Fatal,
            c"g->is_compiled(isolate())"
        );
        rt::check!(
            !JSFunction::is_compiled(
                h.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(TestWithNativeContext::isolate(
                    (*this).this_ as *const TestWithNativeContext
                ))
            ),
            V8_Fatal,
            c"!h->is_compiled(isolate())"
        );
        let _cmp = CmpEQImpl_i32_i32(
            SharedFunctionInfo::function_literal_id(
                JSFunction::shared(top_level.op_arrow().op_arrow().op_arrow()).op_arrow(),
                kRelaxedLoad,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"top_level->shared()->function_literal_id(kRelaxedLoad) == kTopLevelId");
        let _cmp = CmpEQImpl_i32_i32(
            SharedFunctionInfo::function_literal_id(
                JSFunction::shared(f.op_arrow().op_arrow().op_arrow()).op_arrow(),
                kRelaxedLoad,
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"f->shared()->function_literal_id(kRelaxedLoad) == kFId");
        let _cmp = CmpEQImpl_i32_i32(
            SharedFunctionInfo::function_literal_id(
                JSFunction::shared(g.op_arrow().op_arrow()).op_arrow(),
                kRelaxedLoad,
            ),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"g->shared()->function_literal_id(kRelaxedLoad) == kGId");
        let _cmp = CmpEQImpl_i32_i32(
            SharedFunctionInfo::function_literal_id(
                JSFunction::shared(h.op_arrow().op_arrow().op_arrow()).op_arrow(),
                kRelaxedLoad,
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"h->shared()->function_literal_id(kRelaxedLoad) == kHId");
        // Age everything so that subsequent GCs can pick it up if possible.
        SharedFunctionInfo::EnsureOldForTesting(JSFunction::shared(top_level.op_arrow().op_arrow().op_arrow()));
        SharedFunctionInfo::EnsureOldForTesting(JSFunction::shared(f.op_arrow().op_arrow().op_arrow()));
        SharedFunctionInfo::EnsureOldForTesting(JSFunction::shared(g.op_arrow().op_arrow()));
        SharedFunctionInfo::EnsureOldForTesting(JSFunction::shared(h.op_arrow().op_arrow().op_arrow()));
        *(*this).old_g = crate::src::handles::handles::HandleScope::CloseAndEscape_JSFunction_Handle(&raw mut scope, g);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundMergeTest_MergeWithEval_Test {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundMergeTest_MergeWithEval_Test_vtable {
    pub destroy: unsafe fn(*mut BackgroundMergeTest_MergeWithEval_Test),
    pub delete: unsafe fn(*mut BackgroundMergeTest_MergeWithEval_Test),
    pub SetUp: unsafe fn(*mut BackgroundMergeTest_MergeWithEval_Test),
    pub TearDown: unsafe fn(*mut BackgroundMergeTest_MergeWithEval_Test),
    pub TestBody: unsafe fn(*mut BackgroundMergeTest_MergeWithEval_Test),
    pub Setup: unsafe fn(*mut BackgroundMergeTest_MergeWithEval_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BackgroundMergeTest_MergeWithEval_Test_VTABLE: rt::Const<(
    rt::VTable<BackgroundMergeTest_MergeWithEval_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundMergeTest_MergeWithEval_Test_vtable {
        destroy: BackgroundMergeTest_MergeWithEval_Test::dtor,
        delete: |p0| unsafe {
            BackgroundMergeTest_MergeWithEval_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BackgroundMergeTest_MergeWithEval_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BackgroundMergeTest_MergeWithEval_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const BackgroundMergeTest_MergeWithEval_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).verify_code_merge, true);
        let _handle_scope = rt::scoped(crate::src::handles::handles::HandleScope::new(TestWithNativeContext::isolate(
            this as *const TestWithNativeContext,
        )));
        let source: *const i8 = c"var f = () => {  'use strict';  return eval('1');};".as_ptr();
        let source_string: Handle_String_ = Factory::NewStringFromUtf8(
            crate::src::execution::isolate::Isolate::factory(TestWithNativeContext::isolate(
                this as *const TestWithNativeContext,
            )),
            string_view::__Cr_new_i8_ptr_1bb49(source),
            allocation_type::kYoung,
        )
        .ToHandleChecked();
        let mut compilation_details = ScriptCompiler_CompilationDetails::new();
        let top_level_sfi: DirectHandle_SharedFunctionInfo = Compiler::GetSharedFunctionInfoForScript(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            source_string,
            &ScriptDetails::new(),
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
            NOT_NATIVES_CODE,
            &raw mut compilation_details,
        )
        .ToHandleChecked();
        let old_script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
            Cast_Script_HeapObject_Tagged(
                SharedFunctionInfo::script(top_level_sfi.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let top_level: DirectHandle_JSFunction = {
            let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                &raw mut t_1,
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                top_level_sfi,
                DirectHandle_Context::new_NativeContext(crate::src::execution::isolate::Isolate::native_context(
                    TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                )),
            );
            DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(&raw mut t_1))
        };
        let global = DirectHandle_JSObject::new_Tagged_JSObject(
            Tagged_JSObject::new_JSGlobalObject(Context::global_object(
                crate::src::execution::isolate::Isolate::context(TestWithNativeContext::isolate(
                    this as *const TestWithNativeContext,
                ))
                .op_arrow(),
            )),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        Execution::CallScript(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            top_level,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(global),
            DirectHandle_Object::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                crate::src::execution::isolate::Isolate::factory(TestWithNativeContext::isolate(
                    this as *const TestWithNativeContext,
                )) as *mut FactoryBase_Factory,
            )),
        )
        .Check();
        let f = DirectHandle_JSFunction::new_JSFunction(Cast_JSFunction_Object_Handle(
            JSReceiver::GetProperty(
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(global),
                c"f".as_ptr(),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
        Execution::Call(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(f),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(global),
            Vector_const_DirectHandle_Object::new(),
        )
        .Check();
        let mut streamed_source = rt::room!(ScriptStreamingData);
        ScriptStreamingData::ctor(
            &raw mut streamed_source,
            unique_ptr_ExternalSourceStreamBase::new_c689(
                &mut rt::scoped(make_unique_DummySourceStream_i8_ptr_ref_0(source)).0,
            ),
            ScriptCompiler_StreamedSource::UTF8,
        );
        let _streamed_source = rt::guard(&raw mut streamed_source);
        let mut details = ScriptCompiler_CompilationDetails::new();
        unique_ptr_BackgroundCompileTask::op_assign(
            &raw mut streamed_source.task,
            &mut rt::scoped(make_unique_9711(
                &raw mut streamed_source,
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                script_type::kClassic,
                ScriptCompiler::kNoCompileOptions,
                &raw mut details,
            ))
            .0,
        );
        BackgroundCompileTask::RunOnMainThread(
            streamed_source.task.op_arrow(),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        BackgroundCompileTask::FinalizeScript(
            streamed_source.task.op_arrow(),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            DirectHandle_String_::new_String_(source_string),
            &ScriptDetails::new(),
            MaybeDirectHandle_Script::new_Script_DirectHandle_Script(old_script),
        );
    }
}

pub static BackgroundMergeTest_MergeWithEval_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BackgroundMergeTest_MergeWithEval_Test_test_info_() {
    *BackgroundMergeTest_MergeWithEval_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_59aa_159aa);
        string::ctor_0(t_1.p(), c"BackgroundMergeTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeWithEval".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1278,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                1278,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                1278,
            ),
            __Cr_unique_ptr_59aa_159aa::release({
                *t_4.p() = __Cr_make_unique_6ec5_712_26ec5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BackgroundMergeTest_MergeWithEval_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}
